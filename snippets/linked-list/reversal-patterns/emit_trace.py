#!/usr/bin/env python3
"""Deterministically emit the LinearNode trace for the reversal-patterns chapter."""

import json
import sys
from pathlib import Path
from typing import Any

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 21, "c": 25, "py": 21, "java": 34},
    "scan_len": {"cpp": 40, "c": 46, "py": 33, "java": 46},
    "group_start": {"cpp": 46, "c": 48, "py": 39, "java": 52},
    "reverse_step": {"cpp": 52, "c": 54, "py": 45, "java": 58},
    "attach": {"cpp": 56, "c": 58, "py": 48, "java": 62},
    "reconnect": {"cpp": 57, "c": 63, "py": 49, "java": 63},
    "header": {"cpp": 38, "c": 45, "py": 30, "java": 44},
    "done": {"cpp": 69, "c": 74, "py": 58, "java": 77},
}


def emit_trace() -> dict[str, Any]:
    nodes: list[dict[str, Any]] = [
        {"id": f"n{i}", "label": str(i + 1), "next": i + 1 if i < 4 else None}
        for i in range(5)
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

    k = 2
    add_step(
        "start",
        "Start with n0(1) -> n1(2) -> n2(3) -> n3(4) -> n4(5) and group size k=2.",
        active=0,
        visited=[],
        pointers={"head": 0, "curr": 0},
        variables={"n": 5, "k": k},
    )

    for index in range(5):
        add_step(
            "scan_len",
            f"Count node n{index}; the list length will determine how many full groups exist.",
            active=index,
            visited=list(range(index + 1)),
            pointers={"head": 0, "scan": index},
            variables={"length": index + 1, "k": k},
        )
    add_step(
        "scan_len",
        "Length is 5, so two full groups of 2 can be reversed and one tail node remains.",
        active=None,
        visited=[0, 1, 2, 3, 4],
        pointers={"head": 0, "scan": None},
        variables={"length": 5, "k": k, "full_groups": 2},
    )

    add_step(
        "group_start",
        "First full group: n0(1) and n1(2). Reverse the two links in place.",
        active=0,
        visited=[],
        pointers={"head": 0, "group_prev": None, "first": 0, "prev": None, "curr": 0},
        variables={"remaining": 5, "count": 0},
    )
    nodes[0]["next"] = None
    add_step(
        "reverse_step",
        "Reverse n0: its next pointer becomes null, making n0 the temporary tail.",
        active=0,
        visited=[],
        pointers={"head": 0, "group_prev": None, "first": 0, "prev": 0, "curr": 1},
        variables={"count": 1},
    )
    nodes[1]["next"] = 0
    add_step(
        "reverse_step",
        "Reverse n1: point n1.next back to n0, completing the reversed pair n1 -> n0.",
        active=1,
        visited=[],
        pointers={"head": 0, "group_prev": None, "first": 0, "prev": 1, "curr": 2},
        variables={"count": 2},
    )
    add_step(
        "attach",
        "Attach the reversed group at the head: head now points to n1(2).",
        active=1,
        visited=[1, 0],
        pointers={"head": 1, "group_prev": None, "prev": 1, "curr": 2},
        variables={"remaining": 3},
    )
    nodes[0]["next"] = 2
    add_step(
        "reconnect",
        "Connect the old group head n0 to the next group start n2; keep n0 as group_prev.",
        active=0,
        visited=[0],
        pointers={"head": 1, "group_prev": 0, "first": 0, "curr": 2},
        variables={"remaining": 3},
    )

    add_step(
        "group_start",
        "Second full group: n2(3) and n3(4). Reverse it the same way.",
        active=2,
        visited=[],
        pointers={"head": 1, "group_prev": 0, "first": 2, "prev": None, "curr": 2},
        variables={"remaining": 3, "count": 0},
    )
    nodes[2]["next"] = None
    add_step(
        "reverse_step",
        "Reverse n2: its next pointer becomes null before attaching the next node.",
        active=2,
        visited=[],
        pointers={"head": 1, "group_prev": 0, "first": 2, "prev": 2, "curr": 3},
        variables={"count": 1},
    )
    nodes[3]["next"] = 2
    add_step(
        "reverse_step",
        "Reverse n3: point n3.next to n2, yielding the reversed pair n3 -> n2.",
        active=3,
        visited=[],
        pointers={"head": 1, "group_prev": 0, "first": 2, "prev": 3, "curr": 4},
        variables={"count": 2},
    )
    nodes[0]["next"] = 3
    add_step(
        "attach",
        "Link the previous group tail n0 to the new group head n3.",
        active=3,
        visited=[3, 2],
        pointers={"head": 1, "group_prev": 0, "prev": 3, "curr": 4},
        variables={"remaining": 1},
    )
    nodes[2]["next"] = 4
    add_step(
        "reconnect",
        "Point old group head n2 at the leftover node n4 so n4 keeps its original position.",
        active=2,
        visited=[2],
        pointers={"head": 1, "group_prev": 2, "first": 2, "curr": 4},
        variables={"remaining": 1},
    )
    add_step(
        "header",
        "Only 1 node remains, fewer than k=2, so the loop stops and n4(5) stays unchanged.",
        active=4,
        visited=[4],
        pointers={"head": 1, "curr": 4},
        variables={"remaining": 1, "k": k},
    )
    add_step(
        "done",
        "Groups are reversed in place; the list reads 2 1 4 3 5.",
        active=None,
        visited=[1, 0, 3, 2, 4],
        pointers={"head": 1, "curr": None},
        variables={"k": k, "result": "2 1 4 3 5"},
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
