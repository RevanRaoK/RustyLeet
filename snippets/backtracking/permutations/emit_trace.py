#!/usr/bin/env python3
"""Deterministically emit the RecursionTree trace for the permutations chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [1, 2, 3]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 54, "c": 85, "py": 28, "java": 53},
    "enter": {"cpp": 20, "c": 32, "py": 9, "java": 19},
    "leaf": {"cpp": 21, "c": 33, "py": 10, "java": 20},
    "exit": {"cpp": 34, "c": 45, "py": 19, "java": 31},
    "done": {"cpp": 55, "c": 89, "py": 28, "java": 54},
}


def emit_trace() -> dict[str, Any]:
    values = list(INPUT_VALUES)
    frames: list[dict[str, Any]] = []
    steps: list[dict[str, Any]] = []
    stack: list[int] = []
    used = [False] * len(values)
    leaves = 0

    def snapshot_frames() -> list[dict[str, Any]]:
        return [dict(frame) for frame in frames]

    def add_step(
        op: str,
        narration: str,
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

    def fmt(cur: list[int]) -> str:
        return "[" + ", ".join(str(value) for value in cur) + "]"

    def used_str() -> str:
        return "[" + ",".join("1" if flag else "0" for flag in used) + "]"

    def permute(depth: int, cur: list[int], parent: int | None) -> None:
        nonlocal leaves
        idx = len(frames)
        frames.append(
            {
                "id": f"f{idx}",
                "parent": parent,
                "label": f"permute(depth={depth}, cur={fmt(cur)})",
                "args": [f"depth={depth}", f"cur={fmt(cur)}"],
                "return_value": None,
                "state": "active",
            }
        )
        stack.append(idx)
        before = leaves
        if depth == len(values):
            leaves += 1
            add_step(
                "leaf",
                f"Leaf reached: emit permutation {fmt(cur)}.",
                idx,
                {"depth": depth, "cur": list(cur), "used": used_str()},
            )
        else:
            add_step(
                "enter",
                f"Choose the next unused value for permutation {fmt(cur)}; used flags {used_str()}.",
                idx,
                {"depth": depth, "cur": list(cur), "used": used_str()},
            )
        if depth < len(values):
            for i in range(len(values)):
                if used[i]:
                    continue
                used[i] = True
                permute(depth + 1, cur + [values[i]], idx)
                used[i] = False
        produced = leaves - before
        frames[idx]["state"] = "returned"
        frames[idx]["return_value"] = str(produced)
        stack.pop()
        active = stack[-1] if stack else None
        unit = "leaf" if produced == 1 else "leaves"
        add_step(
            "exit",
            f"Backtrack from partial permutation {fmt(cur)}; subtree produced {produced} {unit}.",
            active,
            {
                "depth": depth,
                "cur": list(cur),
                "subtree_leaves": produced,
            },
        )

    add_step(
        "start",
        f"Start permutation search for sorted values {fmt(values)}.",
        None,
        {"n": len(values), "values": list(values)},
    )
    permute(0, [], None)
    assert leaves == 6
    add_step(
        "done",
        f"All {leaves} permutations emitted in lexicographic order.",
        None,
        {"permutations": leaves},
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
