#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the sorted-arrays chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [1, 3, 3, 5, 8, 8, 8, 12, 15]
TARGET = 8

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 7, "c": 8, "py": 5, "java": 8},
    "probe": {"cpp": 10, "c": 11, "py": 8, "java": 11},
    "compare": {"cpp": 11, "c": 12, "py": 9, "java": 12},
    "move_lo": {"cpp": 12, "c": 13, "py": 10, "java": 13},
    "move_hi": {"cpp": 14, "c": 15, "py": 12, "java": 15},
    "verify": {"cpp": 17, "c": 18, "py": 13, "java": 18},
    "done": {"cpp": 35, "c": 44, "py": 25, "java": 42},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    steps: list[dict[str, Any]] = []
    probes = 0

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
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
                "compare": None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    lo = 0
    hi = n
    add_step(
        "start",
        f"Begin searching for {TARGET} inside the sorted array; the half-open window is [0, {n}).",
        active=[],
        markers={"sorted": n, "lo": lo, "hi": hi},
        variables={"n": n, "target": TARGET},
    )

    result = -1
    while lo < hi:
        mid = lo + (hi - lo) // 2
        probes += 1
        add_step(
            "probe",
            f"Probe the midpoint of [lo={lo}, hi={hi}): mid={mid} holding {array[mid]}.",
            active=[mid],
            markers={"sorted": n, "lo": lo, "hi": hi, "mid": mid},
            variables={"lo": lo, "hi": hi, "mid": mid, "value": array[mid]},
        )
        add_step(
            "compare",
            f"Compare {array[mid]} with the target {TARGET}.",
            active=[mid],
            markers={"sorted": n, "lo": lo, "hi": hi, "mid": mid},
            variables={"mid": mid, "value": array[mid], "target": TARGET},
        )
        if array[mid] < TARGET:
            add_step(
                "move_lo",
                f"Value {array[mid]} is below {TARGET}, so discard [lo, mid] and set lo={mid + 1}.",
                active=[mid],
                markers={"sorted": n, "lo": mid + 1, "hi": hi, "mid": mid},
                variables={"lo": mid + 1, "hi": hi, "mid": mid},
            )
            lo = mid + 1
        else:
            add_step(
                "move_hi",
                f"Value {array[mid]} is not below {TARGET}, so keep mid and set hi={mid}.",
                active=[mid],
                markers={"sorted": n, "lo": lo, "hi": mid, "mid": mid},
                variables={"lo": lo, "hi": mid, "mid": mid},
            )
            hi = mid

    if lo < n and array[lo] == TARGET:
        result = lo
        add_step(
            "verify",
            f"The window collapsed onto index {lo}, whose value is {array[lo]}; this is the first occurrence.",
            active=[lo],
            markers={"sorted": n, "lo": lo, "hi": hi, "mid": lo, "result": lo},
            variables={"lo": lo, "value": array[lo], "result": result},
        )
    else:
        add_step(
            "verify",
            f"The window collapsed onto index {lo}; the target is absent.",
            active=[],
            markers={"sorted": n, "lo": lo, "hi": hi},
            variables={"lo": lo, "result": -1},
        )

    add_step(
        "done",
        f"Search complete: the first index of {TARGET} is {result} after {probes} probes.",
        active=[],
        markers={"sorted": n, "result": result if result >= 0 else 0},
        variables={"target": TARGET, "result": result, "probes": probes},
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
