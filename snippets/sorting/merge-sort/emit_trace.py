#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the merge-sort chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [38, 27, 43, 3, 9, 82, 10]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 36, "c": 36, "py": 4, "java": 36},
    "base": {"cpp": 38, "c": 37, "py": 5, "java": 37},
    "split": {"cpp": 41, "c": 40, "py": 7, "java": 40},
    "compare": {"cpp": 12, "c": 12, "py": 14, "java": 12},
    "take_left": {"cpp": 13, "c": 13, "py": 15, "java": 13},
    "take_right": {"cpp": 16, "c": 16, "py": 18, "java": 16},
    "take_left_rest": {"cpp": 22, "c": 22, "py": 22, "java": 22},
    "take_right_rest": {"cpp": 27, "c": 27, "py": 26, "java": 27},
    "copy": {"cpp": 32, "c": 32, "py": 30, "java": 32},
    "done": {"cpp": 60, "c": 71, "py": 41, "java": 65},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    tmp = [0] * n
    steps: list[dict[str, Any]] = []
    comparisons = 0
    writes = 0

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        compare: list[int] | None,
        markers: dict[str, int],
        aux: list[int] | None,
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
                "aux": list(aux) if aux is not None else None,
            }
        )

    def merge_sort(l: int, r: int, depth: int) -> None:
        nonlocal comparisons, writes
        if r - l <= 1:
            add_step(
                "base",
                f"Base case: interval [{l}, {r}) holds one value, so it is already sorted.",
                active=[l],
                compare=None,
                markers={"l": l, "r": r},
                aux=None,
                variables={"depth": depth, "l": l, "r": r},
            )
            return

        m = l + (r - l) // 2
        add_step(
            "split",
            f"Split [{l}, {r}) at m={m}; sort each half before merging.",
            active=list(range(l, r)),
            compare=None,
            markers={"l": l, "m": m, "r": r},
            aux=None,
            variables={"depth": depth, "l": l, "m": m, "r": r},
        )

        merge_sort(l, m, depth + 1)
        merge_sort(m, r, depth + 1)

        i = l
        j = m
        k = l
        merged: list[int] = []
        while i < m and j < r:
            comparisons += 1
            add_step(
                "compare",
                f"Compare left {array[i]} at index {i} with right {array[j]} at index {j}.",
                active=[i, j],
                compare=[i, j],
                markers={"l": l, "m": m, "r": r, "i": i, "j": j},
                aux=merged if merged else None,
                variables={
                    "depth": depth,
                    "l": l,
                    "m": m,
                    "r": r,
                    "i": i,
                    "j": j,
                    "left": array[i],
                    "right": array[j],
                },
            )
            if array[i] <= array[j]:
                value = array[i]
                tmp[k] = value
                merged.append(value)
                add_step(
                    "take_left",
                    f"Left value {value} is no larger, so copy it into merged slot {k}.",
                    active=[i],
                    compare=None,
                    markers={"l": l, "m": m, "r": r, "i": i, "j": j, "k": k},
                    aux=merged,
                    variables={
                        "depth": depth,
                        "l": l,
                        "m": m,
                        "r": r,
                        "i": i,
                        "j": j,
                        "k": k,
                        "value": value,
                    },
                )
                i += 1
            else:
                value = array[j]
                tmp[k] = value
                merged.append(value)
                add_step(
                    "take_right",
                    f"Right value {value} is smaller, so copy it into merged slot {k}.",
                    active=[j],
                    compare=None,
                    markers={"l": l, "m": m, "r": r, "i": i, "j": j, "k": k},
                    aux=merged,
                    variables={
                        "depth": depth,
                        "l": l,
                        "m": m,
                        "r": r,
                        "i": i,
                        "j": j,
                        "k": k,
                        "value": value,
                    },
                )
                j += 1
            k += 1

        while i < m:
            value = array[i]
            tmp[k] = value
            merged.append(value)
            add_step(
                "take_left_rest",
                f"Right half is exhausted; append remaining left value {value} at slot {k}.",
                active=[i],
                compare=None,
                markers={"l": l, "m": m, "r": r, "i": i, "k": k},
                aux=merged,
                variables={
                    "depth": depth,
                    "l": l,
                    "m": m,
                    "r": r,
                    "i": i,
                    "k": k,
                    "value": value,
                },
            )
            i += 1
            k += 1

        while j < r:
            value = array[j]
            tmp[k] = value
            merged.append(value)
            add_step(
                "take_right_rest",
                f"Left half is exhausted; append remaining right value {value} at slot {k}.",
                active=[j],
                compare=None,
                markers={"l": l, "m": m, "r": r, "j": j, "k": k},
                aux=merged,
                variables={
                    "depth": depth,
                    "l": l,
                    "m": m,
                    "r": r,
                    "j": j,
                    "k": k,
                    "value": value,
                },
            )
            j += 1
            k += 1

        for t in range(l, r):
            array[t] = tmp[t]
            writes += 1
            add_step(
                "copy",
                f"Write merged value {array[t]} from the buffer back to position {t}.",
                active=[t],
                compare=None,
                markers={"l": l, "m": m, "r": r, "t": t},
                aux=merged,
                variables={
                    "depth": depth,
                    "l": l,
                    "m": m,
                    "r": r,
                    "t": t,
                    "value": array[t],
                },
            )

    add_step(
        "start",
        "Start merge sort on the full array.",
        active=list(range(n)),
        compare=None,
        markers={"l": 0, "r": n},
        aux=None,
        variables={"n": n},
    )
    merge_sort(0, n, 0)
    assert array == sorted(INPUT_VALUES)
    add_step(
        "done",
        "Every half has been merged; the array is sorted.",
        active=[],
        compare=None,
        markers={"sorted": n},
        aux=None,
        variables={"n": n, "comparisons": comparisons, "writes": writes},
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
