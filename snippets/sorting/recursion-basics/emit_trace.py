#!/usr/bin/env python3
"""Deterministically emit the RecursionTree trace for the recursion-basics chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_A = 1071
INPUT_B = 462

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "call_root": {"cpp": 22, "c": 21, "py": 18, "java": 31},
    "call_recursive": {"cpp": 8, "c": 9, "py": 7, "java": 11},
    "check": {"cpp": 5, "c": 6, "py": 5, "java": 8},
    "base_return": {"cpp": 6, "c": 7, "py": 6, "java": 9},
    "return_recursive": {"cpp": 8, "c": 9, "py": 7, "java": 11},
    "done": {"cpp": 22, "c": 21, "py": 18, "java": 31},
}


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []
    frames: list[dict[str, Any]] = []
    stack: list[int] = []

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
        *,
        active: int | None,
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
                "call_stack": list(stack),
            }
        )

    def call(a: int, b: int, parent: int | None, op: str) -> int:
        idx = len(frames)
        frames.append(
            {
                "id": f"f{idx}",
                "parent": parent,
                "label": f"gcd({a}, {b})",
                "args": [str(a), str(b)],
                "return_value": None,
                "state": "active",
            }
        )
        stack.append(idx)
        depth = len(stack)
        add_step(
            op,
            f"Call gcd({a}, {b}) at depth {depth}.",
            active=idx,
            variables={"a": a, "b": b, "depth": depth},
        )
        add_step(
            "check",
            f"Check the base case: is b = {b} equal to zero?",
            active=idx,
            variables={"a": a, "b": b, "is_base": b == 0},
        )
        if b == 0:
            frames[idx]["state"] = "returned"
            frames[idx]["return_value"] = str(a)
            add_step(
                "base_return",
                f"Base case reached; gcd({a}, 0) returns {a}.",
                active=idx,
                variables={"a": a, "b": b, "return_value": a},
            )
            stack.pop()
            return a

        remainder = a % b
        result = call(b, remainder, idx, "call_recursive")
        frames[idx]["state"] = "returned"
        frames[idx]["return_value"] = str(result)
        add_step(
            "return_recursive",
            f"gcd({a}, {b}) reuses the result from gcd({b}, {remainder}) and returns {result}.",
            active=idx,
            variables={"a": a, "b": b, "remainder": remainder, "return_value": result},
        )
        stack.pop()
        return result

    result = call(INPUT_A, INPUT_B, None, "call_root")
    add_step(
        "done",
        f"The stack is empty and gcd({INPUT_A}, {INPUT_B}) = {result}.",
        active=None,
        variables={"a": INPUT_A, "b": INPUT_B, "result": result},
    )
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
        print(f"emit_trace: mismatch in {path}", file=sys.stderr)
        return 1
    print(
        "Usage: emit_trace.py [--check <trace.json> | --write <trace.json>]",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
