#!/usr/bin/env python3
"""Deterministically emit the Grid2D trace for the LIS & LCS chapter."""

import json
import sys
from pathlib import Path
from typing import Any

SEQ_A = [3, 1, 4, 1, 5]
SEQ_B = [1, 4, 1, 5, 9]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 22, "c": 15, "py": 12, "java": 30},
    "match": {"cpp": 28, "c": 64, "py": 19, "java": 36},
    "mismatch": {"cpp": 30, "c": 66, "py": 21, "java": 38},
    "done": {"cpp": 35, "c": 73, "py": 23, "java": 45},
}


def emit_trace() -> dict[str, Any]:
    n = len(SEQ_A)
    m = len(SEQ_B)
    dp = [[0] * (m + 1) for _ in range(n + 1)]
    visited: list[list[int]] = []
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[list[int]],
        path: list[list[int]],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "grid": [list(row) for row in dp],
                "active": [list(cell) for cell in active],
                "visited": [list(cell) for cell in visited],
                "path": [list(cell) for cell in path],
                "frontier": [],
            }
        )

    add_step(
        "start",
        "Base row 0 and column 0 stay zero; the 6 by 6 table is ready to fill.",
        active=[],
        path=[],
        variables={"n": n, "m": m},
    )

    for i in range(1, n + 1):
        for j in range(1, m + 1):
            av = SEQ_A[i - 1]
            bv = SEQ_B[j - 1]
            up = dp[i - 1][j]
            left = dp[i][j - 1]
            diag = dp[i - 1][j - 1]
            if av == bv:
                dp[i][j] = diag + 1
                op = "match"
                narration = (
                    f"Match: A[{i}] = {av} equals B[{j}] = {bv}; take diagonal "
                    f"{diag} plus 1 for length {dp[i][j]}."
                )
            else:
                dp[i][j] = up if up >= left else left
                op = "mismatch"
                narration = (
                    f"Mismatch: A[{i}] = {av} differs from B[{j}] = {bv}; take "
                    f"the larger of up {up} and left {left}, giving {dp[i][j]}."
                )
            visited.append([i, j])
            add_step(
                op,
                narration,
                active=[[i, j]],
                path=[],
                variables={
                    "row": i,
                    "col": j,
                    "a": av,
                    "b": bv,
                    "up": up,
                    "left": left,
                    "diag": diag,
                    "length": dp[i][j],
                },
            )

    assert dp[n][m] == 4
    path: list[list[int]] = []
    i = n
    j = m
    while i > 0 and j > 0:
        if SEQ_A[i - 1] == SEQ_B[j - 1]:
            path.append([i, j])
            i -= 1
            j -= 1
        elif dp[i - 1][j] >= dp[i][j - 1]:
            i -= 1
        else:
            j -= 1
    path.reverse()

    add_step(
        "done",
        "The bottom-right entry is 4; the highlighted match cells trace one "
        "longest common subsequence.",
        active=[[n, m]],
        path=path,
        variables={"answer": dp[n][m], "matches": len(path)},
    )
    return {"kind": "grid_2d", "steps": steps}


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
