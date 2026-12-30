#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the greedy-exchange chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_DURATIONS = [7, 2, 5, 1, 4, 3]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 10, "c": 31, "py": 8, "java": 20},
    "compare": {"cpp": 24, "c": 15, "py": 10, "java": 30},
    "place": {"cpp": 22, "c": 48, "py": 10, "java": 29},
    "scan": {"cpp": 31, "c": 53, "py": 14, "java": 36},
    "done": {"cpp": 34, "c": 56, "py": 16, "java": 40},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_DURATIONS)
    n = len(array)
    steps: list[dict[str, Any]] = []
    aux: list[int] = []
    total = 0
    elapsed = 0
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
        "Read the six job durations; none are scheduled yet.",
        active=[],
        compare=None,
        markers={},
        aux_values=None,
        variables={"n": n},
    )

    for i in range(n - 1):
        best = i
        for j in range(i + 1, n):
            comparisons += 1
            candidate = best
            left = array[candidate]
            right = array[j]
            if right < left:
                best = j
                outcome = f"so index {j} becomes the new minimum candidate"
            else:
                outcome = f"so index {candidate} stays the minimum candidate"
            add_step(
                "compare",
                f"Compare duration {left} at index {candidate} "
                f"with {right} at index {j}; {outcome}.",
                active=[candidate, j],
                compare=[candidate, j],
                markers={"sorted": i, "i": i, "j": j, "best": best},
                aux_values=aux if aux else None,
                variables={
                    "i": i,
                    "j": j,
                    "best": best,
                    "left": left,
                    "right": right,
                },
            )
        best_value = array[best]
        if best != i:
            array[i], array[best] = array[best], array[i]
            placed = best_value
        else:
            placed = array[i]
        add_step(
            "place",
            f"Smallest remaining duration {placed} now sits at index {i}; "
            f"the sorted prefix has length {i + 1}.",
            active=[i],
            compare=None,
            markers={"sorted": i + 1, "i": i},
            aux_values=aux if aux else None,
            variables={"i": i, "value": placed, "sorted_prefix": i + 1},
        )

    for idx in range(n):
        elapsed += array[idx]
        total += elapsed
        aux.append(elapsed)
        add_step(
            "scan",
            f"Schedule duration {array[idx]} at position {idx}; "
            f"completion time {elapsed}, running sum {total}.",
            active=[idx],
            compare=None,
            markers={"sorted": n, "scan": idx},
            aux_values=aux,
            variables={
                "scan": idx,
                "duration": array[idx],
                "completion": elapsed,
                "total": total,
            },
        )

    assert array == sorted(INPUT_DURATIONS)
    add_step(
        "done",
        f"All jobs are scheduled in shortest-duration-first order; "
        f"total completion time is {total}.",
        active=[],
        compare=None,
        markers={"sorted": n},
        aux_values=aux,
        variables={"n": n, "comparisons": comparisons, "total": total},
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
