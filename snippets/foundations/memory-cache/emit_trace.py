#!/usr/bin/env python3
"""Deterministically emit the Grid2D row-major vs column-major walk trace."""

import json
import sys
from pathlib import Path
from typing import Any

ROWS = 4
COLS = 4
LINE_SIZE = 4

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 10, "c": 9, "py": 5, "java": 20},
    "row_visit": {"cpp": 19, "c": 18, "py": 16, "java": 29},
    "switch": {"cpp": 26, "c": 25, "py": 21, "java": 36},
    "col_visit": {"cpp": 29, "c": 28, "py": 24, "java": 39},
    "done": {"cpp": 38, "c": 37, "py": 30, "java": 48},
}

GRID = [[r * COLS + c for c in range(COLS)] for r in range(ROWS)]


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []
    row_visited: list[list[int]] = []
    col_visited: list[list[int]] = []
    row_misses = 0
    previous = -1

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[list[int]],
        visited: list[list[int]],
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
                "grid": [list(row) for row in GRID],
                "active": [list(cell) for cell in active],
                "visited": [list(cell) for cell in visited],
                "path": [list(cell) for cell in path],
                "frontier": [list(cell) for cell in frontier],
            }
        )

    add_step(
        "start",
        "Grid is stored row-major with address = row * 4 + col; one cache line holds 4 entries, so each row is one line.",
        active=[],
        visited=[],
        path=[],
        frontier=[[0, 0]],
        variables={"rows": ROWS, "cols": COLS, "line_size": LINE_SIZE},
    )

    for row in range(ROWS):
        for col in range(COLS):
            address = row * COLS + col
            line = address // LINE_SIZE
            hit = line == previous
            if not hit:
                row_misses += 1
                previous = line
            row_visited.append([row, col])
            next_frontier: list[list[int]] = []
            if col + 1 < COLS:
                next_frontier = [[row, col + 1]]
            elif row + 1 < ROWS:
                next_frontier = [[row + 1, 0]]
            add_step(
                "row_visit",
                f"Row-major steps into ({row}, {col}), address {address} on line {line}; "
                f"{'hit' if hit else 'miss'}, running misses {row_misses}.",
                active=[[row, col]],
                visited=list(row_visited),
                path=list(row_visited),
                frontier=next_frontier,
                variables={
                    "row": row,
                    "col": col,
                    "address": address,
                    "line": line,
                    "row_misses": row_misses,
                },
            )

    add_step(
        "switch",
        f"Row-major walk finished with {row_misses} misses. Switch to column-major order with a cold cache.",
        active=[],
        visited=[],
        path=[],
        frontier=[[0, 0]],
        variables={"row_misses": row_misses},
    )

    col_misses = 0
    previous = -1
    for col in range(COLS):
        for row in range(ROWS):
            address = row * COLS + col
            line = address // LINE_SIZE
            hit = line == previous
            if not hit:
                col_misses += 1
                previous = line
            col_visited.append([row, col])
            next_frontier = []
            if row + 1 < ROWS:
                next_frontier = [[row + 1, col]]
            elif col + 1 < COLS:
                next_frontier = [[0, col + 1]]
            add_step(
                "col_visit",
                f"Column-major steps into ({row}, {col}), address {address} on line {line}; "
                f"{'hit' if hit else 'miss'}, running misses {col_misses}.",
                active=[[row, col]],
                visited=list(col_visited),
                path=list(col_visited),
                frontier=next_frontier,
                variables={
                    "row": row,
                    "col": col,
                    "address": address,
                    "line": line,
                    "col_misses": col_misses,
                },
            )

    add_step(
        "done",
        f"Same 16 cells, different order: row-major paid {row_misses} misses and column-major paid {col_misses}.",
        active=[],
        visited=list(col_visited),
        path=[],
        frontier=[],
        variables={"row_misses": row_misses, "col_misses": col_misses},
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
