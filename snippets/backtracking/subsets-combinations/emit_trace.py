#!/usr/bin/env python3
"""Deterministically emit the RecursionTree trace for the subsets-combinations chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [1, 2, 3]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 44, "c": 72, "py": 22, "java": 45},
    "enter": {"cpp": 19, "c": 31, "py": 9, "java": 19},
    "exit": {"cpp": 25, "c": 36, "py": 13, "java": 24},
    "done": {"cpp": 45, "c": 75, "py": 22, "java": 46},
}


def emit_trace() -> dict[str, Any]:
    values = list(INPUT_VALUES)
    frames: list[dict[str, Any]] = []
    steps: list[dict[str, Any]] = []
    stack: list[int] = []
    emitted = 0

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

    def dfs(start: int, cur: list[int], parent: int | None) -> None:
        nonlocal emitted
        idx = len(frames)
        frames.append(
            {
                "id": f"f{idx}",
                "parent": parent,
                "label": f"dfs(start={start}, cur={fmt(cur)})",
                "args": [f"start={start}", f"cur={fmt(cur)}"],
                "return_value": None,
                "state": "active",
            }
        )
        stack.append(idx)
        add_step(
            "enter",
            f"Visit node for subset {fmt(cur)}; emit it, then branch on indices at least {start}.",
            idx,
            {
                "start": start,
                "subset_size": len(cur),
                "subsets_seen": emitted + 1,
            },
        )
        before = emitted
        emitted += 1
        for i in range(start, len(values)):
            dfs(i + 1, cur + [values[i]], idx)
        produced = emitted - before
        frames[idx]["state"] = "returned"
        frames[idx]["return_value"] = f"{produced} emitted"
        stack.pop()
        active = stack[-1] if stack else None
        unit = "subset" if produced == 1 else "subsets"
        add_step(
            "exit",
            f"Return from subset {fmt(cur)}; its subtree emitted {produced} {unit}.",
            active,
            {
                "start": start,
                "subset_size": len(cur),
                "subtree_emitted": produced,
            },
        )

    add_step(
        "start",
        f"Start subset enumeration for sorted values {fmt(values)}.",
        None,
        {"n": len(values), "values": list(values)},
    )
    dfs(0, [], None)
    assert emitted == 2 ** len(values)
    add_step(
        "done",
        f"All {emitted} subsets emitted in lexicographic order; the empty subset comes first.",
        None,
        {"subsets": emitted},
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
