#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the variable-window chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [2, 1, 3, 2, 1, 1]
LIMIT = 6

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 21, "c": 30, "py": 11, "java": 30},
    "expand": {"cpp": 26, "c": 35, "py": 16, "java": 35},
    "shrink": {"cpp": 28, "c": 37, "py": 18, "java": 37},
    "check": {"cpp": 32, "c": 41, "py": 21, "java": 41},
    "done": {"cpp": 37, "c": 46, "py": 24, "java": 46},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        markers: dict[str, int],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(array),
                "active": list(active),
                "compare": None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    left = 0
    total = 0
    best_len = 0
    best_left = 0
    add_step(
        "start",
        f"Start with an empty window at left = 0 and limit = {LIMIT}.",
        active=[],
        markers={"l": 0},
        variables={"n": n, "limit": LIMIT, "left": 0, "total": 0},
    )

    for right in range(n):
        total += array[right]
        add_step(
            "expand",
            f"Expand right to {right}: include a[{right}] = {array[right]}; window sum becomes {total}.",
            active=[right],
            markers={"l": left, "r": right},
            variables={
                "l": left,
                "r": right,
                "value": array[right],
                "total": total,
                "limit": LIMIT,
            },
        )
        while total > LIMIT and left <= right:
            removed = array[left]
            total -= removed
            old_left = left
            left += 1
            add_step(
                "shrink",
                (
                    f"Window sum {total + removed} exceeds {LIMIT}; drop a[{old_left}] = {removed} "
                    f"from the left, so left becomes {left} and the sum becomes {total}."
                ),
                active=[old_left],
                markers={"l": left, "r": right},
                variables={
                    "l": left,
                    "r": right,
                    "removed_index": old_left,
                    "removed_value": removed,
                    "total": total,
                },
            )
        length = right - left + 1 if left <= right else 0
        improved = length > best_len
        if improved:
            best_len = length
            best_left = left
        add_step(
            "check",
            (
                f"Window [{left}, {right}] is valid with length {length}; "
                + (
                    f"it beats the previous best, so best becomes length {best_len} at left {best_left}."
                    if improved
                    else f"it does not exceed the best length {best_len} at left {best_left}."
                )
            ),
            active=list(range(left, right + 1)) if left <= right else [],
            markers={"l": left, "r": right},
            variables={
                "l": left,
                "r": right,
                "length": length,
                "best_len": best_len,
                "best_left": best_left,
            },
        )

    assert best_len == 3 and best_left == 0
    add_step(
        "done",
        f"Scan complete: the longest valid window has length {best_len} starting at index {best_left}.",
        active=list(range(best_left, best_left + best_len)),
        markers={"l": best_left, "r": best_left + best_len - 1},
        variables={"best_len": best_len, "best_left": best_left, "total": total},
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
        expected_lines = expected.splitlines()
        actual_lines = actual.splitlines()
        for idx in range(max(len(expected_lines), len(actual_lines))):
            expected_line = expected_lines[idx] if idx < len(expected_lines) else None
            actual_line = actual_lines[idx] if idx < len(actual_lines) else None
            if expected_line != actual_line:
                print(
                    f"emit_trace: mismatch in {path} at line {idx + 1}",
                    file=sys.stderr,
                )
                print(f"  expected: {expected_line!r}", file=sys.stderr)
                print(f"  actual:   {actual_line!r}", file=sys.stderr)
                break
        print(
            f"  byte length expected {len(expected)}, actual {len(actual)}",
            file=sys.stderr,
        )
        return 1
    print(
        "Usage: emit_trace.py [--check <trace.json> | --write <trace.json>]",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
