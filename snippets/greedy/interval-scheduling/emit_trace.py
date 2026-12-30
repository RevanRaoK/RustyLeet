#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the interval-scheduling chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_INTERVALS = [(5, 7), (1, 4), (8, 9), (3, 5), (0, 6), (5, 9)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 16, "c": 30, "py": 8, "java": 20},
    "compare": {"cpp": 27, "c": 18, "py": 16, "java": 32},
    "place": {"cpp": 25, "c": 52, "py": 16, "java": 31},
    "sweep": {"cpp": 38, "c": 58, "py": 21, "java": 45},
    "done": {"cpp": 44, "c": 64, "py": 25, "java": 52},
}


def emit_trace() -> dict[str, Any]:
    array: list[int] = []
    for start, end in INPUT_INTERVALS:
        array.extend([start, end])
    n = len(INPUT_INTERVALS)
    steps: list[dict[str, Any]] = []
    chosen: list[int] = []
    comparisons = 0
    chosen_count = 0
    last_end: int | None = None

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        compare: list[int] | None,
        markers: dict[str, int],
        aux_values: list[int] | None,
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(array),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": list(aux_values) if aux_values is not None else None,
            }
        )

    add_step(
        "start",
        "Read six half-open intervals; each occupies two adjacent array cells.",
        active=[],
        compare=None,
        markers={},
        aux_values=None,
        variables={"n": n},
    )

    def pair_key(idx: int) -> tuple[int, int]:
        return (array[2 * idx + 1], array[2 * idx])

    for i in range(n):
        best = i
        if i < n - 1:
            for j in range(i + 1, n):
                comparisons += 1
                candidate = best
                end_c = array[2 * candidate + 1]
                start_c = array[2 * candidate]
                end_j = array[2 * j + 1]
                start_j = array[2 * j]
                if pair_key(j) < pair_key(candidate):
                    best = j
                    outcome = f"index {j} becomes the new earliest-finish candidate"
                else:
                    outcome = f"index {candidate} stays the earliest-finish candidate"
                tie_note = " (end tie broken by smaller start)" if end_c == end_j else ""
                add_step(
                    "compare",
                    f"Compare interval [{start_c}, {end_c}) at pair {candidate} "
                    f"with [{start_j}, {end_j}) at pair {j}{tie_note}; {outcome}.",
                    active=[2 * candidate, 2 * candidate + 1, 2 * j, 2 * j + 1],
                    compare=[2 * candidate + 1, 2 * j + 1],
                    markers={"sorted": 2 * i, "i": i, "j": j, "best": best},
                    aux_values=chosen if chosen else None,
                    variables={
                        "i": i,
                        "j": j,
                        "best": best,
                        "candidate_end": end_c,
                        "other_end": end_j,
                    },
                )
        placed_start = array[2 * best]
        placed_end = array[2 * best + 1]
        if best != i:
            array[2 * i], array[2 * best] = array[2 * best], array[2 * i]
            array[2 * i + 1], array[2 * best + 1] = array[2 * best + 1], array[2 * i + 1]
            action = "swap into"
        else:
            action = "stay at"
        add_step(
            "place",
            f"Interval [{placed_start}, {placed_end}) will {action} sorted pair {i}; "
            f"sorted prefix is now {i + 1} interval(s).",
            active=[2 * i, 2 * i + 1],
            compare=None,
            markers={"sorted": 2 * (i + 1), "i": i},
            aux_values=chosen if chosen else None,
            variables={"i": i, "interval_start": placed_start, "interval_end": placed_end},
        )

    for p in range(n):
        start = array[2 * p]
        end = array[2 * p + 1]
        previous_end = last_end
        if previous_end is None:
            compatible = True
            narration = (
                f"First interval [{start}, {end}) is always selected; "
                f"the finish boundary becomes {end}."
            )
        elif start >= previous_end:
            compatible = True
            narration = (
                f"Start {start} is at or after the finish boundary {previous_end}, "
                f"so select [{start}, {end}) and move the boundary to {end}."
            )
        else:
            compatible = False
            narration = (
                f"Start {start} is before the finish boundary {previous_end}, "
                f"so skip [{start}, {end})."
            )
        if compatible:
            chosen.extend([start, end])
            chosen_count += 1
            last_end = end
        add_step(
            "sweep",
            narration,
            active=[2 * p, 2 * p + 1],
            compare=None,
            markers={"sorted": 2 * n, "scan": p},
            aux_values=chosen if chosen else None,
            variables={
                "scan": p,
                "start": start,
                "end": end,
                "previous_end": previous_end,
                "picked": compatible,
                "count": chosen_count,
            },
        )

    expected_chosen: list[int] = []
    expected_end: int | None = None
    for start, end in sorted(INPUT_INTERVALS, key=lambda pair: (pair[1], pair[0])):
        if expected_end is None or start >= expected_end:
            expected_chosen.extend([start, end])
            expected_end = end
    assert chosen == expected_chosen
    add_step(
        "done",
        f"Earliest-finish sweep is complete: {chosen_count} non-overlapping "
        f"interval(s) selected after {comparisons} sort comparisons.",
        active=[],
        compare=None,
        markers={"sorted": 2 * n},
        aux_values=chosen,
        variables={"n": n, "count": chosen_count, "comparisons": comparisons},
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
