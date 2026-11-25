#!/usr/bin/env python3
"""The functions whose own instruction count moved most between two callgrind
profiles, as a Markdown table: what a differential flame graph shows, in a
form a job summary can hold.

    scripts/callgrind-movers.py BASE.out HEAD.out [TOP]

Own cost (`callgrind_annotate --inclusive=no`) rather than inclusive, so a
function that stops being inlined shows as itself growing from 0 and its
caller shrinking, as `RawTable::find` and `post_at` did in #91. Recursion
levels (`'2`) are merged. Needs `callgrind_annotate`, which comes with
valgrind.
"""

import re
import subprocess
import sys

# `rump::core::index::ConjunctionIndex<K>` -> `ConjunctionIndex<K>`: module
# paths are lowercase segments before `::`, but not a method before `::<`.
MODULES = re.compile(r"\b(?:[a-z_][a-z0-9_]*::(?!<))+")


def own_costs(path):
    out = subprocess.run(
        ["callgrind_annotate", "--inclusive=no", "--threshold=100", path],
        capture_output=True, text=True, check=True,
    ).stdout
    costs = {}
    for line in out.splitlines():
        m = re.match(r"^\s*([\d,]+) \([^)]*\)\s+.*?(\S+:.*)$", line)
        if not m or "PROGRAM TOTAL" in line:
            continue
        # `file:function [binary]`, the file `???` without debug info.
        fn = m[2].split(":", 1)[1]
        fn = re.sub(r" \[[^]]*\]$", "", fn)
        fn = re.sub(r"'\d+$", "", fn)
        costs[fn] = costs.get(fn, 0) + int(m[1].replace(",", ""))
    return costs


def drop_turbofish(fn):
    """`find::<equivalent_key<…>>` -> `find`: a method's generic arguments."""
    out, i = [], 0
    while i < len(fn):
        if fn.startswith("::<", i):
            depth, i = 1, i + 3
            while i < len(fn) and depth:
                depth += {"<": 1, ">": -1}.get(fn[i], 0)
                i += 1
        else:
            out.append(fn[i])
            i += 1
    return "".join(out)


def short(fn, width=90):
    fn = MODULES.sub("", drop_turbofish(fn))
    return fn if len(fn) <= width else fn[: width - 1] + "…"


def movers(base_path, head_path, top=6):
    """Markdown lines: the `top` functions by absolute change in own cost."""
    base, head = own_costs(base_path), own_costs(head_path)
    deltas = sorted(
        ((head.get(f, 0) - base.get(f, 0), f) for f in base.keys() | head.keys()),
        key=lambda d: -abs(d[0]),
    )
    rows = [(d, f) for d, f in deltas if d][:top]
    if not rows:
        return ["No function's own count changed."]
    lines = ["| Function (own instructions) | base | head | change |", "|---|---:|---:|---:|"]
    for d, f in rows:
        lines.append(f"| `{short(f)}` | {base.get(f, 0):,} | {head.get(f, 0):,} | {d:+,} |")
    return lines


if __name__ == "__main__":
    top = int(sys.argv[3]) if len(sys.argv) > 3 else 6
    print("\n".join(movers(sys.argv[1], sys.argv[2], top)))
