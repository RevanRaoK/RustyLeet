#!/usr/bin/env python3
"""Deterministically emit the LinearNode trace for the singly-list chapter."""

import json
import sys
from pathlib import Path
from typing import Any

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 28, "c": 47, "py": 21, "java": 34},
    "traverse": {"cpp": 90, "c": 119, "py": 75, "java": 96},
    "search_delete": {"cpp": 49, "c": 73, "py": 39, "java": 50},
    "unlink": {"cpp": 57, "c": 81, "py": 46, "java": 58},
    "insert_search": {"cpp": 67, "c": 94, "py": 54, "java": 67},
    "insert_link": {"cpp": 72, "c": 101, "py": 58, "java": 72},
    "done": {"cpp": 96, "c": 125, "py": 77, "java": 100},
}


def emit_trace() -> dict[str, Any]:
    nodes: list[dict[str, Any]] = [
        {"id": "n0", "label": "4", "next": 1},
        {"id": "n1", "label": "7", "next": 2},
        {"id": "n2", "label": "1", "next": 3},
        {"id": "n3", "label": "9", "next": None},
    ]
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: int | None,
        visited: list[int],
        pointers: dict[str, int | None],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "nodes": [dict(node) for node in nodes],
                "active": active,
                "visited": list(visited),
                "pointers": dict(pointers),
            }
        )

    add_step(
        "start",
        "Initial chain: n0(4) -> n1(7) -> n2(1) -> n3(9) -> null.",
        active=0,
        visited=[],
        pointers={"head": 0, "curr": 0},
        variables={"operation": "build", "length": 4},
    )

    for index, visited in ((0, [0]), (1, [0, 1]), (2, [0, 1, 2]), (3, [0, 1, 2, 3])):
        add_step(
            "traverse",
            f"Visit node n{index} with value {nodes[index]['label']} and follow its next link.",
            active=index,
            visited=visited,
            pointers={"head": 0, "curr": index},
            variables={"index": index, "value": int(nodes[index]["label"])},
        )
    add_step(
        "traverse",
        "curr is null; the traversal has reached the end of the chain.",
        active=None,
        visited=[0, 1, 2, 3],
        pointers={"head": 0, "curr": None},
        variables={"index": 4},
    )

    add_step(
        "search_delete",
        "Delete target 7: inspect node n0 with value 4; it does not match.",
        active=0,
        visited=[],
        pointers={"head": 0, "prev": None, "curr": 0},
        variables={"target": 7, "value": 4},
    )
    add_step(
        "search_delete",
        "Inspect node n1 with value 7; it matches the delete target.",
        active=1,
        visited=[0],
        pointers={"head": 0, "prev": 0, "curr": 1},
        variables={"target": 7, "value": 7},
    )
    nodes[0]["next"] = 2
    nodes[1]["next"] = None
    add_step(
        "unlink",
        "Rewire n0.next to n2 and detach n1; the list is now n0(4) -> n2(1) -> n3(9).",
        active=2,
        visited=[],
        pointers={"head": 0, "prev": 0, "curr": 2},
        variables={"removed": 7, "new_next": 1},
    )

    add_step(
        "insert_search",
        "Insert 5 before position 2: index 0 is before the target, so advance prev to n0.",
        active=0,
        visited=[0],
        pointers={"head": 0, "prev": None, "curr": 0},
        variables={"index": 0, "target_pos": 2},
    )
    add_step(
        "insert_search",
        "At index 1, prev is n0(4) and curr is n2(1); index is still below 2, so advance once more.",
        active=2,
        visited=[0, 2],
        pointers={"head": 0, "prev": 0, "curr": 2},
        variables={"index": 1, "target_pos": 2},
    )
    add_step(
        "insert_search",
        "Index 2 equals the target position; INSERT goes before curr, node n3(9).",
        active=3,
        visited=[0, 2],
        pointers={"head": 0, "prev": 2, "curr": 3},
        variables={"index": 2, "target_pos": 2},
    )
    nodes.append({"id": "n4", "label": "5", "next": 3})
    nodes[2]["next"] = 4
    add_step(
        "insert_link",
        "Allocate n4(5), point n4.next to n3, and point n2.next to n4.",
        active=4,
        visited=[],
        pointers={"head": 0, "prev": 2, "new": 4, "curr": 3},
        variables={"value": 5, "pos": 2},
    )

    for visited in ([0], [0, 2], [0, 2, 4], [0, 2, 4, 3]):
        index = visited[-1]
        add_step(
            "traverse",
            f"Final walk visits node n{index} with value {nodes[index]['label']}.",
            active=index,
            visited=visited,
            pointers={"head": 0, "curr": index},
            variables={"value": int(nodes[index]["label"])},
        )
    add_step(
        "done",
        "The linked list now reads 4 1 5 9 from head to null.",
        active=None,
        visited=[0, 2, 4, 3],
        pointers={"head": 0, "curr": None},
        variables={"length": 4, "result": "4 1 5 9"},
    )
    return {"kind": "linear_node", "steps": steps}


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
