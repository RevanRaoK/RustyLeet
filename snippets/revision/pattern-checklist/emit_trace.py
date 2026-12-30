#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the pattern-checklist chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 12, 12, 14]
TARGET = 12

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 19, "c": 30, "py": 5, "java": 6},
    "probe": {"cpp": 23, "c": 34, "py": 9, "java": 10},
    "move_low": {"cpp": 25, "c": 36, "py": 11, "java": 12},
    "move_high": {"cpp": 27, "c": 38, "py": 13, "java": 14},
    "done": {"cpp": 31, "c": 42, "py": 25, "java": 33},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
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

    target = TARGET
    lo = 0
    hi = n - 1
    answer = n
    add_step(
        "start",
        f"Search lower bound of {TARGET} in the sorted array with inclusive window [0, {hi}].",
        [],
        {"l": lo, "r": hi, "sorted": n},
        {"lo": lo, "hi": hi, "target": TARGET, "n": n},
    )
    while lo <= hi:
        mid = lo + (hi - lo) // 2
        add_step(
            "probe",
            f"Probe midpoint {mid} with value {array[mid]} against target {TARGET}.",
            [mid],
            {"l": lo, "r": hi, "mid": mid, "sorted": n},
            {"lo": lo, "hi": hi, "mid": mid, "value": array[mid], "target": TARGET},
        )
        if array[mid] < target:
            lo = mid + 1
            op = "move_low"
            narration = (
                f"Value {array[mid]} is below {TARGET}, so every index at or left of "
                f"{mid} is too small; set lo={lo}."
            )
        else:
            answer = mid
            hi = mid - 1
            op = "move_high"
            narration = (
                f"Value {array[mid]} is at least {TARGET}; record answer={mid} and "
                f"shrink the right bound to hi={hi}."
            )
        markers = {"l": lo, "r": hi, "mid": mid, "sorted": n}
        if answer < n:
            markers["ans"] = answer
        add_step(
            op,
            narration,
            [mid],
            markers,
            {
                "lo": lo,
                "hi": hi,
                "mid": mid,
                "answer": answer,
                "target": TARGET,
            },
        )
    assert answer == 10
    add_step(
        "done",
        f"Window is empty; lower bound is index {answer} because no earlier value reaches {TARGET}.",
        [answer],
        {"l": lo, "r": hi, "ans": answer, "sorted": n},
        {"lo": lo, "hi": hi, "answer": answer, "target": TARGET},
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
