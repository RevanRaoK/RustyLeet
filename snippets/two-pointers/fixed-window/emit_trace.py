#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the fixed-window chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [3, -1, 4, 2, -5, 6, 1]
WIDTH = 3

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 26, "c": 36, "py": 14, "java": 35},
    "build": {"cpp": 28, "c": 38, "py": 16, "java": 37},
    "best_init": {"cpp": 30, "c": 40, "py": 17, "java": 39},
    "slide": {"cpp": 32, "c": 42, "py": 19, "java": 41},
    "compare": {"cpp": 33, "c": 43, "py": 20, "java": 42},
    "done": {"cpp": 37, "c": 47, "py": 22, "java": 46},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    k = WIDTH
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

    current = 0
    add_step(
        "start",
        f"Prepare a window of fixed width k = {k} and a running sum starting at 0.",
        active=[],
        compare=None,
        markers={"l": 0, "r": 0},
        variables={"n": n, "k": k, "current": current},
    )

    for i in range(k):
        current += array[i]
        add_step(
            "build",
            f"Add a[{i}] = {array[i]} to the first window; running sum is now {current}.",
            active=[i],
            compare=None,
            markers={"l": 0, "r": i},
            variables={"i": i, "value": array[i], "current": current},
        )

    best = current
    add_step(
        "best_init",
        f"The first complete window [0, {k - 1}] sums to {current}; initialize best = {best}.",
        active=list(range(0, k)),
        compare=None,
        markers={"l": 0, "r": k - 1},
        variables={"l": 0, "r": k - 1, "current": current, "best": best},
    )

    for right in range(k, n):
        leaving = right - k
        left = leaving + 1
        current += array[right] - array[leaving]
        add_step(
            "slide",
            (
                f"Slide the window one step right: remove a[{leaving}] = {array[leaving]} "
                f"and add a[{right}] = {array[right]}; new sum is {current}."
            ),
            active=[leaving, right],
            compare=None,
            markers={"l": left, "r": right},
            variables={
                "leaving": leaving,
                "entering": right,
                "leaving_value": array[leaving],
                "entering_value": array[right],
                "current": current,
            },
        )
        old_best = best
        if current > best:
            best = current
            verdict = f"beats the previous best {old_best}, so best becomes {best}."
        else:
            verdict = f"does not beat best {best}."
        add_step(
            "compare",
            f"Window [{left}, {right}] sums to {current}, which {verdict}",
            active=list(range(left, right + 1)),
            compare=[leaving, right],
            markers={"l": left, "r": right},
            variables={
                "l": left,
                "r": right,
                "current": current,
                "best": best,
            },
        )

    assert best == 6
    add_step(
        "done",
        f"All {n - k + 1} windows of width {k} have been checked; the maximum sum is {best}.",
        active=list(range(n - k, n)),
        compare=None,
        markers={"l": n - k, "r": n - 1},
        variables={"n": n, "k": k, "best": best},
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
