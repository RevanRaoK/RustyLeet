#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the 1D DP chapter."""

import json
import sys
from pathlib import Path
from typing import Any

COSTS = [4, 7, 3, 9, 2, 5]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 19, "c": 31, "py": 13, "java": 30},
    "compare": {"cpp": 24, "c": 36, "py": 17, "java": 35},
    "update": {"cpp": 29, "c": 41, "py": 21, "java": 40},
    "done": {"cpp": 35, "c": 47, "py": 25, "java": 46},
}


def emit_trace() -> dict[str, Any]:
    costs = [0] + list(COSTS)
    n = len(COSTS)
    dp = [0] * (n + 1)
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
                "array": list(dp),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    add_step(
        "start",
        "Base state: dp[0] = 0, and every later step is still unfilled.",
        active=[0],
        compare=None,
        markers={"sorted": 1, "i": 0},
        variables={"n": n, "dp0": 0},
    )

    for i in range(1, n + 1):
        add_step(
            "compare",
            (
                f"Step {i}: compare dp[{i - 1}] = {dp[i - 1]} with "
                f"dp[{i - 2}] = {dp[i - 2]}."
                if i >= 2
                else f"Step {i}: only one predecessor exists, dp[0] = {dp[0]}."
            ),
            active=[i],
            compare=[i - 1, i - 2] if i >= 2 else None,
            markers=(
                {"i": i, "prev1": i - 1, "prev2": i - 2, "sorted": i}
                if i >= 2
                else {"i": i, "prev1": i - 1, "sorted": i}
            ),
            variables={
                "i": i,
                "prev1": i - 1,
                "prev2": i - 2 if i >= 2 else None,
                "candidates": [dp[i - 1]] if i < 2 else [dp[i - 1], dp[i - 2]],
                "toll": costs[i],
            },
        )
        best = dp[i - 1]
        if i >= 2 and dp[i - 2] < best:
            best = dp[i - 2]
        dp[i] = best + costs[i]
        add_step(
            "update",
            f"Pay toll {costs[i]} on top of best {best}, so dp[{i}] = {dp[i]}.",
            active=[i],
            compare=None,
            markers={"i": i, "sorted": i + 1},
            variables={
                "i": i,
                "best": best,
                "toll": costs[i],
                "dp_i": dp[i],
            },
        )

    assert dp[n] == 14
    add_step(
        "done",
        "Step 6 is finalized, so the minimum toll to reach the top is 14.",
        active=[n],
        compare=None,
        markers={"sorted": n + 1, "answer": n},
        variables={"n": n, "answer": dp[n]},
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
