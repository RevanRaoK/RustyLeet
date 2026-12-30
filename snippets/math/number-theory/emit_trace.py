#!/usr/bin/env python3
"""Deterministically emit the RecursionTree trace for Euclid's algorithm."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_A = 144
INPUT_B = 89

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "enter": {"cpp": 4, "c": 5, "py": 4, "java": 7},
    "base": {"cpp": 6, "c": 7, "py": 6, "java": 9},
    "unwind": {"cpp": 8, "c": 9, "py": 7, "java": 11},
}


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []
    frames: list[dict[str, Any]] = []

    def stack_for(index: int) -> list[int]:
        stack: list[int] = []
        current: int | None = index
        while current is not None:
            stack.append(current)
            current = frames[current]["parent"]
        stack.reverse()
        return stack

    def snapshot_frames() -> list[dict[str, Any]]:
        return [
            {
                "id": frame["id"],
                "parent": frame["parent"],
                "label": frame["label"],
                "args": list(frame["args"]),
                "return_value": frame["return_value"],
                "state": frame["state"],
            }
            for frame in frames
        ]

    def add_step(
        op: str,
        narration: str,
        active: int,
        call_stack: list[int],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "frames": snapshot_frames(),
                "active": active,
                "call_stack": list(call_stack),
            }
        )

    def walk(a: int, b: int, parent: int | None) -> int:
        index = len(frames)
        frames.append(
            {
                "id": f"f{index}",
                "parent": parent,
                "label": f"gcd({a}, {b})",
                "args": [str(a), str(b)],
                "return_value": None,
                "state": "active",
            }
        )
        stack = stack_for(index)
        if b == 0:
            add_step(
                "enter",
                f"Call gcd({a}, 0): the second argument is zero, so this is the base case.",
                index,
                stack,
                {"a": a, "b": b},
            )
            frames[index]["return_value"] = str(a)
            frames[index]["state"] = "returned"
            add_step(
                "base",
                f"Base case gcd({a}, 0) returns {a}.",
                index,
                stack,
                {"a": a, "b": b, "result": a},
            )
            return a

        remainder = a % b
        add_step(
            "enter",
            f"Call gcd({a}, {b}): {a} mod {b} = {remainder}, so recurse on "
            f"gcd({b}, {remainder}).",
            index,
            stack,
            {"a": a, "b": b, "remainder": remainder},
        )
        result = walk(b, remainder, index)
        frames[index]["return_value"] = str(result)
        frames[index]["state"] = "returned"
        add_step(
            "unwind",
            f"gcd({a}, {b}) receives {result} from gcd({b}, {remainder}) and "
            f"returns {result}.",
            index,
            stack,
            {"a": a, "b": b, "remainder": remainder, "result": result},
        )
        return result

    total = walk(INPUT_A, INPUT_B, None)
    assert total == 1
    return {"kind": "recursion_tree", "steps": steps}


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
