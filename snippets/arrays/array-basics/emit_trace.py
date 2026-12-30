#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the array-basics chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [4, 1, 4, 2, 4, 3]
TARGET = 4

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 21, "c": 30, "py": 11, "java": 30},
    "inspect": {"cpp": 23, "c": 32, "py": 13, "java": 32},
    "write": {"cpp": 24, "c": 33, "py": 14, "java": 33},
    "done": {"cpp": 28, "c": 37, "py": 16, "java": 38},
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

    write = 0
    add_step(
        "start",
        "Start scanning the array with read index 0 and write index 0.",
        active=[],
        markers={"i": 0, "w": 0},
        variables={"n": n, "target": TARGET, "write": write},
    )

    skipped = 0
    for i in range(n):
        value = array[i]
        is_match = value == TARGET
        add_step(
            "inspect",
            (
                f"Inspect index {i}: value {value} equals the target {TARGET}, so skip it."
                if is_match
                else f"Inspect index {i}: value {value} differs from the target {TARGET}, so keep it."
            ),
            active=[i],
            markers={"i": i, "w": write},
            variables={
                "i": i,
                "value": value,
                "target": TARGET,
                "write": write,
                "matching": is_match,
            },
        )
        if is_match:
            skipped += 1
            continue
        array[write] = value
        add_step(
            "write",
            f"Copy {value} into slot {write}; slot {write} now belongs to the compacted prefix.",
            active=[write],
            markers={"i": i, "w": write},
            variables={
                "i": i,
                "value": value,
                "write": write,
            },
        )
        write += 1

    assert write == len(INPUT_VALUES) - skipped
    add_step(
        "done",
        f"Scan complete: {write} value(s) kept and {skipped} removed; the first {write} slots hold the answer.",
        active=[],
        markers={"i": n, "w": write, "sorted": write},
        variables={"n": n, "write": write, "skipped": skipped},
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
