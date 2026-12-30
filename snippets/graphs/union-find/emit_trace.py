#!/usr/bin/env python3
"""Deterministically emit the Graph trace for the union-find chapter."""

import json
import math
import sys
from pathlib import Path
from typing import Any

INPUT_NODES = 6
INPUT_EDGES = [(0, 1), (2, 3), (1, 3), (4, 5), (3, 4)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 56, "c": 37, "py": 36, "java": 52},
    "find": {"cpp": 17, "c": 8, "py": 11, "java": 12},
    "union": {"cpp": 37, "c": 31, "py": 25, "java": 35},
    "compress": {"cpp": 70, "c": 72, "py": 45, "java": 72},
    "done": {"cpp": 67, "c": 69, "py": 46, "java": 69},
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
    parent = list(range(n))
    size = [1] * n
    components = n
    steps: list[dict[str, Any]] = []

    def find(x: int) -> int:
        root = x
        while parent[root] != root:
            root = parent[root]
        while parent[x] != x:
            nxt = parent[x]
            parent[x] = root
            x = nxt
        return root

    def add_step(
        op: str,
        narration: str,
        *,
        active_node: int | None,
        active_edge: int | None,
        variables: dict[str, Any],
    ) -> None:
        roots = sorted(i for i in range(n) if parent[i] == i)
        non_roots = sorted(i for i in range(n) if parent[i] != i)
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": [dict(node) for node in nodes],
                "edges": [dict(edge) for edge in edges],
                "visited": non_roots,
                "frontier": roots,
                "active_node": active_node,
                "active_edge": active_edge,
                "distances": [int(value) for value in parent],
            }
        )

    add_step(
        "start",
        f"Initialize {n} singleton sets: parent[i] = i, size[i] = 1, "
        f"{components} components.",
        active_node=None,
        active_edge=None,
        variables={"n": n, "m": len(edges), "components": components},
    )

    for e, (u, v) in enumerate(INPUT_EDGES):
        ru = find(u)
        rv = find(v)
        add_step(
            "find",
            f"Edge {u}-{v}: find({u}) returns root {ru} and find({v}) returns root {rv}.",
            active_node=ru,
            active_edge=e,
            variables={
                "edge": e,
                "u": u,
                "v": v,
                "root_u": ru,
                "root_v": rv,
            },
        )
        if ru == rv:
            add_step(
                "union",
                f"Roots {ru} and {rv} already match; edge {u}-{v} is redundant, "
                f"so no union happens.",
                active_node=ru,
                active_edge=e,
                variables={
                    "edge": e,
                    "action": "redundant",
                    "root": ru,
                    "components": components,
                },
            )
        else:
            if size[ru] < size[rv] or (size[ru] == size[rv] and ru > rv):
                ru, rv = rv, ru
            parent[rv] = ru
            size[ru] += size[rv]
            components -= 1
            add_step(
                "union",
                f"Attach root {rv} under root {ru} by size; the merged set has size "
                f"{size[ru]} and {components} component(s) remain.",
                active_node=ru,
                active_edge=e,
                variables={
                    "edge": e,
                    "action": "attach",
                    "attached": rv,
                    "parent_root": ru,
                    "new_size": size[ru],
                    "components": components,
                },
            )

    for i in range(n):
        root = find(i)
        add_step(
            "compress",
            f"find({i}) returns root {root}; every vertex on its path points "
            f"directly to {root}.",
            active_node=i,
            active_edge=None,
            variables={"vertex": i, "root": root, "parent_of_vertex": parent[i]},
        )

    roots = [parent[i] for i in range(n)]
    assert components == 1
    assert roots == [0, 0, 0, 0, 0, 0]
    add_step(
        "done",
        f"All edges processed: {components} component remains and every vertex "
        f"points directly at its root {roots[0]}.",
        active_node=None,
        active_edge=None,
        variables={"components": components, "roots": roots},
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
