#!/usr/bin/env python3
"""Build a hierarchical size tree from demangled `nm --print-size` output.

Usage:
    cargo nm ... --demangle | python3 tools/group_nm.py [binary]

If a binary path is given and it contains debug info (debug=2), functions
above NM_DECOMPOSE_MIN bytes are automatically decomposed into their
inlined constituents via addr2line.

Environment variables:
    NM_MIN_SIZE       Minimum bytes to display (default: 50)
    NM_DECOMPOSE_MIN  Minimum bytes for inline decomposition (default: 500)
    NM_DECOMPOSE_DEPTH  Inline stack depth (default: 2)
    ADDR2LINE         Path to addr2line (default: llvm-addr2line)
"""
import os
import re
import subprocess
import sys
from collections import defaultdict

line_re = re.compile(r"^\s*([0-9a-fA-F]+)\s+([0-9a-fA-F]+)\s+([A-Za-z])\s+(.+)$")
hash_re = re.compile(r"::h[0-9a-f]{16}$")
MIN_PRINT_SIZE = int(os.getenv("NM_MIN_SIZE", "50"))
DECOMPOSE_MIN = int(os.getenv("NM_DECOMPOSE_MIN", "500"))
DECOMPOSE_DEPTH = int(os.getenv("NM_DECOMPOSE_DEPTH", "2"))
ADDR2LINE = os.getenv("ADDR2LINE", "llvm-addr2line")


def make_node():
    return {"_bytes": 0, "_children": {}, "_sym": None}


def unwrap_impl(sym: str) -> str:
    """Unwrap outer impl block: <foo::Bar as baz::Trait>::method -> foo::Bar::method"""
    if not sym.startswith("<"):
        return sym
    depth = 0
    for i, c in enumerate(sym):
        if c == "<":
            depth += 1
        elif c == ">":
            depth -= 1
            if depth == 0:
                inner = sym[1:i]
                rest = sym[i + 1 :]
                if " as " in inner:
                    inner = inner.split(" as ")[0]
                return inner + rest
    return sym


def split_path(sym: str) -> list[str]:
    """Split a demangled Rust symbol into module path components."""
    sym = hash_re.sub("", sym.strip())
    sym = unwrap_impl(sym)
    parts = []
    depth = 0
    current = []
    i = 0
    while i < len(sym):
        c = sym[i]
        if c == "<":
            depth += 1
            current.append(c)
        elif c == ">":
            depth -= 1
            current.append(c)
        elif c == ":" and i + 1 < len(sym) and sym[i + 1] == ":" and depth == 0:
            part = "".join(current)
            if part:
                parts.append(part)
            current = []
            i += 2
            continue
        else:
            current.append(c)
        i += 1
    part = "".join(current)
    if part:
        parts.append(part)
    return parts


# ---------------------------------------------------------------------------
# Inline decomposition via addr2line
# ---------------------------------------------------------------------------

def simplify_path(path: str) -> str:
    """Shorten source paths for readability."""
    for prefix in [
        os.path.expanduser("~/.cargo/registry/src/index.crates.io-"),
        os.path.expanduser("~/.rustup/toolchains/"),
    ]:
        if path.startswith(prefix):
            rest = path[len(prefix):]
            idx = rest.find("/")
            if idx >= 0:
                return rest[idx + 1:]
            return rest
    cwd = os.getcwd()
    if path.startswith(cwd):
        return path[len(cwd) + 1:]
    return path


def decompose_symbol(binary: str, addr: int, size: int, outermost: str,
                     depth: int, step: int = 2) -> dict[str, int] | None:
    """Decompose a symbol into inlined constituents at the given depth.

    Returns {inlined_func_name: bytes} or None on failure.
    """
    addresses = list(range(addr, addr + size, step))
    addr_input = "\n".join(f"0x{a:x}" for a in addresses) + "\n"

    try:
        result = subprocess.run(
            [ADDR2LINE, "-i", "-f", "--demangle", "-e", binary],
            input=addr_input, capture_output=True, text=True, timeout=30,
        )
    except (subprocess.TimeoutExpired, FileNotFoundError):
        return None

    lines = result.stdout.splitlines()
    groups: dict[str, int] = defaultdict(int)
    current_stack = []
    i = 0
    while i + 1 < len(lines):
        func = lines[i].strip()
        i += 2
        current_stack.append(func)

        if func == outermost:
            # Stack complete for this address: [innermost, ..., outermost]
            # Reversed: [outermost, ..., innermost]
            stack = list(reversed(current_stack))
            if len(stack) <= depth:
                groups["(self)"] += step
            else:
                groups[stack[depth]] += step
            current_stack = []

    if current_stack:
        # Leftover — boundary detection failed
        groups["(unknown)"] += len(current_stack) // 2 * step

    return dict(groups) if groups else None


def decompose_leaves(binary: str, root: dict) -> None:
    """Walk the tree, decomposing large leaf nodes into inline children."""
    def walk(node: dict) -> None:
        # Process children; collect leaves that should be decomposed
        to_decompose = []
        for name, child in list(node["_children"].items()):
            if child["_children"]:
                walk(child)
            elif child["_bytes"] >= DECOMPOSE_MIN and child["_sym"]:
                to_decompose.append((name, child))

        for name, child in to_decompose:
            addr, size, full_name = child["_sym"]
            groups = decompose_symbol(binary, addr, size, full_name, DECOMPOSE_DEPTH)
            if not groups:
                continue
            # Only decompose if there's actually inlined code (more than just self)
            if len(groups) <= 1:
                continue
            # Convert leaf into a branch with inline children
            for inline_name, inline_bytes in groups.items():
                inline_node = make_node()
                inline_node["_bytes"] = inline_bytes
                child["_children"][inline_name] = inline_node

    walk(root)


# ---------------------------------------------------------------------------
# Tree building
# ---------------------------------------------------------------------------

root = make_node()

for line in sys.stdin:
    m = line_re.match(line)
    if not m:
        continue

    addr_hex, size_hex, typ, sym = m.groups()
    if typ not in "tTwWrRdD":
        continue
    if sym.startswith(".L"):
        continue

    size = int(size_hex, 16)
    addr = int(addr_hex, 16)
    parts = split_path(sym)

    root["_bytes"] += size
    node = root
    for part in parts:
        if part not in node["_children"]:
            node["_children"][part] = make_node()
        node["_children"][part]["_bytes"] += size
        node = node["_children"][part]

    # Store address info on the leaf for potential decomposition
    node["_sym"] = (addr, size, sym)

total = root["_bytes"] or 1


# ---------------------------------------------------------------------------
# If binary path given, decompose large leaves
# ---------------------------------------------------------------------------

if len(sys.argv) > 1:
    binary = sys.argv[1]
    if os.path.isfile(binary):
        print(f"# Decomposing functions >= {DECOMPOSE_MIN} bytes (depth={DECOMPOSE_DEPTH})...",
              file=sys.stderr)
        decompose_leaves(binary, root)
    else:
        print(f"# Warning: binary not found: {binary}", file=sys.stderr)


# ---------------------------------------------------------------------------
# YAML output
# ---------------------------------------------------------------------------

def yaml_key(name):
    if re.search(r'[:{}<>\[\],&*?|!%@`#\'"\\]', name) or name.startswith("-"):
        return '"' + name.replace("\\", "\\\\").replace('"', '\\"') + '"'
    return name


def print_tree(node, indent=0):
    prefix = "  " * indent
    children = sorted(
        node["_children"].items(), key=lambda kv: kv[1]["_bytes"], reverse=True
    )

    # Separate submodules (have their own children) from leaves
    modules = [(n, c) for n, c in children if c["_children"] and c["_bytes"] >= MIN_PRINT_SIZE]
    leaves = [(n, c) for n, c in children if not c["_children"] and c["_bytes"] >= MIN_PRINT_SIZE]

    if modules and leaves:
        # Both submodules and direct symbols: group leaves under "(self)"
        self_bytes = sum(c["_bytes"] for _, c in leaves)
        self_pct = self_bytes * 100.0 / total
        all_entries = modules + [("(self)", {"_bytes": self_bytes})]
        all_entries.sort(key=lambda kv: kv[1]["_bytes"], reverse=True)
        for name, data in all_entries:
            if name == "(self)":
                print(f"{prefix}(self):  # {self_bytes} bytes, {self_pct:.1f}%")
                for lname, lchild in leaves:
                    lpct = lchild["_bytes"] * 100.0 / total
                    print(f"{prefix}  {yaml_key(lname)}: {lchild['_bytes']}  # {lpct:.1f}%")
            else:
                pct = data["_bytes"] * 100.0 / total
                print(f"{prefix}{yaml_key(name)}:  # {data['_bytes']} bytes, {pct:.1f}%")
                print_tree(data, indent + 1)
    else:
        for name, child in modules + leaves:
            pct = child["_bytes"] * 100.0 / total
            key = yaml_key(name)
            if child["_children"]:
                print(f"{prefix}{key}:  # {child['_bytes']} bytes, {pct:.1f}%")
                print_tree(child, indent + 1)
            else:
                print(f"{prefix}{key}: {child['_bytes']}  # {pct:.1f}%")


print(f"# Total: {root['_bytes']} bytes, min display: {MIN_PRINT_SIZE} bytes")
print_tree(root)
