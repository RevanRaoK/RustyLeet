#!/usr/bin/env python3
"""Deterministically emit the Grid2D trace for the grid DP chapter."""

import json
import sys
from pathlib import Path
from typing import Any

GRID = [
    [3, 1, 4, 1, 5],
    [9, 2, 6, 5, 3],
    [5, 8, 9, 7, 9],
    [3, 2, 3, 8, 4],
]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 25, "c": 35, "py": 17, "java": 34},
    "cell": {"cpp": 43, "c": 56, "py": 31, "java": 57},
    "done": {"cpp": 50, "c": 63, "py": 35, "java": 64},
}


def emit_trace() -> dict[str, Any]:
    rows = len(GRID)
    cols = len(GRID[0])
    inf = 4_000_000_000_000_000_000
    dp = [[inf] * cols for _ in range(rows)]
    shown = [[0] * cols for _ in range(rows)]
    visited: list[list[int]] = []
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[list[int]],
        path: list[list[int]],
        frontier: list[list[int]],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "grid": [list(row) for row in shown],
                "active": [list(cell) for cell in active],
                "visited": [list(cell) for cell in visited],
                "path": [list(cell) for cell in path],
                "frontier": [list(cell) for cell in frontier],
            }
        )

    add_step(
        "start",
        "Initialize the DP table for a 4 by 5 grid; every cell still reads zero.",
        active=[],
        path=[],
        frontier=[],
        variables={"rows": rows, "cols": cols},
    )

    for i in range(rows):
        for j in range(cols):
            if GRID[i][j] == -1:
                continue
            if i == 0 and j == 0:
                dp[i][j] = GRID[i][j]
                narration = (
                    f"Start cell: dp[0][0] = toll {GRID[i][j]}."
                )
            else:
                if i > 0:
                    best = dp[i - 1][j]
                    chosen = "up"
                else:
                    best = inf
                    chosen = ""
                if j > 0 and dp[i][j - 1] < best:
                    best = dp[i][j - 1]
                    chosen = "left"
                dp[i][j] = best + GRID[i][j]
                up = dp[i - 1][j] if i > 0 else None
                left = dp[i][j - 1] if j > 0 else None
                if i == 0:
                    narration = (
                        f"Cell ({i},{j}): only the left predecessor {left} exists, "
                        f"so dp[{i}][{j}] = {left} + {GRID[i][j]} = {dp[i][j]}."
                    )
                elif j == 0:
                    narration = (
                        f"Cell ({i},{j}): only the upper predecessor {up} exists, "
                        f"so dp[{i}][{j}] = {up} + {GRID[i][j]} = {dp[i][j]}."
                    )
                else:
                    narration = (
                        f"Cell ({i},{j}): compare up {up} with left {left}, take "
                        f"{best} from {chosen}, then add {GRID[i][j]} for {dp[i][j]}."
                    )
            shown[i][j] = dp[i][j]
            visited.append([i, j])
            add_step(
                "cell",
                narration,
                active=[[i, j]],
                path=[],
                frontier=[],
                variables={
                    "row": i,
                    "col": j,
                    "toll": GRID[i][j],
                    "up": dp[i - 1][j] if i > 0 else None,
                    "left": dp[i][j - 1] if j > 0 else None,
                    "dp": dp[i][j],
                },
            )

    assert dp[rows - 1][cols - 1] == 30
    path = [[rows - 1, cols - 1]]
    i = rows - 1
    j = cols - 1
    while i > 0 or j > 0:
        if i > 0 and (j == 0 or dp[i - 1][j] <= dp[i][j - 1]):
            i -= 1
        else:
            j -= 1
        path.append([i, j])
    path.reverse()

    add_step(
        "done",
        "The bottom-right cell holds 30; walking back through the cheaper "
        "predecessor marks one optimal path.",
        active=[[rows - 1, cols - 1]],
        path=path,
        frontier=[],
        variables={
            "answer": dp[rows - 1][cols - 1],
            "path_length": len(path),
        },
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
