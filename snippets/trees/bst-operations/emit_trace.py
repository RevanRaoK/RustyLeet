#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for bst-operations."""

import json
import sys
from pathlib import Path
from typing import Any

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 141, "c": 180, "py": 97, "java": 163},
    "insert": {"cpp": 31, "c": 53, "py": 18, "java": 43},
    "search": {"cpp": 18, "c": 89, "py": 38, "java": 70},
    "erase": {"cpp": 60, "c": 101, "py": 47, "java": 83},
    "done": {"cpp": 102, "c": 166, "py": 76, "java": 119},
}


def emit_trace() -> dict[str, Any]:
    values: list[int] = []
    left: list[int] = []
    right: list[int] = []
    root = -1
    steps: list[dict[str, Any]] = []

    def add_node(value: int) -> int:
        node = len(values)
        values.append(value)
        left.append(-1)
        right.append(-1)
        return node

    def insert(value: int) -> int:
        nonlocal root
        if root < 0:
            root = add_node(value)
            return root
        cur = root
        while True:
            if value == values[cur]:
                return -1
            if value < values[cur]:
                if left[cur] < 0:
                    left[cur] = add_node(value)
                    return left[cur]
                cur = left[cur]
            else:
                if right[cur] < 0:
                    right[cur] = add_node(value)
                    return right[cur]
                cur = right[cur]

    def find(value: int) -> int:
        cur = root
        while cur >= 0:
            if value == values[cur]:
                return cur
            cur = left[cur] if value < values[cur] else right[cur]
        return -1

    def erase(value: int) -> tuple[int, int]:
        nonlocal root
        parent = -1
        cur = root
        while cur >= 0 and values[cur] != value:
            parent = cur
            cur = left[cur] if value < values[cur] else right[cur]
        if cur < 0:
            return -1, -1
        target = cur
        if left[cur] >= 0 and right[cur] >= 0:
            succ_parent = cur
            succ = right[cur]
            while left[succ] >= 0:
                succ_parent = succ
                succ = left[succ]
            values[cur] = values[succ]
            replacement = right[succ]
            if succ_parent == cur:
                right[succ_parent] = replacement
            else:
                left[succ_parent] = replacement
            return target, succ
        child = left[cur] if left[cur] >= 0 else right[cur]
        if parent < 0:
            root = child
        elif left[parent] == cur:
            left[parent] = child
        else:
            right[parent] = child
        return target, -1

    def snapshot(
        active_pool: int | None,
        compare_pool: list[int],
    ) -> tuple[list[dict[str, Any]], int | None, int | None, list[int]]:
        order: list[int] = []
        if root >= 0:
            queue = [root]
            head = 0
            while head < len(queue):
                cur = queue[head]
                head += 1
                order.append(cur)
                if left[cur] >= 0:
                    queue.append(left[cur])
                if right[cur] >= 0:
                    queue.append(right[cur])
        index_of = {pool_id: i for i, pool_id in enumerate(order)}
        nodes: list[dict[str, Any]] = []
        for pool_id in order:
            children: list[int] = []
            edge_labels: list[str] = []
            if left[pool_id] >= 0:
                children.append(index_of[left[pool_id]])
                edge_labels.append("L")
            if right[pool_id] >= 0:
                children.append(index_of[right[pool_id]])
                edge_labels.append("R")
            parent_index = None
            parent_pool = -1
            for pid in order:
                if left[pid] == pool_id or right[pid] == pool_id:
                    parent_pool = pid
                    break
            if parent_pool >= 0:
                parent_index = index_of[parent_pool]
            nodes.append(
                {
                    "id": f"b{pool_id}",
                    "label": str(values[pool_id]),
                    "parent": parent_index,
                    "children": children,
                    "edge_labels": edge_labels,
                    "value": values[pool_id],
                }
            )
        root_index = index_of.get(root, None)
        active = index_of.get(active_pool) if active_pool is not None else None
        compare = [index_of[p] for p in compare_pool if p in index_of]
        return nodes, root_index, active, compare

    def add_step(
        op: str,
        narration: str,
        *,
        active_pool: int | None = None,
        compare_pool: list[int] | None = None,
        variables: dict[str, Any],
    ) -> None:
        nodes, root_index, active, compare = snapshot(
            active_pool, compare_pool or []
        )
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": nodes,
                "root": root_index,
                "active": active,
                "highlighted": [],
                "compare": compare,
            }
        )

    add_step(
        "start",
        "Start with an empty binary search tree. Equal keys will be ignored.",
        variables={"size": 0},
    )

    def do_insert(value: int) -> int:
        parent = find(value)
        node = -1
        if parent < 0:
            # Find the parent before insertion for comparison highlighting.
            cur = root
            while cur >= 0:
                parent = cur
                cur = left[cur] if value < values[cur] else right[cur]
        node = insert(value)
        if node < 0:
            existing = find(value)
            add_step(
                "insert",
                f"Key {value} already exists; the duplicate policy leaves the tree unchanged.",
                active_pool=existing,
                compare_pool=[existing],
                variables={"value": value, "inserted": False},
            )
        else:
            if parent >= 0:
                add_step(
                    "insert",
                    f"Insert {value} as a child of {values[parent]}, keeping the BST order.",
                    active_pool=node,
                    compare_pool=[parent, node],
                    variables={"value": value, "inserted": True},
                )
            else:
                add_step(
                    "insert",
                    f"Insert {value} as the root of the empty tree.",
                    active_pool=node,
                    compare_pool=[node],
                    variables={"value": value, "inserted": True},
                )
        return node

    for value in [50, 30, 70, 20, 40, 60]:
        do_insert(value)

    def do_search(value: int) -> None:
        node = find(value)
        if node >= 0:
            add_step(
                "search",
                f"Follow the comparisons to locate {value}.",
                active_pool=node,
                compare_pool=[root, node],
                variables={"value": value, "found": True},
            )
        else:
            add_step(
                "search",
                f"Walk to a missing child; {value} is not in the tree.",
                active_pool=root,
                compare_pool=[root],
                variables={"value": value, "found": False},
            )

    do_search(40)
    do_search(45)
    do_insert(30)
    target, successor = erase(30)
    if successor >= 0:
        add_step(
            "erase",
            f"Delete 30: it has two children, so its in-order successor 40 replaces it.",
            active_pool=target,
            compare_pool=[target],
            variables={"deleted": 30, "successor": 40},
        )
    else:
        add_step(
            "erase",
            "Delete 30 and attach its single child to the parent link.",
            active_pool=target,
            compare_pool=[target],
            variables={"deleted": 30},
        )
    add_step(
        "done",
        "In-order printing now follows the sorted key order.",
        active_pool=target,
        compare_pool=[target],
        variables={"inorder": "20 40 50 60 70"},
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
