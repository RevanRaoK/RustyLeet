#!/usr/bin/env python3
"""Deterministically emit the Grid2D trace for the grid-search chapter."""

import json
import sys
from pathlib import Path
from typing import Any

GRID = [
    [0, 0, 1],
    [0, 1, 0],
    [0, 0, 0],
]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 62, "c": 80, "py": 40, "java": 68},
    "scan": {"cpp": 20, "c": 20, "py": 13, "java": 20},
    "enter": {"cpp": 24, "c": 27, "py": 16, "java": 27},
    "found": {"cpp": 10, "c": 9, "py": 7, "java": 12},
    "exhausted": {"cpp": 31, "c": 34, "py": 21, "java": 34},
    "backtrack": {"cpp": 28, "c": 32, "py": 19, "java": 32},
}


def emit_trace() -> dict[str, Any]:
    rows = len(GRID)
    cols = len(GRID[0])
    steps: list[dict[str, Any]] = []
    path: list[list[int]] = []
    on_path: set[tuple[int, int]] = set()
    visited_all: list[list[int]] = []

    def add_step(
        op: str,
        narration: str,
        active: list[list[int]],
        frontier: list[list[int]],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "grid": [list(row) for row in GRID],
                "active": [list(cell) for cell in active],
                "visited": [list(cell) for cell in visited_all],
                "path": [list(cell) for cell in path],
                "frontier": [list(cell) for cell in frontier],
            }
        )

    def fmt_cell(cell: tuple[int, int]) -> str:
        return f"({cell[0]},{cell[1]})"

    def candidates(r: int, c: int) -> list[list[int]]:
        result: list[list[int]] = []
        for dr, dc in ((0, 1), (1, 0), (0, -1), (-1, 0)):
            nr = r + dr
            nc = c + dc
            if nr < 0 or nr >= rows or nc < 0 or nc >= cols:
                continue
            if GRID[nr][nc] != 0 or (nr, nc) in on_path:
                continue
            result.append([nr, nc])
        return result

    start = (0, 0)
    path.append([0, 0])
    on_path.add(start)
    visited_all.append([0, 0])
    add_step(
        "start",
        "Start at (0,0); moves are tried in right, down, left, up order.",
        [[0, 0]],
        candidates(0, 0),
        {"rows": rows, "cols": cols, "path_length": 1},
    )

    def dfs(r: int, c: int) -> bool:
        cands = candidates(r, c)
        if cands:
            text = " ".join(fmt_cell((nr, nc)) for nr, nc in cands)
        else:
            text = "none"
        add_step(
            "scan",
            f"At {fmt_cell((r, c))}, legal unvisited neighbors are {text}.",
            [[r, c]],
            cands,
            {"r": r, "c": c, "candidate_count": len(cands)},
        )
        for nr, nc in cands:
            on_path.add((nr, nc))
            path.append([nr, nc])
            visited_all.append([nr, nc])
            is_target = nr == rows - 1 and nc == cols - 1
            enter_frontier = [] if is_target else candidates(nr, nc)
            add_step(
                "enter",
                f"Step into {fmt_cell((nr, nc))}; push it onto the current path.",
                [[nr, nc]],
                enter_frontier,
                {"r": nr, "c": nc, "path_length": len(path)},
            )
            if is_target:
                add_step(
                    "found",
                    f"Reached target {fmt_cell((nr, nc))}; unwind with this path.",
                    [[nr, nc]],
                    [],
                    {"r": nr, "c": nc, "path_length": len(path)},
                )
                return True
            if dfs(nr, nc):
                return True
            path.pop()
            on_path.remove((nr, nc))
            add_step(
                "backtrack",
                f"Backtrack from {fmt_cell((nr, nc))} to {fmt_cell((r, c))}; try the next direction.",
                [[r, c]],
                candidates(r, c),
                {"r": r, "c": c, "path_length": len(path)},
            )
        add_step(
            "exhausted",
            f"Every direction from {fmt_cell((r, c))} failed; return false.",
            [[r, c]],
            [],
            {"r": r, "c": c},
        )
        return False

    found = dfs(0, 0)
    assert found
    assert path == [[0, 0], [1, 0], [2, 0], [2, 1], [2, 2]]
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
