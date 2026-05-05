"""Strip ELF symbol table down to only symbols referenced by relocations.

Removes unreferenced symbols, zeros names of referenced ones (except those
explicitly kept), compacts .strtab, and reindexes .rel.* entries.

Usage: python3 zero_symnames.py <elf_file> <keep_name> [<keep_name> ...]
"""

import struct
import sys


def main():
    if len(sys.argv) < 3:
        print(f"Usage: {sys.argv[0]} <elf_file> <keep_name> [...]", file=sys.stderr)
        sys.exit(1)

    elf_path = sys.argv[1]
    keep_names = set(sys.argv[2:])

    with open(elf_path, "rb") as f:
        data = bytearray(f.read())

    # Parse ELF32 header
    e_ident = data[:16]
    if e_ident[:4] != b"\x7fELF":
        sys.exit("Not an ELF file")
    if e_ident[4] != 1:
        sys.exit("Only 32-bit ELF supported")
    little = e_ident[5] == 1
    endian = "<" if little else ">"

    e_shoff = struct.unpack_from(endian + "I", data, 32)[0]
    e_shentsize = struct.unpack_from(endian + "H", data, 46)[0]
    e_shnum = struct.unpack_from(endian + "H", data, 48)[0]
    e_shstrndx = struct.unpack_from(endian + "H", data, 50)[0]

    def get_shdr(idx):
        off = e_shoff + idx * e_shentsize
        fields = struct.unpack_from(endian + "10I", data, off)
        return {
            "sh_name": fields[0],
            "sh_type": fields[1],
            "sh_flags": fields[2],
            "sh_addr": fields[3],
            "sh_offset": fields[4],
            "sh_size": fields[5],
            "sh_link": fields[6],
            "sh_info": fields[7],
            "sh_addralign": fields[8],
            "sh_entsize": fields[9],
            "_index": idx,
        }

    sections = [get_shdr(i) for i in range(e_shnum)]

    # Find .symtab, .strtab, and all .rel.* sections
    symtab = None
    strtab = None
    rel_sections = []
    for s in sections:
        if s["sh_type"] == 2:  # SHT_SYMTAB
            symtab = s
        elif s["sh_type"] == 3 and s["_index"] != e_shstrndx:  # SHT_STRTAB
            strtab = s
        elif s["sh_type"] == 9:  # SHT_REL
            rel_sections.append(s)

    if symtab is None or strtab is None:
        sys.exit("Cannot find .symtab or .strtab")

    strtab_off = strtab["sh_offset"]
    strtab_size = strtab["sh_size"]
    symtab_off = symtab["sh_offset"]
    sym_count = symtab["sh_size"] // symtab["sh_entsize"]
    sym_size = symtab["sh_entsize"]  # 16 for ELF32

    def get_str(name_off):
        if name_off == 0:
            return ""
        end = data.index(b"\x00", strtab_off + name_off)
        return data[strtab_off + name_off : end].decode("ascii", errors="replace")

    def get_sym(i):
        off = symtab_off + i * sym_size
        st_name, st_value, st_size, st_info, st_other, st_shndx = struct.unpack_from(
            endian + "IIIBBH", data, off
        )
        return {
            "st_name": st_name,
            "st_value": st_value,
            "st_size": st_size,
            "st_info": st_info,
            "st_other": st_other,
            "st_shndx": st_shndx,
            "name": get_str(st_name),
        }

    # Collect all symbol indices referenced by relocations
    referenced_syms = set()
    for rel_sec in rel_sections:
        rel_off = rel_sec["sh_offset"]
        rel_count = rel_sec["sh_size"] // 8  # sizeof(Elf32_Rel) = 8
        for j in range(rel_count):
            info = struct.unpack_from(endian + "I", data, rel_off + j * 8 + 4)[0]
            sym_idx = info >> 8
            referenced_syms.add(sym_idx)

    # Also keep symbols by name
    for i in range(sym_count):
        sym = get_sym(i)
        if sym["name"] in keep_names:
            referenced_syms.add(i)

    # Always keep index 0 (undefined/null symbol)
    referenced_syms.add(0)

    # Also keep the sh_info boundary: symbols below sh_info are local.
    # We need to maintain the local/global boundary correctly.
    # sh_info = index of first non-local symbol
    first_global = symtab["sh_info"]

    # Build new symbol table: only referenced symbols, preserving order
    # Map old index -> new index
    old_to_new = {}
    new_syms = []

    # First pass: locals (index < first_global)
    for i in range(first_global):
        if i in referenced_syms:
            old_to_new[i] = len(new_syms)
            new_syms.append(get_sym(i))

    new_first_global = len(new_syms)

    # Second pass: globals (index >= first_global)
    for i in range(first_global, sym_count):
        if i in referenced_syms:
            old_to_new[i] = len(new_syms)
            new_syms.append(get_sym(i))

    # Build new strtab: NUL + kept names only
    new_strtab = bytearray(b"\x00")
    for sym in new_syms:
        if sym["name"] and sym["name"] in keep_names:
            sym["_new_name_off"] = len(new_strtab)
            new_strtab.extend(sym["name"].encode("ascii") + b"\x00")
        else:
            sym["_new_name_off"] = 0

    # Rewrite relocations with new symbol indices
    for rel_sec in rel_sections:
        rel_off = rel_sec["sh_offset"]
        rel_count = rel_sec["sh_size"] // 8
        for j in range(rel_count):
            info_off = rel_off + j * 8 + 4
            info = struct.unpack_from(endian + "I", data, info_off)[0]
            old_sym_idx = info >> 8
            rel_type = info & 0xFF
            if old_sym_idx not in old_to_new:
                print(
                    f"ERROR: relocation references symbol {old_sym_idx} which is not in kept set",
                    file=sys.stderr,
                )
                sys.exit(1)
            new_sym_idx = old_to_new[old_sym_idx]
            new_info = (new_sym_idx << 8) | rel_type
            struct.pack_into(endian + "I", data, info_off, new_info)

    # Write new symtab in place (it's smaller, pad remainder with zeros)
    new_symtab_size = len(new_syms) * sym_size
    for i, sym in enumerate(new_syms):
        off = symtab_off + i * sym_size
        struct.pack_into(
            endian + "IIIBBH",
            data,
            off,
            sym["_new_name_off"],
            sym["st_value"],
            sym["st_size"],
            sym["st_info"],
            sym["st_other"],
            sym["st_shndx"],
        )
    # Zero out the rest
    old_symtab_size = symtab["sh_size"]
    data[symtab_off + new_symtab_size : symtab_off + old_symtab_size] = b"\x00" * (
        old_symtab_size - new_symtab_size
    )

    # Write new strtab in place
    old_strtab_size = strtab_size
    data[strtab_off : strtab_off + old_strtab_size] = new_strtab.ljust(
        old_strtab_size, b"\x00"
    )

    # Update section header sizes
    def set_shdr_size(idx, size):
        off = e_shoff + idx * e_shentsize + 20  # sh_size at offset 20
        struct.pack_into(endian + "I", data, off, size)

    def set_shdr_info(idx, info):
        off = e_shoff + idx * e_shentsize + 28  # sh_info at offset 28
        struct.pack_into(endian + "I", data, off, info)

    set_shdr_size(symtab["_index"], new_symtab_size)
    set_shdr_info(symtab["_index"], new_first_global)
    set_shdr_size(strtab["_index"], len(new_strtab))

    with open(elf_path, "wb") as f:
        f.write(data)

    symtab_saved = old_symtab_size - new_symtab_size
    strtab_saved = old_strtab_size - len(new_strtab)
    print(
        f"symtab: {sym_count} -> {len(new_syms)} symbols "
        f"({old_symtab_size} -> {new_symtab_size} bytes, saved {symtab_saved})"
    )
    print(
        f"strtab: {old_strtab_size} -> {len(new_strtab)} bytes (saved {strtab_saved})"
    )
    print(f"Total saved: {symtab_saved + strtab_saved} bytes")
    found_names = {s["name"] for s in new_syms if s["name"] in keep_names}
    print(f"Kept named symbols: {found_names}")
    missing = keep_names - found_names
    if missing:
        print(f"WARNING: requested symbols not found: {missing}", file=sys.stderr)


if __name__ == "__main__":
    main()
