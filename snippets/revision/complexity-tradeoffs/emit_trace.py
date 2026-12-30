#!/usr/bin/env python3
"""Deterministically emit the RecursionTree trace for the complexity-tradeoffs chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_N = 6

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 26, "c": 27, "py": 19, "java": 28},
    "base_enter": {"cpp": 7, "c": 8, "py": 5, "java": 9},
    "base_exit": {"cpp": 8, "c": 9, "py": 6, "java": 10},
    "cache_enter": {"cpp": 10, "c": 11, "py": 7, "java": 12},
    "cache_exit": {"cpp": 11, "c": 12, "py": 8, "java": 13},
    "compute_enter": {"cpp": 13, "c": 14, "py": 9, "java": 15},
    "store_exit": {"cpp": 15, "c": 16, "py": 11, "java": 17},
    "done": {"cpp": 27, "c": 28, "py": 19, "java": 28},
}


def emit_trace() -> dict[str, Any]:
    memo: dict[int, int] = {}
    frames: list[dict[str, Any]] = []
    steps: list[dict[str, Any]] = []
    stack: list[int] = []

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

    def fib(n: int, parent: int | None) -> int:
        idx = len(frames)
        frames.append(
            {
                "id": f"f{idx}",
                "parent": parent,
                "label": f"fib({n})",
                "args": [str(n)],
                "return_value": None,
                "state": "active",
            }
        )
        stack.append(idx)
        if n <= 1:
            kind = "base"
            add_step(
                "base_enter",
                f"Call fib({n}); base case returns {n} immediately.",
                idx,
                {"n": n, "memo_keys": sorted(memo)},
            )
            result = n
            return_value = str(result)
            exit_op = "base_exit"
            exit_narration = f"Base case fib({n}) returns {result}."
        elif n in memo:
            kind = "cache"
            add_step(
                "cache_enter",
                f"Call fib({n}); memo already stores {memo[n]}, so reuse it instead of recursing.",
                idx,
                {"n": n, "memo_keys": sorted(memo)},
            )
            result = memo[n]
            return_value = f"{result} (cached)"
            exit_op = "cache_exit"
            exit_narration = f"Cache hit: fib({n}) returns {result} without new work."
        else:
            kind = "compute"
            add_step(
                "compute_enter",
                f"Call fib({n}); not cached yet, so branch into fib({n - 1}) and fib({n - 2}).",
                idx,
                {"n": n, "memo_keys": sorted(memo)},
            )
            left = fib(n - 1, idx)
            right = fib(n - 2, idx)
            result = left + right
            memo[n] = result
            return_value = str(result)
            exit_op = "store_exit"
            exit_narration = f"Combine {left} + {right} = {result} and store memo[{n}]."
        frames[idx]["state"] = "returned"
        frames[idx]["return_value"] = return_value
        stack.pop()
        active = stack[-1] if stack else None
        values = {"n": n, "result": result, "memo_keys": sorted(memo)}
        add_step(exit_op, exit_narration, active, values)
        return result

    add_step(
        "start",
        f"Start top-down memoized fib({INPUT_N}) with an empty memo table.",
        None,
        {"n": INPUT_N, "memo_keys": []},
    )
    answer = fib(INPUT_N, None)
    assert answer == 8
    add_step(
        "done",
        f"fib({INPUT_N}) = {answer}; memoization removed duplicate subtrees from the call tree.",
        None,
        {"n": INPUT_N, "answer": answer, "memo_keys": sorted(memo)},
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
