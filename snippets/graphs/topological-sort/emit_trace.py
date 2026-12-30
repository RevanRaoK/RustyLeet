#!/usr/bin/env python3
"""Deterministically emit the Graph trace for the topological-sort chapter."""

import heapq
import json
import math
import sys
from pathlib import Path
from typing import Any

INPUT_NODES = 7
INPUT_EDGES = [
    (0, 1),
    (0, 2),
    (1, 3),
    (1, 4),
    (2, 4),
    (3, 5),
    (4, 5),
    (5, 6),
]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 12, "c": 63, "py": 8, "java": 21},
    "pop": {"cpp": 37, "c": 170, "py": 26, "java": 59},
    "edge": {"cpp": 41, "c": 174, "py": 29, "java": 62},
    "done": {"cpp": 47, "c": 180, "py": 32, "java": 68},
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
        {"from": u, "to": v, "weight": None, "directed": True, "label": None}
        for u, v in INPUT_EDGES
    ]
    nodes = make_nodes(n)
    adj: list[list[int]] = [[] for _ in range(n)]
    indegree = [0] * n
    edge_index: dict[tuple[int, int], int] = {}
    for idx, (u, v) in enumerate(INPUT_EDGES):
        adj[u].append(v)
        indegree[v] += 1
        edge_index[(u, v)] = idx
    for row in adj:
        row.sort()

    ready = [i for i in range(n) if indegree[i] == 0]
    heapq.heapify(ready)
    emitted: list[int] = []
    order: list[int] = []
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
                "visited": sorted(emitted),
                "frontier": sorted(ready),
                "active_node": active_node,
                "active_edge": active_edge,
                "distances": [int(value) for value in indegree],
            }
        )

    add_step(
        "start",
        "Compute every indegree; vertices with indegree 0 enter the min-heap frontier: "
        + (", ".join(str(v) for v in sorted(ready)) if ready else "(none)")
        + ".",
        active_node=None,
        active_edge=None,
        variables={
            "n": n,
            "m": len(edges),
            "indegrees": list(indegree),
        },
    )

    while ready:
        u = heapq.heappop(ready)
        emitted.append(u)
        order.append(u)
        add_step(
            "pop",
            f"Pop smallest ready vertex {u}; append it to the topological order. "
            f"Ready frontier is now "
            + (", ".join(str(v) for v in sorted(ready)) if ready else "empty")
            + ".",
            active_node=u,
            active_edge=None,
            variables={
                "node": u,
                "order_so_far": list(order),
                "ready": sorted(ready),
            },
        )
        for v in adj[u]:
            old = indegree[v]
            indegree[v] -= 1
            promoted = indegree[v] == 0
            if promoted:
                heapq.heappush(ready, v)
            e_idx = edge_index[(u, v)]
            tail = (
                f"indegree of {v} reaches 0, so push {v} into the ready frontier."
                if promoted
                else f"{v} still waits for {indegree[v]} incoming edge(s)."
            )
            add_step(
                "edge",
                f"Relax edge {u}->{v}: indegree drops from {old} to {indegree[v]}; "
                + tail,
                active_node=u,
                active_edge=e_idx,
                variables={
                    "from": u,
                    "to": v,
                    "old_indegree": old,
                    "new_indegree": indegree[v],
                    "promoted": promoted,
                    "ready": sorted(ready),
                },
            )

    assert order == [0, 1, 2, 3, 4, 5, 6]
    add_step(
        "done",
        "All vertices were emitted, so the graph is acyclic; topological order is "
        + " ".join(str(v) for v in order)
        + ".",
        active_node=None,
        active_edge=None,
        variables={"order": list(order), "indegrees": list(indegree)},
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
