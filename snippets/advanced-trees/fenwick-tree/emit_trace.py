#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for fenwick-tree."""

import json
import sys
from pathlib import Path
from typing import Any

VALUES = [5, 2, 8, 1, 9]

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 53, "c": 58, "py": 35, "java": 66},
    "build": {"cpp": 9, "c": 13, "py": 5, "java": 12},
    "add": {"cpp": 21, "c": 35, "py": 14, "java": 24},
    "prefix": {"cpp": 27, "c": 41, "py": 20, "java": 30},
    "range": {"cpp": 35, "c": 49, "py": 28, "java": 38},
    "done": {"cpp": 72, "c": 105, "py": 53, "java": 83},
}


def emit_trace() -> dict[str, Any]:
    n = len(VALUES)
    original = list(VALUES)
    bit = [0] * (n + 1)
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        compare: list[int] | None,
        markers: dict[str, int],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": bit[1:],
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": list(original),
            }
        )

    add_step(
        "start",
        "The Fenwick tree starts empty while the auxiliary row shows the original array.",
        active=[],
        compare=None,
        markers={"n": n},
        variables={"n": n, "values": " ".join(str(v) for v in original)},
    )
    for i in range(1, n + 1):
        bit[i] += original[i - 1]
        add_step(
            "build",
            f"Place value {original[i - 1]} into Fenwick cell {i}.",
            active=[i - 1],
            compare=None,
            markers={"pos": i - 1, "lowbit": i & -i},
            variables={"bit_index": i, "value": bit[i]},
        )
        parent = i + (i & -i)
        if parent <= n:
            bit[parent] += bit[i]
            add_step(
                "build",
                f"Propagate the partial sum from cell {i} into its parent cell {parent}.",
                active=[i - 1, parent - 1],
                compare=None,
                markers={"pos": parent - 1, "child": i - 1},
                variables={"parent_index": parent, "value": bit[parent]},
            )

    def prefix_sum(count: int, label: str) -> int:
        total = 0
        pos = count
        add_step(
            "prefix",
            f"{label}: start a prefix query over the first {count} elements.",
            active=[],
            compare=None,
            markers={"pos": min(count, n)},
            variables={"count": count},
        )
        while pos > 0:
            total += bit[pos]
            add_step(
                "prefix",
                f"Add cell {pos} holding {bit[pos]}, then jump down by lowbit({pos})={pos & -pos}.",
                active=[pos - 1],
                compare=None,
                markers={"pos": pos - 1, "lowbit": pos & -pos},
                variables={"cell": pos, "total": total},
            )
            pos -= pos & -pos
        return total

    p4 = prefix_sum(4, "Range [1,3]")
    p1 = prefix_sum(1, "Range [1,3] subtraction")
    range_result = p4 - p1
    add_step(
        "range",
        f"Range sum [1,3] = prefix(4) - prefix(1) = {p4} - {p1} = {range_result}.",
        active=[],
        compare=[1, 3],
        markers={"l": 1, "r": 3},
        variables={"range": "[1,3]", "sum": range_result},
    )

    delta = 4
    original[2] += delta
    idx = 3
    while idx <= n:
        bit[idx] += delta
        add_step(
            "add",
            f"Point add {delta} at array index 2 updates Fenwick cell {idx} to {bit[idx]}.",
            active=[idx - 1],
            compare=None,
            markers={"pos": idx - 1, "lowbit": idx & -idx},
            variables={"cell": idx, "value": bit[idx]},
        )
        idx += idx & -idx

    p5 = prefix_sum(5, "Range [0,4]")
    p0 = prefix_sum(0, "Range [0,4] subtraction")
    total_result = p5 - p0
    add_step(
        "range",
        f"After the update, range sum [0,4] = {p5} - {p0} = {total_result}.",
        active=[],
        compare=[0, 4],
        markers={"l": 0, "r": 4},
        variables={"range": "[0,4]", "sum": total_result},
    )
    add_step(
        "done",
        "Each update touched only cells reached by repeatedly adding the lowest set bit.",
        active=[],
        compare=None,
        markers={"n": n},
        variables={"bit": " ".join(str(v) for v in bit[1:])},
    )
    return {"kind": "array_1d", "steps": steps}


def render() -> str:
    return json.dumps(emit_trace(), indent=2, sort_keys=True) + "\n"


def main(argv: list[str]) -> int:
    if not argv:
        sys.stdout.write(render())
        return 0
    if len(argv) == 2 and argv[0] == "--write":
        path = Path(argv[1])
        path.write_text(render(), encoding="utf-8")
        print(f"emit_trace: wrote {path}")
        return 0
    if len(argv) == 2 and argv[0] == "--check":
        path = Path(argv[1])
        expected = render().encode("utf-8")
        try:
            actual = path.read_bytes()
        except OSError as err:
            print(f"emit_trace: cannot read {path}: {err}", file=sys.stderr)
            return 1
        if actual == expected:
            print(f"emit_trace: match {path}")
            return 0
        print(f"emit_trace: mismatch in {path}", file=sys.stderr)
        return 1
    print(
        "Usage: emit_trace.py [--check <trace.json> | --write <trace.json>]",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
