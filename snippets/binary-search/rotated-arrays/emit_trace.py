#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the rotated-arrays chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [15, 19, 22, 3, 5, 8, 11]
TARGET = 5

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 7, "c": 8, "py": 5, "java": 8},
    "probe": {"cpp": 10, "c": 11, "py": 8, "java": 11},
    "compare": {"cpp": 12, "c": 13, "py": 10, "java": 13},
    "classify": {"cpp": 20, "c": 21, "py": 17, "java": 21},
    "move_right_lo": {"cpp": 28, "c": 29, "py": 24, "java": 29},
    "move_left_hi": {"cpp": 22, "c": 23, "py": 19, "java": 23},
    "found": {"cpp": 13, "c": 14, "py": 11, "java": 14},
    "done": {"cpp": 49, "c": 58, "py": 37, "java": 56},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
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
                "array": list(array),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    lo = 0
    hi = n - 1
    add_step(
        "start",
        f"Search for {TARGET} in the rotated array using the inclusive window [{lo}, {hi}].",
        active=[],
        compare=None,
        markers={"lo": lo, "hi": hi},
        variables={"n": n, "target": TARGET},
    )

    result = -1
    while lo <= hi:
        mid = lo + (hi - lo) // 2
        value = array[mid]
        add_step(
            "probe",
            f"Probe mid={mid}, which holds {value}.",
            active=[mid],
            compare=None,
            markers={"lo": lo, "hi": hi, "mid": mid},
            variables={"lo": lo, "hi": hi, "mid": mid, "value": value},
        )
        if value == TARGET:
            add_step(
                "compare",
                f"Value {value} equals the target {TARGET}; the search succeeds.",
                active=[mid],
                compare=None,
                markers={"lo": lo, "hi": hi, "mid": mid},
                variables={"mid": mid, "value": value, "target": TARGET},
            )
            result = mid
            add_step(
                "found",
                f"Return index {mid}.",
                active=[mid],
                compare=None,
                markers={"lo": lo, "hi": hi, "mid": mid, "result": mid},
                variables={"result": mid},
            )
            break

        add_step(
            "compare",
            f"Value {value} is not {TARGET}; decide which side remains sorted.",
            active=[mid],
            compare=[lo, mid],
            markers={"lo": lo, "hi": hi, "mid": mid},
            variables={"mid": mid, "value": value, "target": TARGET},
        )
        left = array[lo]
        right = array[hi]
        if left == value and value == right:
            add_step(
                "classify",
                f"Both ends equal the middle value {value}; shrink both ends to skip an ambiguous layer.",
                active=[lo, hi],
                compare=[lo, hi],
                markers={"lo": lo, "hi": hi, "mid": mid},
                variables={"left": left, "mid_value": value, "right": right},
            )
            lo += 1
            hi -= 1
            add_step(
                "classify",
                f"Duplicate ambiguity handled; the new window is [{lo}, {hi}].",
                active=[lo, hi] if lo <= hi else [],
                compare=None,
                markers={"lo": lo, "hi": hi, "mid": mid},
                variables={"lo": lo, "hi": hi},
            )
        elif left <= value:
            add_step(
                "classify",
                f"Since a[lo]={left} <= a[mid]={value}, the left part [{lo}, {mid}] is sorted.",
                active=list(range(lo, mid + 1)),
                compare=[lo, mid],
                markers={"lo": lo, "hi": hi, "mid": mid},
                variables={"left": left, "mid_value": value, "right": right},
            )
            if left <= TARGET and TARGET < value:
                hi = mid - 1
                add_step(
                    "move_left_hi",
                    f"Target {TARGET} lies inside the sorted left part; set hi={hi}.",
                    active=list(range(lo, mid)),
                    compare=None,
                    markers={"lo": lo, "hi": hi, "mid": mid},
                    variables={"lo": lo, "hi": hi},
                )
            else:
                lo = mid + 1
                add_step(
                    "move_right_lo",
                    f"Target {TARGET} is outside the sorted left part; set lo={lo}.",
                    active=list(range(mid + 1, hi + 1)),
                    compare=None,
                    markers={"lo": lo, "hi": hi, "mid": mid},
                    variables={"lo": lo, "hi": hi},
                )
        else:
            add_step(
                "classify",
                f"Since a[lo]={left} > a[mid]={value}, the right part [{mid}, {hi}] is sorted.",
                active=list(range(mid, hi + 1)),
                compare=[mid, hi],
                markers={"lo": lo, "hi": hi, "mid": mid},
                variables={"left": left, "mid_value": value, "right": right},
            )
            if value < TARGET and TARGET <= right:
                lo = mid + 1
                add_step(
                    "move_right_lo",
                    f"Target {TARGET} lies inside the sorted right part; set lo={lo}.",
                    active=list(range(mid + 1, hi + 1)),
                    compare=None,
                    markers={"lo": lo, "hi": hi, "mid": mid},
                    variables={"lo": lo, "hi": hi},
                )
            else:
                hi = mid - 1
                add_step(
                    "move_left_hi",
                    f"Target {TARGET} is outside the sorted right part; set hi={hi}.",
                    active=list(range(lo, mid)),
                    compare=None,
                    markers={"lo": lo, "hi": hi, "mid": mid},
                    variables={"lo": lo, "hi": hi},
                )

    add_step(
        "done",
        f"Search finished; the returned index is {result}.",
        active=[],
        compare=None,
        markers={"result": result if result >= 0 else 0},
        variables={"target": TARGET, "result": result},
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
