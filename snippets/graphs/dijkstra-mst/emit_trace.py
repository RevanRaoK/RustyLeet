#!/usr/bin/env python3
"""Deterministically emit the Graph trace for the dijkstra-mst chapter."""

import heapq
import json
import math
import sys
from pathlib import Path
from typing import Any

INPUT_NODES = 5
INPUT_EDGES = [
    (0, 1, 4),
    (0, 2, 1),
    (2, 1, 2),
    (1, 3, 5),
    (2, 3, 8),
    (3, 4, 3),
]
SOURCE = 0

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 86, "c": 276, "py": 54, "java": 93},
    "stale": {"cpp": 93, "c": 283, "py": 58, "java": 103},
    "settle": {"cpp": 96, "c": 281, "py": 60, "java": 106},
    "edge": {"cpp": 100, "c": 290, "py": 62, "java": 109},
    "done": {"cpp": 135, "c": 342, "py": 77, "java": 155},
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
        {
            "from": u,
            "to": v,
            "weight": w,
            "directed": False,
            "label": None,
        }
        for u, v, w in INPUT_EDGES
    ]
    nodes = make_nodes(n)
    adj: list[list[tuple[int, int, int]]] = [[] for _ in range(n)]
    for idx, (u, v, w) in enumerate(INPUT_EDGES):
        adj[u].append((v, w, idx))
        adj[v].append((u, w, idx))
    for row in adj:
        row.sort()

    dist: list[int | None] = [None] * n
    settled: set[int] = set()
    dist[SOURCE] = 0
    heap: list[tuple[int, int]] = [(0, SOURCE)]
    steps: list[dict[str, Any]] = []
    stale_pops = 0

    def frontier() -> list[int]:
        return sorted(
            i for i in range(n) if dist[i] is not None and i not in settled
        )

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
                "visited": sorted(settled),
                "frontier": frontier(),
                "active_node": active_node,
                "active_edge": active_edge,
                "distances": [
                    None if value is None else int(value) for value in dist
                ],
            }
        )

    add_step(
        "start",
        f"Start Dijkstra from source {SOURCE}: set distance 0 and push (0, {SOURCE}) "
        f"into the min-heap.",
        active_node=SOURCE,
        active_edge=None,
        variables={"source": SOURCE, "n": n, "m": len(edges)},
    )

    while heap:
        d, u = heapq.heappop(heap)
        if u in settled or d != dist[u]:
            stale_pops += 1
            add_step(
                "stale",
                f"Pop ({d}, {u}) from the heap, but dist[{u}] is {dist[u]}; "
                f"discard this stale entry.",
                active_node=u,
                active_edge=None,
                variables={
                    "node": u,
                    "popped_distance": d,
                    "current_distance": dist[u],
                    "stale": True,
                },
            )
            continue
        settled.add(u)
        add_step(
            "settle",
            f"Extract vertex {u} with final shortest distance {d}; mark it visited "
            f"and scan its outgoing edges.",
            active_node=u,
            active_edge=None,
            variables={
                "node": u,
                "distance": d,
                "visited_count": len(settled),
            },
        )
        for v, w, edge_idx in adj[u]:
            old = dist[v]
            candidate = d + w
            improved = v not in settled and (old is None or candidate < old)
            if improved:
                dist[v] = candidate
                heapq.heappush(heap, (candidate, v))
                narration = (
                    f"Relax edge {u}-{v} with weight {w}: candidate {candidate} "
                    f"beats {old if old is not None else 'unreached'}, so push "
                    f"({candidate}, {v})."
                )
            else:
                narration = (
                    f"Scan edge {u}-{v} with weight {w}: candidate {candidate} "
                    f"does not beat current distance {old}; keep {old}."
                )
            add_step(
                "edge",
                narration,
                active_node=u,
                active_edge=edge_idx,
                variables={
                    "from": u,
                    "to": v,
                    "weight": w,
                    "candidate": candidate,
                    "old_distance": old,
                    "new_distance": dist[v],
                    "improved": improved,
                },
            )

    assert sorted(settled) == [0, 1, 2, 3, 4]
    assert dist == [0, 3, 1, 8, 11]
    assert stale_pops == 2
    add_step(
        "done",
        "Dijkstra is complete: distances are "
        + " ".join(str(value) for value in dist)
        + f"; {stale_pops} stale heap entries were discarded along the way.",
        active_node=None,
        active_edge=None,
        variables={
            "distances": list(dist),
            "stale_pops": stale_pops,
            "visited_count": len(settled),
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
