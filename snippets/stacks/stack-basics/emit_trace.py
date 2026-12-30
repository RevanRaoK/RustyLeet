#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the stack-basics chapter."""

import json
import sys
from pathlib import Path
from typing import Any

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 10, "c": 9, "py": 9, "java": 21},
    "push": {"cpp": 23, "c": 32, "py": 17, "java": 28},
    "pop": {"cpp": 28, "c": 37, "py": 23, "java": 33},
    "top": {"cpp": 36, "c": 44, "py": 28, "java": 39},
    "size": {"cpp": 39, "c": 47, "py": 30, "java": 42},
    "done": {"cpp": 42, "c": 50, "py": 31, "java": 45},
}


def emit_trace() -> dict[str, Any]:
    stack: list[int] = []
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
                "array": list(stack),
                "active": list(active),
                "compare": None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    add_step(
        "start",
        "Start with an empty stack; the top index is undefined until the first push.",
        active=[],
        markers={},
        variables={"size": 0},
    )
    for value in (5, 8, 3):
        stack.append(value)
        add_step(
            "push",
            f"Push {value} onto the top; the stack grows at the right end.",
            active=[len(stack) - 1],
            markers={"top": len(stack) - 1},
            variables={"op": "push", "value": value, "size": len(stack)},
        )
    add_step(
        "top",
        "Peek the top element 3 without changing the stack.",
        active=[len(stack) - 1],
        markers={"top": len(stack) - 1},
        variables={"op": "top", "result": 3, "size": len(stack)},
    )
    popped = stack.pop()
    add_step(
        "pop",
        f"Pop removes the top value {popped}; only 5 and 8 remain.",
        active=[len(stack) - 1],
        markers={"top": len(stack) - 1},
        variables={"op": "pop", "popped": popped, "size": len(stack)},
    )
    stack.append(7)
    add_step(
        "push",
        "Push 7 onto the top after the pop; the vacated slot is reused.",
        active=[len(stack) - 1],
        markers={"top": len(stack) - 1},
        variables={"op": "push", "value": 7, "size": len(stack)},
    )
    add_step(
        "size",
        "Query size while three elements sit on the stack; it reports 3 without mutating anything.",
        active=[len(stack) - 1],
        markers={"top": len(stack) - 1},
        variables={"op": "size", "result": len(stack)},
    )
    popped = stack.pop()
    add_step(
        "pop",
        f"Pop removes 7 again; the final stack is 5 at the bottom and 8 at the top.",
        active=[len(stack) - 1],
        markers={"top": len(stack) - 1},
        variables={"op": "pop", "popped": popped, "size": len(stack)},
    )
    add_step(
        "done",
        "Final stack from bottom to top is 5 8; the top sits at index 1.",
        active=[len(stack) - 1],
        markers={"top": len(stack) - 1},
        variables={"size": len(stack), "result": "5 8"},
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
