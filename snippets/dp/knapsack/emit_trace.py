#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the knapsack chapter."""

import json
import sys
from pathlib import Path
from typing import Any

CAPACITY = 7
ITEMS = [(3, 4), (4, 5), (2, 3), (1, 2)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 14, "c": 17, "py": 10, "java": 21},
    "check": {"cpp": 23, "c": 32, "py": 19, "java": 31},
    "update": {"cpp": 25, "c": 34, "py": 21, "java": 33},
    "done": {"cpp": 29, "c": 38, "py": 22, "java": 37},
}


def emit_trace() -> dict[str, Any]:
    dp = [0] * (CAPACITY + 1)
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        compare: list[int] | None,
        markers: dict[str, int],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(dp),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    add_step(
        "start",
        "Start with capacity 7 and zero out dp for every capacity 0 through 7.",
        active=[],
        compare=None,
        markers={"sorted": 0},
        variables={"capacity": CAPACITY, "items": len(ITEMS)},
    )

    for item_index, (weight, value) in enumerate(ITEMS, start=1):
        for c in range(CAPACITY, weight - 1, -1):
            previous = dp[c]
            candidate = dp[c - weight] + value
            updated = candidate > previous
            if updated:
                dp[c] = candidate
            narration = (
                f"Item {item_index} (weight {weight}, value {value}) at capacity {c}: "
                f"taking it gives dp[{c - weight}] + {value} = {candidate}, which "
                f"beats {previous}, so dp[{c}] becomes {candidate}."
                if updated
                else f"Item {item_index} (weight {weight}, value {value}) at capacity "
                f"{c}: taking it gives {candidate}, which does not beat {previous}; "
                f"keep dp[{c}] = {previous}."
            )
            add_step(
                "update" if updated else "check",
                narration,
                active=[c],
                compare=[c, c - weight],
                markers={"from": c - weight, "sorted": 0},
                variables={
                    "item": item_index,
                    "weight": weight,
                    "value": value,
                    "c": c,
                    "previous": previous,
                    "candidate": candidate,
                    "updated": updated,
                    "dp_c": dp[c],
                },
            )

    assert dp[CAPACITY] == 10
    add_step(
        "done",
        "After all four items, dp[7] = 10 is the best value that fits in capacity 7.",
        active=[],
        compare=None,
        markers={"sorted": CAPACITY + 1},
        variables={"answer": dp[CAPACITY]},
    )
    return {"kind": "array_1d", "steps": steps}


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
