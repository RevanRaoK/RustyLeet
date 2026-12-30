#!/usr/bin/env python3
"""Deterministically emit the Array1D bit-pass trace for bit-manipulation."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_VALUES = [5, 12, 7, 9]
WIDTH = 4

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 10, "c": 16, "py": 5, "java": 20},
    "inspect": {"cpp": 20, "c": 26, "py": 13, "java": 25},
    "bit": {"cpp": 21, "c": 8, "py": 14, "java": 26},
    "done": {"cpp": 23, "c": 29, "py": 15, "java": 28},
}


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []
    counts = [0] * WIDTH
    xor_total = 0
    bit_total = 0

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
                "array": list(INPUT_VALUES),
                "active": list(active),
                "compare": None,
                "markers": dict(markers),
                "aux": list(counts),
            }
        )

    add_step(
        "start",
        "Start with four small values; aux tracks how many scanned values set each bit position.",
        active=[],
        markers={},
        variables={"n": len(INPUT_VALUES), "xor": 0, "total_bits": 0},
    )

    for index, value in enumerate(INPUT_VALUES):
        xor_total ^= value
        popped = value.bit_count()
        bit_total += popped
        binary = format(value, "04b")
        add_step(
            "inspect",
            f"Inspect value {value} (binary {binary}): popcount {popped}, "
            f"XOR so far {xor_total}, total set bits {bit_total}.",
            active=[index],
            markers={"i": index},
            variables={
                "i": index,
                "value": value,
                "binary": binary,
                "popcount": popped,
                "xor": xor_total,
                "total_bits": bit_total,
            },
        )
        for bit in range(WIDTH):
            is_set = (value >> bit) & 1
            if is_set:
                counts[bit] += 1
            add_step(
                "bit",
                f"Bit {bit} of {value} is {'1' if is_set else '0'}; bit {bit} "
                f"has now been set {counts[bit]} time(s) in scanned values.",
                active=[index],
                markers={"i": index},
                variables={
                    "i": index,
                    "bit": bit,
                    "set": bool(is_set),
                    "bit_count": counts[bit],
                },
            )

    add_step(
        "done",
        f"Final XOR is {xor_total} and the total popcount across all values is "
        f"{bit_total}; aux shows the set-bit tallies {counts}.",
        active=[],
        markers={},
        variables={
            "xor": xor_total,
            "total_bits": bit_total,
            "bit_counts": list(counts),
        },
    )
    assert xor_total == 7
    assert bit_total == 9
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
