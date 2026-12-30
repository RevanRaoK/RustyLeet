#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the mock-interview-drills chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [1, 1, 2, 2, 3, 4, 4]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 21, "c": 30, "py": 7, "java": 20},
    "compare": {"cpp": 23, "c": 32, "py": 9, "java": 22},
    "skip": {"cpp": 22, "c": 31, "py": 8, "java": 21},
    "copy": {"cpp": 25, "c": 34, "py": 11, "java": 24},
    "done": {"cpp": 34, "c": 43, "py": 22, "java": 35},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        active: list[int],
        compare: list[int] | None,
        markers: dict[str, int],
        variables: dict[str, Any],
        aux: list[int] | None = None,
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(array),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": list(aux) if aux is not None else None,
            }
        )

    slow = 0
    add_step(
        "start",
        "Start with slow=0 and fast=1; indices 0..slow hold the unique sorted prefix.",
        [],
        None,
        {"slow": 0, "fast": 1, "sorted": 1},
        {"n": n, "slow": slow, "fast": 1, "unique_length": 1},
    )
    for fast in range(1, n):
        add_step(
            "compare",
            f"Compare a[{fast}]={array[fast]} against a[{slow}]={array[slow]}.",
            [fast],
            [slow, fast],
            {"slow": slow, "fast": fast, "sorted": slow + 1},
            {
                "slow": slow,
                "fast": fast,
                "left": array[slow],
                "right": array[fast],
            },
        )
        if array[fast] == array[slow]:
            add_step(
                "skip",
                f"Value {array[fast]} already ends the unique prefix; advance fast only.",
                [fast],
                None,
                {"slow": slow, "fast": fast, "sorted": slow + 1},
                {"slow": slow, "fast": fast, "skipped": array[fast]},
            )
        else:
            slow += 1
            array[slow] = array[fast]
            add_step(
                "copy",
                f"New value {array[fast]} extends the prefix; write it at index {slow}.",
                [slow],
                [slow, fast],
                {"slow": slow, "fast": fast, "sorted": slow + 1},
                {
                    "slow": slow,
                    "fast": fast,
                    "written": array[slow],
                    "unique_length": slow + 1,
                },
            )
    assert slow + 1 == 4
    assert array[:slow + 1] == [1, 2, 3, 4]
    add_step(
        "done",
        f"Unique prefix has length {slow + 1}; print indices 0..{slow} and ignore the stale tail.",
        [],
        None,
        {"slow": slow, "fast": n - 1, "sorted": slow + 1},
        {"unique_length": slow + 1, "last_fast": n - 1},
        aux=array[:slow + 1],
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
