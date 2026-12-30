#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the monotonic-stack chapter."""

import json
import sys
from pathlib import Path
from typing import Any

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 17, "c": 36, "py": 10, "java": 26},
    "compare": {"cpp": 21, "c": 38, "py": 13, "java": 33},
    "pop": {"cpp": 22, "c": 39, "py": 14, "java": 34},
    "push": {"cpp": 25, "c": 42, "py": 15, "java": 37},
    "done": {"cpp": 27, "c": 44, "py": 16, "java": 40},
}


def emit_trace() -> dict[str, Any]:
    values = [2, 1, 2, 4, 3]
    n = len(values)
    result = [-1] * n
    stack: list[int] = []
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
                "array": list(values),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": [values[index] for index in stack] if stack else None,
            }
        )

    add_step(
        "start",
        "Scan left to right; the monotonic stack will hold indices whose next greater value is still unknown.",
        active=[],
        compare=None,
        markers={},
        variables={"n": n},
    )
    for i in range(n):
        while stack and values[stack[-1]] < values[i]:
            j = stack[-1]
            add_step(
                "compare",
                f"Compare stack top a[{j}]={values[j]} with a[{i}]={values[i]}; the top is smaller.",
                active=[],
                compare=[j, i],
                markers={"i": i, "top": j},
                variables={"i": i, "top": j, "top_value": values[j], "value": values[i]},
            )
            stack.pop()
            result[j] = values[i]
            markers = {"i": i}
            if stack:
                markers["top"] = stack[-1]
            add_step(
                "pop",
                f"Pop index {j}: its next greater value is {values[i]}, stored at result[{j}].",
                active=[j],
                compare=None,
                markers=markers,
                variables={"i": i, "popped": j, "next_greater": values[i]},
            )
        if stack:
            j = stack[-1]
            add_step(
                "compare",
                f"Compare stack top a[{j}]={values[j]} with a[{i}]={values[i]}; the top is not smaller, so keep it.",
                active=[],
                compare=[j, i],
                markers={"i": i, "top": j},
                variables={"i": i, "top": j, "top_value": values[j], "value": values[i]},
            )
        stack.append(i)
        add_step(
            "push",
            f"Push index {i} (value {values[i]}) so a larger value to the right can resolve it later.",
            active=[i],
            compare=None,
            markers={"i": i, "top": stack[-1]},
            variables={"i": i, "value": values[i], "stack_depth": len(stack)},
        )
    add_step(
        "done",
        "Indices left on the stack have no greater value to their right and stay -1.",
        active=[],
        compare=None,
        markers={},
        variables={"result": "4 2 4 -1 -1"},
    )
    assert result == [4, 2, 4, -1, -1]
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
