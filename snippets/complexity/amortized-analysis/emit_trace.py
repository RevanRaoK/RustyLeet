#!/usr/bin/env python3
"""Deterministically emit the Array1D dynamic-array growth trace."""

import json
import sys
from pathlib import Path
from typing import Any

PUSH_COUNT = 8

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 8, "c": 7, "py": 5, "java": 14},
    "grow": {"cpp": 18, "c": 17, "py": 15, "java": 22},
    "push": {"cpp": 26, "c": 25, "py": 21, "java": 30},
    "done": {"cpp": 28, "c": 27, "py": 22, "java": 32},
}


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []
    capacity = 0
    size = 0
    copies = 0
    history: list[int] = []

    def snapshot(filled: int, cap: int) -> list[int]:
        return [index + 1 if index < filled else 0 for index in range(cap)]

    def add_step(
        op: str,
        narration: str,
        array: list[int],
        *,
        active: list[int],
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
                "compare": None,
                "markers": dict(markers),
                "aux": list(aux) if aux is not None else None,
            }
        )

    add_step(
        "start",
        f"Start with an empty dynamic array and plan {PUSH_COUNT} pushes using capacity doubling.",
        [],
        active=[],
        markers={},
        aux=None,
        variables={"pushes": PUSH_COUNT, "capacity": 0, "size": 0, "copies": 0},
    )

    for value in range(1, PUSH_COUNT + 1):
        if size == capacity:
            old_capacity = capacity
            copied = 0
            if capacity == 0:
                capacity = 1
            else:
                copied = size
                copies += size
                capacity *= 2
            if copied > 0:
                history.append(copied)
            active = [size - 1] if size > 0 else []
            markers = {"cap": capacity - 1}
            if size > 0:
                markers["i"] = size - 1
            add_step(
                "grow",
                f"Resize from {old_capacity} to {capacity}; copy {copied} live "
                f"element(s), bringing total copies to {copies}.",
                snapshot(size, capacity),
                active=active,
                markers=markers,
                aux=list(history) if history else None,
                variables={
                    "old_capacity": old_capacity,
                    "capacity": capacity,
                    "size": size,
                    "copied": copied,
                    "copies": copies,
                },
            )
        size += 1
        markers = {"i": size - 1, "cap": capacity - 1}
        add_step(
            "push",
            f"Push value {value} into slot {size - 1}; size is now {size} and "
            f"capacity is {capacity}.",
            snapshot(size, capacity),
            active=[size - 1],
            markers=markers,
            aux=list(history) if history else None,
            variables={
                "value": value,
                "size": size,
                "capacity": capacity,
                "copies": copies,
            },
        )

    add_step(
        "done",
        f"{PUSH_COUNT} pushes caused only {copies} element copies in total, "
        f"well under one copy per push on average.",
        snapshot(size, capacity),
        active=[],
        markers={"i": size - 1, "cap": capacity - 1},
        aux=list(history),
        variables={
            "pushes": PUSH_COUNT,
            "capacity": capacity,
            "size": size,
            "copies": copies,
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
