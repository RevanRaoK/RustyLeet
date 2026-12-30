#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the merge-intervals chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_INTERVALS = [(6, 8), (1, 4), (0, 6), (9, 11), (3, 5), (10, 12)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 16, "c": 29, "py": 8, "java": 20},
    "compare": {"cpp": 27, "c": 17, "py": 16, "java": 32},
    "place": {"cpp": 25, "c": 51, "py": 16, "java": 31},
    "merge": {"cpp": 36, "c": 55, "py": 19, "java": 44},
    "done": {"cpp": 44, "c": 63, "py": 24, "java": 55},
}


def emit_trace() -> dict[str, Any]:
    array: list[int] = []
    for start, end in INPUT_INTERVALS:
        array.extend([start, end])
    n = len(INPUT_INTERVALS)
    steps: list[dict[str, Any]] = []
    merged: list[int] = []
    comparisons = 0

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
        "Read six closed intervals; each occupies two adjacent array cells.",
        active=[],
        compare=None,
        markers={},
        aux_values=None,
        variables={"n": n},
    )

    def pair_key(idx: int) -> tuple[int, int]:
        return (array[2 * idx], array[2 * idx + 1])

    for i in range(n):
        best = i
        if i < n - 1:
            for j in range(i + 1, n):
                comparisons += 1
                candidate = best
                start_c = array[2 * candidate]
                end_c = array[2 * candidate + 1]
                start_j = array[2 * j]
                end_j = array[2 * j + 1]
                if pair_key(j) < pair_key(candidate):
                    best = j
                    outcome = f"index {j} moves ahead in the sorted order"
                else:
                    outcome = f"index {candidate} stays ahead in the sorted order"
                tie_note = " (start tie broken by smaller end)" if start_c == start_j else ""
                add_step(
                    "compare",
                    f"Compare interval [{start_c}, {end_c}] at pair {candidate} "
                    f"with [{start_j}, {end_j}] at pair {j}{tie_note}; {outcome}.",
                    active=[2 * candidate, 2 * candidate + 1, 2 * j, 2 * j + 1],
                    compare=[2 * candidate, 2 * j],
                    markers={"sorted": 2 * i, "i": i, "j": j, "best": best},
                    aux_values=merged if merged else None,
                    variables={
                        "i": i,
                        "j": j,
                        "best": best,
                        "candidate_start": start_c,
                        "other_start": start_j,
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
            f"Interval [{placed_start}, {placed_end}] will {action} sorted pair {i}; "
            f"sorted prefix is now {i + 1} interval(s).",
            active=[2 * i, 2 * i + 1],
            compare=None,
            markers={"sorted": 2 * (i + 1), "i": i},
            aux_values=merged if merged else None,
            variables={"i": i, "interval_start": placed_start, "interval_end": placed_end},
        )

    for p in range(n):
        start = array[2 * p]
        end = array[2 * p + 1]
        current_end = merged[-1] if merged else None
        if current_end is None:
            merged.extend([start, end])
            action = "new"
            narration = (
                f"No merged interval exists yet, so open [{start}, {end}] in the output."
            )
        elif start <= current_end:
            if end > current_end:
                merged[-1] = end
                action = "extend"
                narration = (
                    f"Start {start} is at most the open interval's end {current_end}; "
                    f"extend the merged end to {end}."
                )
            else:
                action = "contained"
                narration = (
                    f"Start {start} is at most the open interval's end {current_end}, "
                    f"and its end {end} is already inside; nothing changes."
                )
        else:
            merged.extend([start, end])
            action = "new"
            narration = (
                f"Start {start} is greater than the open interval's end {current_end}; "
                f"close that group and open [{start}, {end}]."
            )
        add_step(
            "merge",
            narration,
            active=[2 * p, 2 * p + 1],
            compare=None,
            markers={"sorted": 2 * n, "scan": p},
            aux_values=merged,
            variables={
                "scan": p,
                "start": start,
                "end": end,
                "previous_end": current_end,
                "action": action,
                "merged_count": len(merged) // 2,
            },
        )

    expected: list[int] = []
    for start, end in sorted(INPUT_INTERVALS, key=lambda pair: (pair[0], pair[1])):
        if expected and start <= expected[-1]:
            if end > expected[-1]:
                expected[-1] = end
        else:
            expected.extend([start, end])
    assert merged == expected == [0, 8, 9, 12]
    add_step(
        "done",
        f"Sweep complete: {len(merged) // 2} merged interval(s) remain after "
        f"{comparisons} sort comparisons.",
        active=[],
        compare=None,
        markers={"sorted": 2 * n},
        aux_values=merged,
        variables={
            "n": n,
            "merged_count": len(merged) // 2,
            "comparisons": comparisons,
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
