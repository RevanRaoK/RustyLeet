#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for top-k-patterns."""

import json
import sys
from pathlib import Path
from typing import Any

STREAM = [7, 2, 9, 4, 1, 11, 5]
K = 3

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 40, "c": 57, "py": 20, "java": 47},
    "push": {"cpp": 45, "c": 63, "py": 28, "java": 58},
    "skip": {"cpp": 56, "c": 76, "py": 37, "java": 71},
    "sift": {"cpp": 9, "c": 7, "py": 4, "java": 10},
    "done": {"cpp": 61, "c": 82, "py": 40, "java": 77},
}


def emit_trace() -> dict[str, Any]:
    heap: list[int] = []
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: int | None,
        compare: list[int],
        variables: dict[str, Any],
    ) -> None:
        nodes: list[dict[str, Any]] = []
        for i, value in enumerate(heap):
            children: list[int] = []
            edge_labels: list[str] = []
            if 2 * i + 1 < len(heap):
                children.append(2 * i + 1)
                edge_labels.append("L")
            if 2 * i + 2 < len(heap):
                children.append(2 * i + 2)
                edge_labels.append("R")
            nodes.append(
                {
                    "id": f"h{i}",
                    "label": str(value),
                    "parent": (i - 1) // 2 if i > 0 else None,
                    "children": children,
                    "edge_labels": edge_labels,
                    "value": value,
                }
            )
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": nodes,
                "root": 0 if heap else None,
                "active": active,
                "highlighted": [],
                "compare": list(compare),
            }
        )

    def swap(a: int, b: int) -> None:
        heap[a], heap[b] = heap[b], heap[a]

    add_step(
        "start",
        f"Process a stream of values while keeping only the {K} largest in a min-heap.",
        active=None,
        compare=[],
        variables={"k": K, "stream": " ".join(str(v) for v in STREAM)},
    )
    for value in STREAM:
        if len(heap) < K:
            heap.append(value)
            pos = len(heap) - 1
            add_step(
                "push",
                f"Heap has room, so insert {value} and sift it up.",
                active=pos,
                compare=[(pos - 1) // 2, pos] if pos > 0 else [],
                variables={"value": value, "heap_size": len(heap)},
            )
            while pos > 0:
                parent = (pos - 1) // 2
                if heap[parent] <= heap[pos]:
                    break
                child_index = pos
                child_value = heap[child_index]
                parent_value = heap[parent]
                swap(parent, child_index)
                pos = parent
                add_step(
                    "sift",
                    f"Sift-up swaps {child_value} with parent {parent_value} to keep the root minimal.",
                    active=pos,
                    compare=[parent, child_index],
                    variables={
                        "parent": parent,
                        "child": child_index,
                        "swapped_child": child_value,
                        "swapped_parent": parent_value,
                    },
                )
        elif value <= heap[0]:
            add_step(
                "skip",
                f"{value} is not larger than the current threshold {heap[0]}, so discard it.",
                active=0,
                compare=[0],
                variables={"value": value, "threshold": heap[0]},
            )
        else:
            old_root = heap[0]
            heap[0] = value
            add_step(
                "push",
                f"{value} beats the smallest kept value {old_root}; replace the root and sift down.",
                active=0,
                compare=[0] + [c for c in (1, 2) if c < len(heap)],
                variables={"value": value, "evicted": old_root},
            )
            i = 0
            while True:
                smallest = i
                left = 2 * i + 1
                right = 2 * i + 2
                if left < len(heap) and heap[left] < heap[smallest]:
                    smallest = left
                if right < len(heap) and heap[right] < heap[smallest]:
                    smallest = right
                if smallest == i:
                    break
                add_step(
                    "sift",
                    f"Swap {heap[i]} with smaller child {heap[smallest]}.",
                    active=i,
                    compare=[i, smallest],
                    variables={"index": i, "child": smallest},
                )
                swap(i, smallest)
                i = smallest
    result = sorted(heap, reverse=True)
    add_step(
        "done",
        "Sort the three survivors in descending order to report the top k values.",
        active=0 if heap else None,
        compare=list(range(len(heap))),
        variables={"result": " ".join(str(v) for v in result)},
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
