#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for heap-basics."""

import json
import sys
from pathlib import Path
from typing import Any

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 80, "c": 110, "py": 45, "java": 90},
    "push": {"cpp": 10, "c": 41, "py": 8, "java": 21},
    "pop": {"cpp": 23, "c": 59, "py": 18, "java": 37},
    "done": {"cpp": 80, "c": 120, "py": 48, "java": 95},
}


def emit_trace() -> dict[str, Any]:
    data: list[int] = []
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
        for i, value in enumerate(data):
            children: list[int] = []
            edge_labels: list[str] = []
            if 2 * i + 1 < len(data):
                children.append(2 * i + 1)
                edge_labels.append("L")
            if 2 * i + 2 < len(data):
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
                "root": 0 if data else None,
                "active": active,
                "highlighted": [],
                "compare": list(compare),
            }
        )

    def swap(a: int, b: int) -> None:
        data[a], data[b] = data[b], data[a]

    def push(value: int) -> None:
        data.append(value)
        i = len(data) - 1
        add_step(
            "push",
            f"Append {value} at index {i} of the complete tree shape.",
            active=i,
            compare=[(i - 1) // 2, i] if i > 0 else [i],
            variables={"value": value, "index": i},
        )
        while i > 0:
            parent = (i - 1) // 2
            if data[parent] <= data[i]:
                break
            add_step(
                "push",
                f"Child {data[i]} is smaller than parent {data[parent]}; swap them to restore the min-heap.",
                active=parent,
                compare=[parent, i],
                variables={"parent": parent, "child": i},
            )
            swap(parent, i)
            i = parent
            add_step(
                "push",
                f"After the swap, {data[i]} sits at index {i} and may still need to rise.",
                active=i,
                compare=[(i - 1) // 2, i] if i > 0 else [i],
                variables={"value": data[i], "index": i},
            )

    def pop() -> None:
        if not data:
            add_step(
                "pop",
                "The heap is empty, so there is no minimum to remove.",
                active=None,
                compare=[],
                variables={"empty": True},
            )
            return
        top = data[0]
        last = data.pop()
        if data:
            data[0] = last
            add_step(
                "pop",
                f"Remove minimum {top}; move last value {last} to the root, then sift down.",
                active=0,
                compare=[0] + [c for c in (1, 2) if c < len(data)],
                variables={"popped": top, "root": last},
            )
            i = 0
            while True:
                smallest = i
                left = 2 * i + 1
                right = 2 * i + 2
                if left < len(data) and data[left] < data[smallest]:
                    smallest = left
                if right < len(data) and data[right] < data[smallest]:
                    smallest = right
                if smallest == i:
                    break
                add_step(
                    "pop",
                    f"Swap {data[i]} with smaller child {data[smallest]} at index {smallest}.",
                    active=i,
                    compare=[i, smallest],
                    variables={"index": i, "child": smallest},
                )
                swap(i, smallest)
                i = smallest
                add_step(
                    "pop",
                    f"Continue sifting down from index {i}.",
                    active=i,
                    compare=[i] + [c for c in (2 * i + 1, 2 * i + 2) if c < len(data)],
                    variables={"index": i},
                )
        else:
            add_step(
                "pop",
                f"Remove minimum {top}; the heap becomes empty.",
                active=None,
                compare=[],
                variables={"popped": top},
            )

    add_step(
        "start",
        "A binary min-heap stores its complete tree in array order; the smallest key is at index 0.",
        active=None,
        compare=[],
        variables={"size": 0},
    )
    push(5)
    push(3)
    push(8)
    push(1)
    push(9)
    push(2)
    pop()
    add_step(
        "done",
        "Every parent is no larger than its children; the array still satisfies the heap property.",
        active=0 if data else None,
        compare=[0] if data else [],
        variables={"size": len(data), "array": " ".join(str(v) for v in data)},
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
