#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the search-on-answer chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_WEIGHTS = [3, 2, 2, 4, 1, 4]
DAYS = 3

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 33, "c": 34, "py": 19, "java": 25},
    "probe": {"cpp": 36, "c": 37, "py": 22, "java": 34},
    "fit": {"cpp": 15, "c": 16, "py": 12, "java": 15},
    "new_day": {"cpp": 12, "c": 13, "py": 9, "java": 12},
    "check": {"cpp": 37, "c": 38, "py": 23, "java": 35},
    "accept": {"cpp": 38, "c": 39, "py": 24, "java": 36},
    "reject": {"cpp": 40, "c": 41, "py": 26, "java": 38},
    "done": {"cpp": 58, "c": 67, "py": 37, "java": 62},
}


def emit_trace() -> dict[str, Any]:
    weights = list(INPUT_WEIGHTS)
    n = len(weights)
    steps: list[dict[str, Any]] = []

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
                "array": list(weights),
                "active": list(active),
                "compare": None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    lo = max(weights)
    hi = sum(weights)
    add_step(
        "start",
        f"The answer lies between the heaviest item {lo} and the total weight {hi}.",
        active=list(range(n)),
        markers={},
        variables={"n": n, "days": DAYS, "lo": lo, "hi": hi},
    )

    result = 0
    while lo < hi:
        mid = lo + (hi - lo) // 2
        add_step(
            "probe",
            f"Test capacity mid={mid} between lo={lo} and hi={hi}.",
            active=list(range(n)),
            markers={},
            variables={"lo": lo, "hi": hi, "mid": mid, "days": DAYS},
        )

        used_days = 1
        load = 0
        day_start = 0
        for i, weight in enumerate(weights):
            if load + weight > mid:
                previous_load = load
                used_days += 1
                load = weight
                day_start = i
                add_step(
                    "new_day",
                    f"Capacity {mid} cannot fit {weight} after load {previous_load}; open day {used_days}.",
                    active=list(range(day_start, i + 1)),
                    markers={"i": i},
                    variables={
                        "i": i,
                        "lo": lo,
                        "hi": hi,
                        "mid": mid,
                        "weight": weight,
                        "load": load,
                        "used_days": used_days,
                    },
                )
            else:
                load += weight
                add_step(
                    "fit",
                    f"Pack weight {weight} onto day {used_days}; running load is {load}.",
                    active=list(range(day_start, i + 1)),
                    markers={"i": i},
                    variables={
                        "i": i,
                        "lo": lo,
                        "hi": hi,
                        "mid": mid,
                        "weight": weight,
                        "load": load,
                        "used_days": used_days,
                    },
                )

        feasible = used_days <= DAYS
        add_step(
            "check",
            f"Packing with capacity {mid} needs {used_days} day(s), so feasible={str(feasible).lower()}.",
            active=[],
            markers={},
            variables={
                "lo": lo,
                "hi": hi,
                "mid": mid,
                "used_days": used_days,
                "days": DAYS,
                "feasible": feasible,
            },
        )
        if feasible:
            hi = mid
            add_step(
                "accept",
                f"Capacity {mid} works; tighten the upper bound to hi={hi} to look for a smaller one.",
                active=[],
                markers={},
                variables={"lo": lo, "hi": hi, "mid": mid},
            )
        else:
            lo = mid + 1
            add_step(
                "reject",
                f"Capacity {mid} fails within {DAYS} days; raise the lower bound to lo={lo}.",
                active=[],
                markers={},
                variables={"lo": lo, "hi": hi, "mid": mid},
            )

    result = lo
    add_step(
        "done",
        f"The bounds meet at {result}, the smallest capacity that ships everything on time.",
        active=[],
        markers={},
        variables={"lo": lo, "hi": hi, "result": result, "days": DAYS},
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
