#!/usr/bin/env python3
"""Deterministically emit the Array1D growth snapshots for big-o-constraints."""

import json
import sys
from pathlib import Path
from typing import Any

SNAPSHOT_SIZES = list(range(1, 11))

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 16, "c": 15, "py": 16, "java": 24},
    "snapshot": {"cpp": 20, "c": 19, "py": 17, "java": 25},
    "done": {"cpp": 24, "c": 20, "py": 18, "java": 26},
}

LABELS = ["log", "linear", "nlogn", "quadratic"]


def floor_log2(n: int) -> int:
    lg = 0
    while n > 1:
        n >>= 1
        lg += 1
    return lg


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        counts: list[int],
        variables: dict[str, Any],
    ) -> None:
        markers = {label: index for index, label in enumerate(LABELS)}
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(counts),
                "active": [3],
                "compare": [2, 3],
                "markers": markers,
                "aux": None,
            }
        )

    add_step(
        "start",
        "Baseline at n=0: every growth function reports zero work.",
        [0, 0, 0, 0],
        {"n": 0},
    )
    for n in SNAPSHOT_SIZES:
        lg = floor_log2(n)
        counts = [lg, n, n * lg, n * n]
        add_step(
            "snapshot",
            f"At n={n}: log is {lg}, linear is {n}, n log n is {n * lg}, "
            f"and n^2 is {n * n}.",
            counts,
            {
                "n": n,
                "log": lg,
                "linear": n,
                "nlogn": n * lg,
                "quadratic": n * n,
            },
        )
    last = SNAPSHOT_SIZES[-1]
    last_lg = floor_log2(last)
    add_step(
        "done",
        f"At n={last} the quadratic bar dominates; doubling n multiplies it by 4 "
        f"while n log n only slightly more than doubles.",
        [last_lg, last, last * last_lg, last * last],
        {"n": last, "quadratic_over_linear": last},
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
