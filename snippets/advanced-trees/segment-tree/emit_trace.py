#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for segment-tree."""

import json
import sys
from pathlib import Path
from typing import Any

VALUES = [5, 2, 8, 1, 9, 3]

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 124, "c": 104, "py": 84, "java": 109},
    "build": {"cpp": 46, "c": 14, "py": 12, "java": 22},
    "update": {"cpp": 67, "c": 29, "py": 31, "java": 39},
    "query_sum": {"cpp": 82, "c": 47, "py": 48, "java": 54},
    "query_min": {"cpp": 97, "c": 62, "py": 64, "java": 69},
    "done": {"cpp": 97, "c": 62, "py": 64, "java": 69},
}


def emit_trace() -> dict[str, Any]:
    n = len(VALUES)
    pool: list[dict[str, Any]] = []
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: int | None,
        compare: list[int],
        highlighted: list[int],
        variables: dict[str, Any],
    ) -> None:
        nodes: list[dict[str, Any]] = []
        for i, node in enumerate(pool):
            children: list[int] = []
            edge_labels: list[str] = []
            if node["left"] is not None:
                children.append(node["left"])
                edge_labels.append("L")
            if node["right"] is not None:
                children.append(node["right"])
                edge_labels.append("R")
            parent = None
            for pid, pnode in enumerate(pool):
                if pnode["left"] == i or pnode["right"] == i:
                    parent = pid
                    break
            nodes.append(
                {
                    "id": f"s{i}",
                    "label": f"[{node['l']},{node['r']}]",
                    "parent": parent,
                    "children": children,
                    "edge_labels": edge_labels,
                    "value": node["sum"],
                }
            )
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": nodes,
                "root": 0 if pool else None,
                "active": active,
                "highlighted": list(highlighted),
                "compare": list(compare),
            }
        )

    def build(l: int, r: int) -> int:
        node_id = len(pool)
        pool.append({"l": l, "r": r, "sum": 0, "min": 0, "left": None, "right": None})
        if l == r:
            pool[node_id]["sum"] = VALUES[l]
            pool[node_id]["min"] = VALUES[l]
            add_step(
                "build",
                f"Leaf [{l},{l}] stores value {VALUES[l]}.",
                active=node_id,
                compare=[node_id],
                highlighted=[node_id],
                variables={"interval": f"[{l},{l}]", "sum": VALUES[l], "min": VALUES[l]},
            )
            return node_id
        mid = l + (r - l) // 2
        left_id = build(l, mid)
        right_id = build(mid + 1, r)
        pool[node_id]["left"] = left_id
        pool[node_id]["right"] = right_id
        pool[node_id]["sum"] = pool[left_id]["sum"] + pool[right_id]["sum"]
        pool[node_id]["min"] = min(pool[left_id]["min"], pool[right_id]["min"])
        add_step(
            "build",
            f"Internal node [{l},{r}] combines children: sum={pool[node_id]['sum']}, min={pool[node_id]['min']}.",
            active=node_id,
            compare=[left_id, right_id],
            highlighted=[left_id, right_id],
            variables={
                "interval": f"[{l},{r}]",
                "sum": pool[node_id]["sum"],
                "min": pool[node_id]["min"],
            },
        )
        return node_id

    def query(node_id: int, ql: int, qr: int, want_min: bool, covered: list[int]) -> int:
        node = pool[node_id]
        if ql <= node["l"] and node["r"] <= qr:
            covered.append(node_id)
            value = node["min"] if want_min else node["sum"]
            add_step(
                "query_min" if want_min else "query_sum",
                f"Interval [{node['l']},{node['r']}] is fully inside [{ql},{qr}]; use its stored {'min' if want_min else 'sum'} {value}.",
                active=node_id,
                compare=[node_id],
                highlighted=covered,
                variables={
                    "query": f"[{ql},{qr}]",
                    "covered": len(covered),
                    "value": value,
                },
            )
            return value
        mid = node["l"] + (node["r"] - node["l"]) // 2
        result = None
        if ql <= mid:
            result = query(node["left"], ql, qr, want_min, covered)
        if qr > mid:
            other = query(node["right"], ql, qr, want_min, covered)
            result = other if result is None else (min(result, other) if want_min else result + other)
        assert result is not None
        return result

    def update(node_id: int, index: int, value: int) -> None:
        node = pool[node_id]
        if node["l"] == node["r"]:
            node["sum"] = value
            node["min"] = value
            add_step(
                "update",
                f"Set leaf [{index},{index}] to {value}.",
                active=node_id,
                compare=[node_id],
                highlighted=[node_id],
                variables={"index": index, "value": value},
            )
            return
        mid = node["l"] + (node["r"] - node["l"]) // 2
        if index <= mid:
            update(node["left"], index, value)
        else:
            update(node["right"], index, value)
        left_node = pool[node["left"]]
        right_node = pool[node["right"]]
        node["sum"] = left_node["sum"] + right_node["sum"]
        node["min"] = min(left_node["min"], right_node["min"])
        add_step(
            "update",
            f"Recompute [{node['l']},{node['r']}] after the leaf change: sum={node['sum']}, min={node['min']}.",
            active=node_id,
            compare=[node["left"], node["right"]],
            highlighted=[node["left"], node["right"]],
            variables={
                "interval": f"[{node['l']},{node['r']}]",
                "sum": node["sum"],
                "min": node["min"],
            },
        )

    add_step(
        "start",
        "Build a segment tree where every node stores the sum and minimum of its interval.",
        active=None,
        compare=[],
        highlighted=[],
        variables={"n": n, "array": " ".join(str(v) for v in VALUES)},
    )
    root = build(0, n - 1)
    sum_value = query(root, 1, 4, False, [])
    min_value = query(root, 0, 3, True, [])
    update(root, 2, 0)
    add_step(
        "done",
        f"Range sum [1,4]={sum_value}, range min [0,3]={min_value}, and the update at index 2 has been propagated to the root.",
        active=root,
        compare=[root],
        highlighted=[root],
        variables={"sum_1_4": sum_value, "min_0_3": min_value, "new_sum": pool[root]["sum"]},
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
