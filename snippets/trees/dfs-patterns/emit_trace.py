#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for dfs-patterns."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_TOKENS = ["7", "5", "3", "8", "1", "4", "null", "9"]

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 81, "c": 107, "py": 60, "java": 90},
    "enter": {"cpp": 62, "c": 71, "py": 15, "java": 32},
    "return": {"cpp": 71, "c": 84, "py": 26, "java": 44},
    "done": {"cpp": 83, "c": 110, "py": 63, "java": 93},
}


def build_tree() -> tuple[list[dict[str, Any]], int]:
    slots = int(INPUT_TOKENS[0])
    nodes: list[dict[str, Any]] = []
    slot_of = [-1] * slots
    root = -1
    for i in range(slots):
        token = INPUT_TOKENS[1 + i]
        if token == "null":
            continue
        if i > 0 and slot_of[(i - 1) // 2] == -1:
            continue
        node = len(nodes)
        nodes.append(
            {
                "id": f"n{i}",
                "label": token,
                "parent": None,
                "children": [],
                "edge_labels": [],
                "value": int(token),
            }
        )
        slot_of[i] = node
        if i == 0:
            root = node
        else:
            parent = slot_of[(i - 1) // 2]
            nodes[node]["parent"] = parent
            nodes[parent]["children"].append(node)
            nodes[parent]["edge_labels"].append("L" if i % 2 == 1 else "R")
    return nodes, root


def emit_trace() -> dict[str, Any]:
    nodes, root = build_tree()
    steps: list[dict[str, Any]] = []
    finished: list[int] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: int | None,
        highlighted: list[int],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": json.loads(json.dumps(nodes)),
                "root": root if root >= 0 else None,
                "active": active,
                "highlighted": list(highlighted),
                "compare": [],
            }
        )

    def dfs(node: int, depth: int) -> tuple[int, int, int]:
        add_step(
            "enter",
            f"Descend into {nodes[node]['label']} carrying depth={depth} down.",
            active=node,
            highlighted=finished,
            variables={"node": nodes[node]["label"], "depth": depth},
        )
        arms: list[int] = []
        total = nodes[node]["value"]
        count = 1
        diameter = 0
        for child in nodes[node]["children"]:
            c_depth, c_sum, c_diam, c_count = dfs(child, depth + 1)
            arms.append(c_depth + 1)
            total += c_sum
            count += c_count
            diameter = max(diameter, c_diam)
        while len(arms) < 2:
            arms.append(0)
        height = max(arms)
        diameter = max(diameter, arms[0] + arms[1])
        finished.append(node)
        add_step(
            "return",
            f"Return from {nodes[node]['label']}: height={height}, sum={total}, diameter={diameter}.",
            active=node,
            highlighted=finished,
            variables={
                "node": nodes[node]["label"],
                "height": height,
                "sum": total,
                "count": count,
                "diameter": diameter,
            },
        )
        return height, total, diameter, count

    add_step(
        "start",
        "Start a postorder DFS that passes depth down and returns aggregates up.",
        active=None,
        highlighted=[],
        variables={"nodes": len(nodes)},
    )
    height, total, diameter, count = dfs(root, 0)
    add_step(
        "done",
        "The root's returned aggregate describes the whole tree.",
        active=None,
        highlighted=finished,
        variables={
            "max_depth": height + 1,
            "nodes": count,
            "sum": total,
            "diameter": diameter,
        },
    )
    return {"kind": "tree_heap_trie", "steps": steps}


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
        print(f"emit_trace: mismatch in {path}", file=sys.stderr)
        return 1
    print(
        "Usage: emit_trace.py [--check <trace.json> | --write <trace.json>]",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
