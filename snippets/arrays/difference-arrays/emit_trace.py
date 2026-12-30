#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the difference-arrays chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [1, 2, 3, 4, 5, 6]
UPDATES = [(1, 4, 5), (0, 2, -2), (3, 6, 1)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 17, "c": 25, "py": 13, "java": 30},
    "build_first": {"cpp": 19, "c": 31, "py": 15, "java": 32},
    "build": {"cpp": 21, "c": 33, "py": 17, "java": 34},
    "l_mark": {"cpp": 33, "c": 51, "py": 25, "java": 42},
    "r_mark": {"cpp": 34, "c": 52, "py": 26, "java": 43},
    "sweep": {"cpp": 39, "c": 57, "py": 30, "java": 48},
    "done": {"cpp": 47, "c": 65, "py": 31, "java": 57},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    diff = [0] * (n + 1)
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
                "aux": list(diff),
            }
        )

    add_step(
        "start",
        f"Allocate the difference array of length {n + 1}, all zeros; the extra cell absorbs range ends at n.",
        active=[],
        markers={"i": 0, "l": 0, "r": 0},
        variables={"n": n},
    )

    diff[0] = array[0]
    add_step(
        "build_first",
        f"Encode the initial array: diff[0] = a[0] = {diff[0]}.",
        active=[0],
        markers={"i": 0},
        variables={"i": 0, "diff_value": diff[0]},
    )
    for i in range(1, n):
        diff[i] = array[i] - array[i - 1]
        add_step(
            "build",
            f"Encode the initial array: diff[{i}] = a[{i}] - a[{i - 1}] = {array[i]} - {array[i - 1]} = {diff[i]}.",
            active=[i],
            markers={"i": i},
            variables={"i": i, "diff_value": diff[i]},
        )

    for l, r, delta in UPDATES:
        diff[l] += delta
        add_step(
            "l_mark",
            f"Update [{l}, {r}) by {delta}: diff[{l}] += {delta} turns on the change starting at index {l}.",
            active=[l] if l < n else [],
            markers={"l": l, "r": r},
            variables={"l": l, "r": r, "delta": delta, "diff_value": diff[l]},
        )
        diff[r] -= delta
        add_step(
            "r_mark",
            f"Update [{l}, {r}) by {delta}: diff[{r}] -= {delta} cancels the change at index {r}.",
            active=[r] if r < n else [],
            markers={"l": l, "r": r},
            variables={"l": l, "r": r, "delta": delta, "diff_value": diff[r]},
        )

    running = 0
    for i in range(n):
        running += diff[i]
        array[i] = running
        add_step(
            "sweep",
            f"Sweep index {i}: running total {running} becomes the final value at a[{i}].",
            active=[i],
            markers={"i": i},
            variables={"i": i, "running": running, "diff_value": diff[i]},
        )

    assert array == [-1, 5, 8, 10, 6, 7]
    add_step(
        "done",
        "All updates have been applied through the single sweep; the array holds the final values.",
        active=[],
        markers={"i": n},
        variables={"n": n, "updates": len(UPDATES)},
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
