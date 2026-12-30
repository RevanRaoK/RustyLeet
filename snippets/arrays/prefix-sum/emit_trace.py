#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the prefix-sum chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [2, -1, 3, 5, -4, 6]
QUERIES = [(1, 4), (0, 6), (3, 3)]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 17, "c": 31, "py": 13, "java": 30},
    "build": {"cpp": 19, "c": 33, "py": 15, "java": 32},
    "query": {"cpp": 29, "c": 49, "py": 23, "java": 39},
    "done": {"cpp": 31, "c": 52, "py": 24, "java": 41},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_VALUES)
    n = len(array)
    prefix = [0] * (n + 1)
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        markers: dict[str, int],
        aux: list[int],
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
                "aux": list(aux),
            }
        )

    add_step(
        "start",
        "Create prefix[0..n] with the empty-prefix base value prefix[0] = 0.",
        active=[],
        markers={"l": 0, "r": 0},
        aux=prefix[:1],
        variables={"n": n},
    )

    for i in range(n):
        prefix[i + 1] = prefix[i] + array[i]
        add_step(
            "build",
            (
                f"prefix[{i + 1}] = prefix[{i}] + a[{i}] = "
                f"{prefix[i]} + {array[i]} = {prefix[i + 1]}."
            ),
            active=[i],
            markers={"i": i, "k": i + 1},
            aux=prefix[: i + 2],
            variables={
                "i": i,
                "k": i + 1,
                "value": array[i],
                "prefix_value": prefix[i + 1],
            },
        )

    for l, r in QUERIES:
        result = prefix[r] - prefix[l]
        add_step(
            "query",
            (
                f"Sum of the half-open range [{l}, {r}) is "
                f"prefix[{r}] - prefix[{l}] = {prefix[r]} - {prefix[l]} = {result}."
            ),
            active=list(range(l, r)),
            markers={"l": l, "r": r},
            aux=prefix,
            variables={
                "l": l,
                "r": r,
                "prefix_l": prefix[l],
                "prefix_r": prefix[r],
                "result": result,
            },
        )

    add_step(
        "done",
        f"Prefix table complete; all {len(QUERIES)} range queries answered from it.",
        active=[],
        markers={"l": 0, "r": n},
        aux=prefix,
        variables={"n": n, "queries": len(QUERIES)},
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
