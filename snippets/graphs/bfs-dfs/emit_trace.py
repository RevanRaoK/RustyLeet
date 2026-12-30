#!/usr/bin/env python3
"""Deterministically emit the Graph trace for the bfs-dfs chapter."""

import json
import math
import sys
from pathlib import Path
from typing import Any

INPUT_NODES = 6
INPUT_EDGES = [(0, 1), (0, 2), (1, 3), (2, 3), (2, 4), (3, 5), (4, 5)]
SOURCE = 0

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 13, "c": 23, "py": 8, "java": 20},
    "pop": {"cpp": 37, "c": 128, "py": 29, "java": 64},
    "edge": {"cpp": 40, "c": 132, "py": 33, "java": 67},
    "distance": {"cpp": 42, "c": 134, "py": 35, "java": 69},
    "sort": {"cpp": 25, "c": 93, "py": 20, "java": 48},
    "done": {"cpp": 71, "c": 160, "py": 58, "java": 98},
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
    edge_index: dict[tuple[int, int], int] = {}
    for idx, (u, v) in enumerate(INPUT_EDGES):
        adj[u].append(v)
        adj[v].append(u)
        edge_index[(u, v)] = idx
        edge_index[(v, u)] = idx
    for row in adj:
        row.sort()

    visited = [False] * n
    dist: list[int | None] = [None] * n
    queue: list[int] = [SOURCE]
    visited[SOURCE] = True
    dist[SOURCE] = 0
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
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
                "visited": [i for i in range(n) if visited[i]],
                "frontier": list(queue),
                "active_node": active_node,
                "active_edge": active_edge,
                "distances": [
                    None if value is None else int(value) for value in dist
                ],
            }
        )

    add_step(
        "start",
        f"Start BFS from source {SOURCE}: mark it visited with distance 0 and enqueue it.",
        active_node=SOURCE,
        active_edge=None,
        variables={"source": SOURCE, "n": n, "m": len(edges)},
    )

    bfs_order: list[int] = []
    while queue:
        u = queue.pop(0)
        bfs_order.append(u)
        add_step(
            "pop",
            f"Dequeue vertex {u} at distance {dist[u]} and scan its neighbors ascending.",
            active_node=u,
            active_edge=None,
            variables={"node": u, "distance": dist[u], "queue_len": len(queue)},
        )
        for v in adj[u]:
            e_idx = edge_index[(u, v)]
            if visited[v]:
                add_step(
                    "edge",
                    f"Neighbor {v} of {u} is already visited; skip it.",
                    active_node=u,
                    active_edge=e_idx,
                    variables={
                        "from": u,
                        "to": v,
                        "action": "skip",
                        "distance": dist[v],
                    },
                )
            else:
                visited[v] = True
                dist[v] = int(dist[u]) + 1
                queue.append(v)
                add_step(
                    "distance",
                    f"Discover {v} from {u}: mark visited, set distance "
                    f"{dist[v]}, and append it to the queue.",
                    active_node=u,
                    active_edge=e_idx,
                    variables={
                        "from": u,
                        "to": v,
                        "action": "discover",
                        "distance": dist[v],
                    },
                )

    assert bfs_order == [0, 1, 2, 3, 4, 5]
    assert dist == [0, 1, 1, 2, 2, 3]
    add_step(
        "done",
        "BFS is complete: visited order "
        + " ".join(str(v) for v in bfs_order)
        + " with distances "
        + " ".join(str(d) for d in dist)
        + ".",
        active_node=None,
        active_edge=None,
        variables={
            "bfs_order": bfs_order,
            "distances": dist,
            "visited_count": sum(1 for item in visited if item),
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
