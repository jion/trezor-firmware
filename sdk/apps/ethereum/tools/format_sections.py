"""Reformat readelf -S output to show human-readable sizes and flags."""
import sys
import re

FLAG_MAP = {
    "W": "write", "A": "alloc", "X": "exec", "M": "merge", "S": "strings",
    "I": "info", "L": "link-order", "O": "OS-proc", "G": "group", "T": "TLS",
    "C": "compressed", "E": "exclude", "D": "mbind", "y": "purecode",
    "p": "proc-specific",
}

print(f"  {'Name':<18s} {'Type':<16s} {'Size':>12s}  Flags")
print(f"  {'-' * 18} {'-' * 16} {'-' * 12}  {'-' * 20}")
for line in sys.stdin:
    m = re.match(r"\s*\[\s*\d+\]\s+(\S+)\s+(\S+)\s+\S+\s+\S+\s+(\S+)\s+\S+\s+(\S*)", line)
    if not m:
        continue
    name, typ, size_hex, flags = m.groups()
    size = int(size_hex, 16)
    size_str = f"{size:,}"
    flag_names = " ".join(FLAG_MAP.get(c, c) for c in flags) if flags else ""
    print(f"  {name:<18s} {typ:<16s} {size_str:>12s}  {flag_names}")
