#!/usr/bin/env python3
"""Deterministically emit the LinearNode trace for the fast-slow-cycle chapter."""

import json
import sys
from pathlib import Path
from typing import Any

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 19, "c": 24, "py": 20, "java": 33},
    "link_tail": {"cpp": 31, "c": 37, "py": 27, "java": 41},
    "advance": {"cpp": 39, "c": 46, "py": 34, "java": 49},
    "meet": {"cpp": 40, "c": 47, "py": 35, "java": 50},
    "reset": {"cpp": 49, "c": 57, "py": 41, "java": 59},
    "advance_entry": {"cpp": 50, "c": 58, "py": 42, "java": 60},
    "found": {"cpp": 58, "c": 66, "py": 50, "java": 70},
}


def emit_trace() -> dict[str, Any]:
    values = [3, 6, 9, 12, 15]
    nodes: list[dict[str, Any]] = [
        {
            "id": f"n{i}",
            "label": str(value),
            "next": i + 1 if i + 1 < len(values) else None,
        }
        for i, value in enumerate(values)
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
        "Build the chain n0(3) -> n1(6) -> n2(9) -> n3(12) -> n4(15) before wiring any cycle.",
        active=0,
        visited=[],
        pointers={"head": 0, "slow": 0, "fast": 0},
        variables={"n": 5, "link_index": 1},
    )
    nodes[4]["next"] = 1
    add_step(
        "link_tail",
        "Link the tail n4 back to node at index 1, so the tail enters the cycle at n1(6).",
        active=4,
        visited=[],
        pointers={"head": 0, "tail": 4, "cycle_to": 1},
        variables={"n": 5, "link_index": 1},
    )

    add_step(
        "advance",
        "Round 1: slow advances one link to n1(6); fast advances two links to n2(9).",
        active=1,
        visited=[0, 1, 2],
        pointers={"head": 0, "slow": 1, "fast": 2},
        variables={"round": 1},
    )
    add_step(
        "advance",
        "Round 2: slow reaches n2(9); fast jumps from n2 through n3 to n4(15).",
        active=2,
        visited=[0, 1, 2, 3, 4],
        pointers={"head": 0, "slow": 2, "fast": 4},
        variables={"round": 2},
    )
    add_step(
        "advance",
        "Round 3: slow reaches n3(12); fast wraps around the cycle from n4 to n2(9).",
        active=3,
        visited=[0, 1, 2, 3, 4],
        pointers={"head": 0, "slow": 3, "fast": 2},
        variables={"round": 3},
    )
    add_step(
        "meet",
        "Round 4: slow moves to n4(15) and fast also lands on n4, so the pointers meet.",
        active=4,
        visited=[0, 1, 2, 3, 4],
        pointers={"head": 0, "slow": 4, "fast": 4},
        variables={"round": 4},
    )
    add_step(
        "reset",
        "A meeting node exists only if there is a cycle; move slow back to the head n0(3).",
        active=0,
        visited=[],
        pointers={"head": 0, "slow": 0, "fast": 4},
        variables={"meeting": 4},
    )
    add_step(
        "advance_entry",
        "Advance both pointers one link at a time: n0 -> n1 and n4 -> n1; they coincide.",
        active=1,
        visited=[0, 1],
        pointers={"head": 0, "slow": 1, "fast": 1},
        variables={"steps": 1},
    )
    add_step(
        "found",
        "Walk from the head to count the entry position: index 0 holds n0(3), which is not the entry yet.",
        active=0,
        visited=[0],
        pointers={"head": 0, "curr": 0, "slow": 1, "fast": 1},
        variables={"index": 0, "entry": 1},
    )
    add_step(
        "found",
        "Index 1 holds n1(6), the node where the cycle begins; report cycle at 1.",
        active=1,
        visited=[0, 1],
        pointers={"head": 0, "entry": 1, "slow": 1, "fast": 1},
        variables={"entry": 1, "entry_value": 6},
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
