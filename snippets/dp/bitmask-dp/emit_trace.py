#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the bitmask DP chapter."""

import json
import sys
from pathlib import Path
from typing import Any

COST = [
    [7, 3, 9, 4],
    [6, 5, 2, 8],
    [1, 9, 4, 6],
    [5, 2, 7, 3],
]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 25, "c": 44, "py": 17, "java": 34},
    "candidate": {"cpp": 43, "c": 62, "py": 31, "java": 52},
    "update": {"cpp": 45, "c": 64, "py": 33, "java": 54},
    "done": {"cpp": 53, "c": 71, "py": 38, "java": 61},
}


def emit_trace() -> dict[str, Any]:
    n = len(COST)
    total = 1 << n
    inf = 4_000_000_000_000_000_000
    dp = [inf] * total
    dp[0] = 0
    steps: list[dict[str, Any]] = []

    def shown() -> list[int]:
        return [-1 if value == inf else value for value in dp]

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
                "array": shown(),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    add_step(
        "start",
        "Start with four jobs: dp[0] = 0, and the other 15 masks display as -1 "
        "until a transition reaches them.",
        active=[0],
        compare=None,
        markers={"sorted": 0, "mask": 0},
        variables={"n": n, "masks": total},
    )

    for mask in range(total):
        if dp[mask] == inf:
            continue
        slot = mask.bit_count()
        if slot >= n:
            continue
        for job in range(n):
            if mask & (1 << job):
                continue
            c = COST[job][slot]
            if c < 0:
                continue
            nxt = mask | (1 << job)
            previous = dp[nxt]
            candidate = dp[mask] + c
            updated = candidate < previous
            if updated:
                dp[nxt] = candidate
            if updated:
                narration = (
                    f"From mask {mask} (cost {dp[mask]}), assign job {job} to "
                    f"slot {slot} for {c}: candidate {candidate} improves mask "
                    f"{nxt} from {'unset' if previous == inf else previous} to "
                    f"{candidate}."
                )
            else:
                narration = (
                    f"From mask {mask} (cost {dp[mask]}), assign job {job} to "
                    f"slot {slot} for {c}: candidate {candidate} does not beat "
                    f"mask {nxt} = {previous}."
                )
            add_step(
                "update" if updated else "candidate",
                narration,
                active=[nxt],
                compare=[mask, nxt],
                markers={"mask": mask, "next": nxt, "sorted": mask},
                variables={
                    "mask": mask,
                    "source_cost": dp[mask],
                    "job": job,
                    "slot": slot,
                    "cell_cost": c,
                    "next": nxt,
                    "previous": None if previous == inf else previous,
                    "candidate": candidate,
                    "updated": updated,
                },
            )

    assert dp[total - 1] == 9
    add_step(
        "done",
        "Mask 15 has all four bits set, so dp[15] = 9 is the cheapest complete assignment.",
        active=[total - 1],
        compare=None,
        markers={"sorted": total, "answer": total - 1},
        variables={
            "answer": dp[total - 1],
            "masks": total,
            "reached": sum(1 for value in dp if value != inf),
        },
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
