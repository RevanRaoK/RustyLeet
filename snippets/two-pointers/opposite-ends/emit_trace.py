#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the opposite-ends chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [-8, -3, 2, 4, 7, 11, 15]
TARGET = 9

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 21, "c": 30, "py": 11, "java": 30},
    "compare": {"cpp": 26, "c": 35, "py": 16, "java": 35},
    "move_l": {"cpp": 31, "c": 41, "py": 20, "java": 40},
    "move_r": {"cpp": 33, "c": 43, "py": 22, "java": 42},
    "found": {"cpp": 27, "c": 36, "py": 17, "java": 36},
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
                "array": list(array),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    l = 0
    r = n - 1
    add_step(
        "start",
        f"Place l at the first index 0 and r at the last index {r} of the sorted array.",
        active=[l, r],
        compare=None,
        markers={"l": l, "r": r},
        variables={"n": n, "l": l, "r": r, "target": TARGET},
    )

    found = False
    while l < r:
        total = array[l] + array[r]
        add_step(
            "compare",
            f"Compare a[{l}] + a[{r}] = {array[l]} + {array[r]} = {total} with target {TARGET}.",
            active=[l, r],
            compare=[l, r],
            markers={"l": l, "r": r},
            variables={
                "l": l,
                "r": r,
                "left": array[l],
                "right": array[r],
                "sum": total,
                "target": TARGET,
            },
        )
        if total == TARGET:
            add_step(
                "found",
                f"The sum equals {TARGET}; return the pair of indices ({l}, {r}).",
                active=[l, r],
                compare=[l, r],
                markers={"l": l, "r": r},
                variables={"l": l, "r": r, "sum": total},
            )
            found = True
            break
        if total < TARGET:
            l += 1
            add_step(
                "move_l",
                f"Sum is too small, so a[{l - 1}] cannot pair with any remaining index up to {r}; advance l to {l}.",
                active=[l],
                compare=None,
                markers={"l": l, "r": r},
                variables={"l": l, "r": r},
            )
        else:
            r -= 1
            add_step(
                "move_r",
                f"Sum is too large, so a[{r + 1}] cannot pair with any remaining index from {l}; shrink r to {r}.",
                active=[r],
                compare=None,
                markers={"l": l, "r": r},
                variables={"l": l, "r": r},
            )

    assert found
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
