#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the quick-sort chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [7, 2, 9, 4, 9, 1, 5]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 60, "c": 73, "py": 44, "java": 76},
    "call": {"cpp": 8, "c": 14, "py": 5, "java": 8},
    "base": {"cpp": 9, "c": 15, "py": 6, "java": 9},
    "pivot": {"cpp": 24, "c": 30, "py": 17, "java": 30},
    "init": {"cpp": 25, "c": 31, "py": 18, "java": 31},
    "compare": {"cpp": 29, "c": 35, "py": 22, "java": 35},
    "swap_left": {"cpp": 30, "c": 36, "py": 23, "java": 36},
    "swap_right": {"cpp": 34, "c": 40, "py": 27, "java": 42},
    "advance_equal": {"cpp": 37, "c": 43, "py": 30, "java": 47},
    "partition_done": {"cpp": 40, "c": 46, "py": 31, "java": 50},
    "done": {"cpp": 68, "c": 81, "py": 45, "java": 86},
}


def fmt_range(start: int, end: int) -> str:
    if start > end:
        return "none"
    return f"[{start}, {end}]"


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    steps: list[dict[str, Any]] = []
    comparisons = 0
    swaps = 0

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
                "array": list(array),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    def quick_sort(lo: int, hi: int, depth: int) -> None:
        nonlocal comparisons, swaps
        add_step(
            "call",
            f"Enter quick_sort on the inclusive range [{lo}, {hi}] at depth {depth}.",
            active=[lo, hi],
            compare=None,
            markers={"l": lo, "r": hi},
            variables={"lo": lo, "hi": hi, "depth": depth},
        )
        if lo >= hi:
            add_step(
                "base",
                f"Range [{lo}, {hi}] holds at most one element, so it is already sorted.",
                active=[lo] if 0 <= lo < n else [],
                compare=None,
                markers={"l": lo, "r": hi},
                variables={"lo": lo, "hi": hi, "depth": depth},
            )
            return

        mid = lo + (hi - lo) // 2
        x = array[lo]
        y = array[mid]
        z = array[hi]
        if x > y:
            x, y = y, x
        if y > z:
            y, z = z, y
        if x > y:
            x, y = y, x
        pivot = y
        add_step(
            "pivot",
            f"Median of a[{lo}]={array[lo]}, a[{mid}]={array[mid]}, a[{hi}]={array[hi]} is pivot {pivot}.",
            active=[lo, mid, hi],
            compare=None,
            markers={"l": lo, "r": hi, "m": mid},
            variables={"lo": lo, "hi": hi, "mid": mid, "pivot": pivot},
        )

        lt = lo
        i = lo
        gt = hi
        add_step(
            "init",
            f"Begin three-way partitioning with lt={lt}, i={i}, gt={gt}.",
            active=[lt, i, gt],
            compare=None,
            markers={"l": lo, "r": hi, "m": mid, "lt": lt, "i": i, "gt": gt},
            variables={"pivot": pivot, "lt": lt, "i": i, "gt": gt},
        )

        while i <= gt:
            comparisons += 1
            value = array[i]
            add_step(
                "compare",
                f"Compare a[{i}]={value} with pivot {pivot}.",
                active=[i],
                compare=None,
                markers={"l": lo, "r": hi, "lt": lt, "i": i, "gt": gt},
                variables={"i": i, "value": value, "pivot": pivot},
            )
            if value < pivot:
                other = array[lt]
                array[lt], array[i] = array[i], array[lt]
                swaps += 1
                add_step(
                    "swap_left",
                    f"{value} < {pivot}; swap positions {lt} ({other}) and {i} ({value}) and grow the lower region.",
                    active=[lt, i],
                    compare=None,
                    markers={"l": lo, "r": hi, "lt": lt, "i": i, "gt": gt},
                    variables={"lt": lt, "i": i, "value": value, "pivot": pivot},
                )
                lt += 1
                i += 1
            elif value > pivot:
                other = array[gt]
                array[gt], array[i] = array[i], array[gt]
                swaps += 1
                add_step(
                    "swap_right",
                    f"{value} > {pivot}; swap positions {i} ({value}) and {gt} ({other}) and shrink the upper region.",
                    active=[i, gt],
                    compare=None,
                    markers={"l": lo, "r": hi, "lt": lt, "i": i, "gt": gt},
                    variables={"i": i, "gt": gt, "value": value, "pivot": pivot},
                )
                gt -= 1
            else:
                add_step(
                    "advance_equal",
                    f"{value} equals {pivot}; keep it in the middle region and advance i.",
                    active=[i],
                    compare=None,
                    markers={"l": lo, "r": hi, "lt": lt, "i": i, "gt": gt},
                    variables={"i": i, "value": value, "pivot": pivot},
                )
                i += 1

        equal_region = list(range(lt, gt + 1)) if lt <= gt else []
        add_step(
            "partition_done",
            f"Partition finished: values below {pivot}: {fmt_range(lo, lt - 1)}, equals: {fmt_range(lt, gt)}, values above: {fmt_range(gt + 1, hi)}.",
            active=equal_region,
            compare=None,
            markers={"l": lo, "r": hi, "lt": lt, "gt": gt},
            variables={"pivot": pivot, "lt": lt, "gt": gt, "depth": depth},
        )
        if lo < lt:
            quick_sort(lo, lt - 1, depth + 1)
        if gt < hi:
            quick_sort(gt + 1, hi, depth + 1)

    add_step(
        "start",
        f"Start quick sort on the full array of {n} values.",
        active=list(range(n)),
        compare=None,
        markers={"l": 0, "r": n - 1},
        variables={"n": n},
    )
    quick_sort(0, n - 1, 0)
    assert array == sorted(INPUT_VALUES)
    add_step(
        "done",
        f"Every partition finished; the array is sorted after {comparisons} comparisons and {swaps} swaps.",
        active=[],
        compare=None,
        markers={"sorted": n},
        variables={"n": n, "comparisons": comparisons, "swaps": swaps},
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
