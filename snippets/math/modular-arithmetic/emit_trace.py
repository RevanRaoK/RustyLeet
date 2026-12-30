#!/usr/bin/env python3
"""Deterministically emit the RecursionTree trace for fast exponentiation."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_BASE = 3
INPUT_EXP = 100
INPUT_MOD = 1000

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "enter": {"cpp": 4, "c": 5, "py": 4, "java": 7},
    "base": {"cpp": 7, "c": 7, "py": 6, "java": 9},
    "unwind": {"cpp": 10, "c": 10, "py": 8, "java": 12},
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

    def walk(base: int, exp: int, mod: int, parent: int | None) -> int:
        index = len(frames)
        frames.append(
            {
                "id": f"f{index}",
                "parent": parent,
                "label": f"pow({base}, {exp}) mod {mod}",
                "args": [str(base), str(exp), str(mod)],
                "return_value": None,
                "state": "active",
            }
        )
        stack = stack_for(index)
        if exp == 0:
            add_step(
                "enter",
                f"Call pow({base}, 0, {mod}): the exponent is zero, so this is the base case.",
                index,
                stack,
                {"base": base, "exp": 0, "mod": mod},
            )
            result = 1 % mod
            frames[index]["return_value"] = str(result)
            frames[index]["state"] = "returned"
            add_step(
                "base",
                f"Base case: {base}^0 mod {mod} = 1 mod {mod} = {result}.",
                index,
                stack,
                {"base": base, "exp": 0, "mod": mod, "result": result},
            )
            return result

        half_exp = exp // 2
        parity = "odd" if exp % 2 != 0 else "even"
        add_step(
            "enter",
            f"Call pow({base}, {exp}, {mod}): {parity} exponent, so first compute "
            f"pow({base}, {half_exp}, {mod}).",
            index,
            stack,
            {"base": base, "exp": exp, "half_exp": half_exp, "mod": mod},
        )
        half = walk(base, half_exp, mod, index)
        squared = (half * half) % mod
        result = squared
        if exp % 2 != 0:
            result = (squared * (base % mod)) % mod
        frames[index]["return_value"] = str(result)
        frames[index]["state"] = "returned"
        add_step(
            "unwind",
            f"pow({base}, {exp}, {mod}): half result {half}, squared mod {mod} "
            f"= {squared}, {parity} exponent gives {result}.",
            index,
            stack,
            {
                "base": base,
                "exp": exp,
                "half_exp": half_exp,
                "mod": mod,
                "half_result": half,
                "squared": squared,
                "result": result,
            },
        )
        return result

    result = walk(INPUT_BASE, INPUT_EXP, INPUT_MOD, None)
    assert result == 1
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
