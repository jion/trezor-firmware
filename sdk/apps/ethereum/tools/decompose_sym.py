#!/usr/bin/env python3
"""Decompose a large symbol into its inlined constituents using DWARF debug info.

Usage:
    python3 tools/decompose_sym.py <binary> <symbol_name> [--depth N]

Requires: llvm-addr2line and llvm-nm on PATH (or set ADDR2LINE / NM env vars).
Build with debug=2 in the release profile for inline info.

Example:
    python3 tools/decompose_sym.py target/thumbv7em-none-eabihf/release/ethereum_rust \\
        'trezor_app_sdk::ui::ipc_ui_call'
"""
import os
import subprocess
import sys
from collections import defaultdict

ADDR2LINE = os.getenv("ADDR2LINE", "llvm-addr2line")
NM = os.getenv("NM", "llvm-nm")


def find_symbol(binary: str, name: str) -> tuple[int, int, str] | None:
    """Find symbol address, size, and full demangled name via nm."""
    result = subprocess.run(
        [NM, "--print-size", "--demangle", binary],
        capture_output=True, text=True,
    )
    # Prefer exact match on the symbol part (after addr size type)
    best = None
    for line in result.stdout.splitlines():
        parts = line.split(None, 3)
        if len(parts) < 4:
            continue
        sym_name = parts[3]
        if sym_name == name:
            # exact match
            return int(parts[0], 16), int(parts[1], 16), sym_name
        if name in sym_name:
            if best is None or len(sym_name) < len(best[2]):
                best = (int(parts[0], 16), int(parts[1], 16), sym_name)
    return best


def query_addr2line(binary: str, addresses: list[int], outermost_func: str) -> list[list[tuple[str, str]]]:
    """Query addr2line for inline stacks at each address.

    Uses stdin mode, feeding one address per line. Parses the concatenated
    output by detecting the outermost function (which must appear at the
    end of each address's inline chain).

    Returns list of inline stacks, one per address.
    Each stack is [(innermost_func, loc), ..., (outermost_func, loc)].
    """
    addr_input = "\n".join(f"0x{a:x}" for a in addresses) + "\n"
    result = subprocess.run(
        [ADDR2LINE, "-i", "-f", "--demangle", "-e", binary],
        input=addr_input, capture_output=True, text=True,
    )

    lines = result.stdout.splitlines()
    stacks = []
    current_stack = []
    i = 0
    while i + 1 < len(lines):
        func = lines[i].strip()
        loc = lines[i + 1].strip()
        i += 2
        current_stack.append((func, loc))

        # The outermost function in the inline chain is the symbol we're
        # decomposing. When we see it, the chain for this address is complete.
        if func == outermost_func:
            stacks.append(list(reversed(current_stack)))
            current_stack = []

    if current_stack:
        stacks.append(list(reversed(current_stack)))

    return stacks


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


def main():
    import argparse
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("binary", help="Path to ELF binary with debug info")
    parser.add_argument("symbol", help="Demangled symbol name (substring match)")
    parser.add_argument("--depth", type=int, default=1,
                        help="Inline stack depth to group by (default: 1 = immediate caller)")
    parser.add_argument("--step", type=int, default=2,
                        help="Address step size in bytes (default: 2, Thumb minimum)")
    args = parser.parse_args()

    sym = find_symbol(args.binary, args.symbol)
    if not sym:
        print(f"Symbol not found: {args.symbol}", file=sys.stderr)
        sys.exit(1)

    addr, size, full_name = sym
    print(f"Symbol: {full_name}")
    print(f"Address: 0x{addr:x}, size: {size} bytes")
    print()

    # Generate addresses to sample
    addresses = list(range(addr, addr + size, args.step))

    # Query with exact outermost function name for boundary detection
    stacks = query_addr2line(args.binary, addresses, full_name)

    if len(stacks) != len(addresses):
        print(f"Warning: got {len(stacks)} stacks for {len(addresses)} addresses",
              file=sys.stderr)

    # Group bytes by the inlined function at the requested depth.
    # Stack is [outermost (=symbol itself), ..., innermost (=leaf code origin)]
    # depth=0: the symbol itself (always "(self)")
    # depth=1: first inlined function
    groups = defaultdict(lambda: {"bytes": 0, "sources": set()})

    for stack in stacks:
        if len(stack) <= args.depth:
            key = "(self)"
            source = stack[-1][1] if stack else "??"
        else:
            entry = stack[args.depth]
            key = entry[0]
            source = entry[1]

        groups[key]["bytes"] += args.step
        groups[key]["sources"].add(simplify_path(source))

    # Print summary
    sorted_groups = sorted(groups.items(), key=lambda kv: kv[1]["bytes"], reverse=True)

    print(f"{'Bytes':>7}  {'%':>5}  Inlined function")
    print(f"{'-----':>7}  {'---':>5}  ----------------")
    for name, data in sorted_groups:
        pct = data["bytes"] * 100.0 / size
        print(f"{data['bytes']:>7}  {pct:>5.1f}  {name}")
        for src in sorted(data["sources"]):
            print(f"                  {src}")

    total_accounted = sum(d["bytes"] for d in groups.values())
    print(f"\nTotal accounted: {total_accounted} / {size} bytes")


if __name__ == "__main__":
    main()
