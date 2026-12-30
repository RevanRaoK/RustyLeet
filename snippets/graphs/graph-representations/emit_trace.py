#!/usr/bin/env python3
"""Deterministically emit the Graph trace for the graph-representations chapter."""

import json
import math
import sys
from pathlib import Path
from typing import Any

INPUT_NODES = 5
INPUT_EDGES = [(0, 1), (0, 2), (1, 2), (1, 3), (2, 4), (3, 4)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 10, "c": 20, "py": 8, "java": 20},
    "edge": {"cpp": 20, "c": 87, "py": 16, "java": 43},
    "sort": {"cpp": 24, "c": 92, "py": 19, "java": 47},
    "row": {"cpp": 33, "c": 102, "py": 21, "java": 57},
    "done": {"cpp": 26, "c": 95, "py": 20, "java": 50},
}


def layout(count: int) -> list[tuple[float, float]]:
    coords: list[tuple[float, float]] = []
    for i in range(count):
        angle = -math.pi / 2.0 + 2.0 * math.pi * i / max(count, 1)
        x = round(150.0 + 90.0 * math.cos(angle), 2)
        y = round(150.0 + 90.0 * math.sin(angle), 2)
        coords.append((x, y))
    return coords


def make_nodes(count: int) -> list[dict[str, Any]]:
    coords = layout(count)
    return [
        {"id": f"v{i}", "label": str(i), "x": coords[i][0], "y": coords[i][1]}
        for i in range(count)
    ]


def emit_trace() -> dict[str, Any]:
    n = INPUT_NODES
    edges = [
        {"from": u, "to": v, "weight": None, "directed": False, "label": None}
        for u, v in INPUT_EDGES
    ]
    nodes = make_nodes(n)
    adj: list[list[int]] = [[] for _ in range(n)]
    degrees = [0] * n
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        visited: list[int],
        frontier: list[int],
        active_node: int | None,
        active_edge: int | None,
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": [dict(node) for node in nodes],
                "edges": [dict(edge) for edge in edges],
                "visited": list(visited),
                "frontier": list(frontier),
                "active_node": active_node,
                "active_edge": active_edge,
                "distances": [count for count in degrees],
            }
        )

    add_step(
        "start",
        f"Initialize {n} empty adjacency lists; degree counters start at zero.",
        visited=[],
        frontier=[],
        active_node=None,
        active_edge=None,
        variables={"n": n, "m": len(edges)},
    )

    touched: set[int] = set()
    for e, (u, v) in enumerate(INPUT_EDGES):
        adj[u].append(v)
        adj[v].append(u)
        degrees[u] += 1
        degrees[v] += 1
        touched.add(u)
        touched.add(v)
        add_step(
            "edge",
            f"Insert undirected edge {u}-{v}: append {v} to row {u} and {u} to row {v}; "
            f"degree counters become {degrees[u]} and {degrees[v]}.",
            visited=sorted(touched),
            frontier=[u, v],
            active_node=u,
            active_edge=e,
            variables={
                "edge": e,
                "u": u,
                "v": v,
                "degree_u": degrees[u],
                "degree_v": degrees[v],
            },
        )

    for i in range(n):
        adj[i].sort()
        add_step(
            "sort",
            f"Sort adjacency row {i} ascending: "
            + (" ".join(str(x) for x in adj[i]) if adj[i] else "(empty)")
            + ".",
            visited=list(range(i + 1)),
            frontier=list(adj[i]),
            active_node=i,
            active_edge=None,
            variables={
                "vertex": i,
                "degree": degrees[i],
                "row": list(adj[i]),
            },
        )

    add_step(
        "done",
        "Every adjacency row is sorted; degree line and neighbor rows are ready.",
        visited=list(range(n)),
        frontier=[],
        active_node=None,
        active_edge=None,
        variables={
            "n": n,
            "m": len(edges),
            "degrees": list(degrees),
            "total_entries": sum(degrees),
        },
    )
    return {"kind": "graph", "steps": steps}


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
