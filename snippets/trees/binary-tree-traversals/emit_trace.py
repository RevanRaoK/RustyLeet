#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for binary-tree-traversals."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_TOKENS = ["7", "4", "2", "6", "1", "3", "null", "7"]

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 100, "c": 133, "py": 62, "java": 104},
    "enter": {"cpp": 57, "c": 64, "py": 7, "java": 28},
    "exit": {"cpp": 59, "c": 66, "py": 9, "java": 30},
    "done": {"cpp": 120, "c": 166, "py": 81, "java": 122},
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
    visited: list[int] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: int | None,
        highlighted: list[int],
        compare: list[int],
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
                "compare": list(compare),
            }
        )

    def preorder(node: int) -> None:
        visited.append(node)
        add_step(
            "enter",
            f"Preorder visits {nodes[node]['label']} before descending into its children.",
            active=node,
            highlighted=visited,
            compare=[],
            variables={"node": nodes[node]["label"], "visited": len(visited)},
        )
        for child in list(nodes[node]["children"]):
            preorder(child)
        add_step(
            "exit",
            f"Finished both subtrees of {nodes[node]['label']}; return to the caller.",
            active=node,
            highlighted=visited,
            compare=[],
            variables={"node": nodes[node]["label"], "visited": len(visited)},
        )

    add_step(
        "start",
        "Start preorder traversal from the root of the example tree.",
        active=None,
        highlighted=[],
        compare=[],
        variables={"nodes": len(nodes)},
    )
    preorder(root)
    order = [nodes[i]["label"] for i in visited]
    add_step(
        "done",
        "Preorder is complete: root, left subtree, then right subtree.",
        active=None,
        highlighted=visited,
        compare=[],
        variables={"preorder": " ".join(order)},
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
