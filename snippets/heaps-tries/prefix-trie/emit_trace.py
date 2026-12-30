#!/usr/bin/env python3
"""Deterministically emit the TreeHeapTrie trace for prefix-trie."""

import json
import sys
from pathlib import Path
from typing import Any

OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 75, "c": 110, "py": 49, "java": 91},
    "insert": {"cpp": 24, "c": 51, "py": 17, "java": 43},
    "query": {"cpp": 47, "c": 87, "py": 34, "java": 64},
    "count": {"cpp": 60, "c": 99, "py": 44, "java": 77},
    "done": {"cpp": 60, "c": 99, "py": 44, "java": 77},
}


def emit_trace() -> dict[str, Any]:
    labels = ["root"]
    children: list[list[tuple[str, int]]] = [[]]
    terminal = [False]
    subtree = [0]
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
        for i, label in enumerate(labels):
            child_ids = [cid for _, cid in children[i]]
            edge_labels = [ch for ch, _ in children[i]]
            parent = None
            for pid, plist in enumerate(children):
                for _, cid in plist:
                    if cid == i:
                        parent = pid
                        break
                if parent is not None:
                    break
            nodes.append(
                {
                    "id": f"t{i}",
                    "label": label,
                    "parent": parent,
                    "children": child_ids,
                    "edge_labels": edge_labels,
                    "value": subtree[i],
                }
            )
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": nodes,
                "root": 0,
                "active": active,
                "highlighted": list(highlighted),
                "compare": list(compare),
            }
        )

    def new_node(ch: str) -> int:
        node = len(labels)
        labels.append(ch)
        children.append([])
        terminal.append(False)
        subtree.append(0)
        return node

    def insert(word: str) -> None:
        path = [0]
        cur = 0
        for ch in word:
            nxt = -1
            for edge, cid in children[cur]:
                if edge == ch:
                    nxt = cid
                    break
            if nxt < 0:
                nxt = new_node(ch)
                children[cur].append((ch, nxt))
                add_step(
                    "insert",
                    f"Create node '{ch}' under '{labels[cur]}' while inserting '{word}'.",
                    active=nxt,
                    compare=[cur, nxt],
                    highlighted=path + [nxt],
                    variables={"word": word, "char": ch, "created": True},
                )
            else:
                add_step(
                    "insert",
                    f"Follow existing edge '{ch}' while inserting '{word}'.",
                    active=nxt,
                    compare=[cur, nxt],
                    highlighted=path + [nxt],
                    variables={"word": word, "char": ch, "created": False},
                )
            cur = nxt
            path.append(cur)
        terminal[cur] = True
        for node in path:
            subtree[node] += 1
        add_step(
            "insert",
            f"Mark the end of '{word}' as a terminal and increment prefix counts along the path.",
            active=cur,
            compare=[cur],
            highlighted=path,
            variables={"word": word, "terminal": True},
        )

    def query_prefix(prefix: str) -> int:
        cur = 0
        path = [0]
        for ch in prefix:
            nxt = -1
            for edge, cid in children[cur]:
                if edge == ch:
                    nxt = cid
                    break
            if nxt < 0:
                add_step(
                    "count",
                    f"Prefix '{prefix}' cannot be followed after '{labels[cur]}'; count is 0.",
                    active=cur,
                    compare=[cur],
                    highlighted=path,
                    variables={"prefix": prefix, "count": 0},
                )
                return 0
            cur = nxt
            path.append(cur)
            add_step(
                "query",
                f"Follow edge '{ch}' for prefix '{prefix}'.",
                active=cur,
                compare=[cur],
                highlighted=path,
                variables={"prefix": prefix},
            )
        add_step(
            "count",
            f"Prefix '{prefix}' ends at '{labels[cur]}'; all {subtree[cur]} words below share it.",
            active=cur,
            compare=[cur],
            highlighted=path,
            variables={"prefix": prefix, "count": subtree[cur]},
        )
        return subtree[cur]

    add_step(
        "start",
        "Start with an empty trie holding only a root node.",
        active=0,
        compare=[0],
        highlighted=[0],
        variables={"nodes": 1},
    )
    insert("cat")
    insert("car")
    insert("dog")
    count = query_prefix("ca")
    add_step(
        "done",
        f"Prefix 'ca' matches {count} words: cat and car. 'dog' shares no edge with it.",
        active=None,
        compare=[],
        highlighted=[0],
        variables={"prefix": "ca", "count": count},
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
