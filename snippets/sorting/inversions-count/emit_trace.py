#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the inversions-count chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [4, 1, 3, 2]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 57, "c": 69, "py": 41, "java": 63},
    "base": {"cpp": 9, "c": 9, "py": 6, "java": 9},
    "split": {"cpp": 11, "c": 11, "py": 7, "java": 11},
    "merge_start": {"cpp": 13, "c": 13, "py": 9, "java": 13},
    "compare": {"cpp": 17, "c": 17, "py": 13, "java": 17},
    "take_left": {"cpp": 18, "c": 18, "py": 14, "java": 18},
    "take_right": {"cpp": 21, "c": 21, "py": 17, "java": 21},
    "add_inv": {"cpp": 22, "c": 22, "py": 18, "java": 22},
    "take_left_rest": {"cpp": 28, "c": 28, "py": 22, "java": 28},
    "take_right_rest": {"cpp": 33, "c": 33, "py": 26, "java": 33},
    "copy": {"cpp": 38, "c": 38, "py": 30, "java": 38},
    "done": {"cpp": 59, "c": 71, "py": 42, "java": 65},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    tmp = [0] * n
    steps: list[dict[str, Any]] = []
    comparisons = 0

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

    def sort_count(l: int, r: int, depth: int) -> int:
        nonlocal comparisons
        if r - l <= 1:
            add_step(
                "base",
                f"Base case: interval [{l}, {r}) has at most one value and contributes 0 inversions.",
                active=[l] if l < n else [],
                compare=None,
                markers={"l": l, "r": r},
                aux=None,
                variables={"depth": depth, "l": l, "r": r, "inversions": 0},
            )
            return 0

        m = l + (r - l) // 2
        add_step(
            "split",
            f"Split [{l}, {r}) at m={m}; count inversions in both halves, then across them.",
            active=list(range(l, r)),
            compare=None,
            markers={"l": l, "m": m, "r": r},
            aux=None,
            variables={"depth": depth, "l": l, "m": m, "r": r},
        )

        total = sort_count(l, m, depth + 1) + sort_count(m, r, depth + 1)
        add_step(
            "merge_start",
            f"Merge sorted halves [{l}, {m}) and [{m}, {r}) while adding cross inversions.",
            active=list(range(l, r)),
            compare=None,
            markers={"l": l, "m": m, "r": r},
            aux=None,
            variables={"depth": depth, "l": l, "m": m, "r": r, "inversions": total},
        )

        i = l
        j = m
        k = l
        merged: list[int] = []
        while i < m and j < r:
            comparisons += 1
            add_step(
                "compare",
                f"Compare left a[{i}]={array[i]} with right a[{j}]={array[j]}.",
                active=[i, j],
                compare=[i, j],
                markers={"l": l, "m": m, "r": r, "i": i, "j": j},
                aux=merged if merged else None,
                variables={
                    "depth": depth,
                    "i": i,
                    "j": j,
                    "left": array[i],
                    "right": array[j],
                    "inversions": total,
                },
            )
            if array[i] <= array[j]:
                value = array[i]
                tmp[k] = value
                merged.append(value)
                add_step(
                    "take_left",
                    f"Left value {value} is no larger; copy it to merged slot {k}. Equal values do not form an inversion.",
                    active=[i],
                    compare=None,
                    markers={"l": l, "m": m, "r": r, "i": i, "j": j, "k": k},
                    aux=merged,
                    variables={"i": i, "j": j, "k": k, "value": value, "inversions": total},
                )
                i += 1
            else:
                value = array[j]
                tmp[k] = value
                merged.append(value)
                add_step(
                    "take_right",
                    f"Right value {value} is smaller; copy it to merged slot {k} and count cross inversions.",
                    active=[j],
                    compare=None,
                    markers={"l": l, "m": m, "r": r, "i": i, "j": j, "k": k},
                    aux=merged,
                    variables={"i": i, "j": j, "k": k, "value": value, "inversions": total},
                )
                added = m - i
                total += added
                add_step(
                    "add_inv",
                    f"Every remaining left element [{i}, {m}) exceeds {value}, adding {added}; total is now {total}.",
                    active=[i, m],
                    compare=None,
                    markers={"l": l, "m": m, "r": r, "i": i, "j": j, "k": k},
                    aux=merged,
                    variables={
                        "i": i,
                        "m": m,
                        "j": j,
                        "added": added,
                        "inversions": total,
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
                variables={"i": i, "k": k, "value": value, "inversions": total},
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
                variables={"j": j, "k": k, "value": value, "inversions": total},
            )
            j += 1
            k += 1

        for t in range(l, r):
            array[t] = tmp[t]
            add_step(
                "copy",
                f"Write merged value {array[t]} from the buffer back to index {t}.",
                active=[t],
                compare=None,
                markers={"l": l, "m": m, "r": r, "t": t},
                aux=merged,
                variables={"t": t, "value": array[t], "inversions": total},
            )
        return total

    add_step(
        "start",
        "Start merge-sort inversion counting on the full array.",
        active=list(range(n)),
        compare=None,
        markers={"l": 0, "r": n},
        aux=None,
        variables={"n": n, "inversions": 0},
    )
    result = sort_count(0, n, 0)
    assert array == sorted(INPUT_VALUES)
    assert result == 4
    add_step(
        "done",
        f"The array is sorted and the inversion total is {result} across {comparisons} comparisons.",
        active=[],
        compare=None,
        markers={"sorted": n},
        aux=None,
        variables={"n": n, "inversions": result, "comparisons": comparisons},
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
        print(f"emit_trace: mismatch in {path}", file=sys.stderr)
        return 1
    print(
        "Usage: emit_trace.py [--check <trace.json> | --write <trace.json>]",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
