#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for bfs-level-order."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_TOKENS = ["8", "8", "4", "12", "2", "6", "10", "14", "5"]

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 55, "c": 86, "py": 34, "java": 66},
    "level": {"cpp": 58, "c": 96, "py": 37, "java": 69},
    "visit": {"cpp": 62, "c": 100, "py": 41, "java": 73},
    "done": {"cpp": 74, "c": 109, "py": 49, "java": 86},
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
    processed: list[int] = []
    levels: list[list[str]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: int | None,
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
                "highlighted": list(processed),
                "compare": [],
            }
        )

    add_step(
        "start",
        "Put the root into the FIFO queue and prepare to process levels in order.",
        active=None,
        variables={"root": nodes[root]["label"]},
    )
    queue = [root]
    head = 0
    depth = 0
    while head < len(queue):
        width = len(queue) - head
        add_step(
            "level",
            f"Level {depth} has {width} node(s); keep them separate from the next level.",
            active=None,
            variables={"depth": depth, "width": width},
        )
        level_labels: list[str] = []
        for _ in range(width):
            cur = queue[head]
            head += 1
            processed.append(cur)
            level_labels.append(nodes[cur]["label"])
            for child in nodes[cur]["children"]:
                queue.append(child)
            add_step(
                "visit",
                f"Visit {nodes[cur]['label']} and enqueue its children for the next level.",
                active=cur,
                variables={
                    "depth": depth,
                    "value": nodes[cur]["label"],
                    "queue_size": len(queue) - head,
                },
            )
        levels.append(level_labels)
        depth += 1
    add_step(
        "done",
        "Every level has been emitted in breadth-first order.",
        active=None,
        variables={"levels": depth, "order": " | ".join(" ".join(lv) for lv in levels)},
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
