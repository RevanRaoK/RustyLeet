#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the hash-maps-sets chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_TEXT = "swiss"
INPUT_CODES = [ord(ch) for ch in INPUT_TEXT]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 17, "c": 21, "py": 10, "java": 26},
    "count": {"cpp": 19, "c": 23, "py": 12, "java": 28},
    "check": {"cpp": 22, "c": 26, "py": 14, "java": 31},
    "found": {"cpp": 23, "c": 27, "py": 15, "java": 32},
    "done": {"cpp": 27, "c": 32, "py": 17, "java": 36},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_CODES)
    n = len(array)
    counts = [0] * 26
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
                "array": list(array),
                "active": list(active),
                "compare": None,
                "markers": dict(markers),
                "aux": list(counts),
            }
        )

    add_step(
        "start",
        f"Allocate {len(counts)} frequency buckets for 'a'..'z', all zero, and prepare to scan \"{INPUT_TEXT}\".",
        active=[],
        markers={"i": 0},
        variables={"n": n, "buckets": len(counts)},
    )

    for i in range(n):
        code = array[i]
        ch = chr(code)
        bucket = code - ord("a")
        counts[bucket] += 1
        add_step(
            "count",
            f"Scan index {i}: '{ch}' (ASCII {code}) maps to bucket {bucket}; count becomes {counts[bucket]}.",
            active=[i],
            markers={"i": i},
            variables={
                "i": i,
                "char": ch,
                "code": code,
                "bucket": bucket,
                "count": counts[bucket],
            },
        )

    answer_index = -1
    for i in range(n):
        code = array[i]
        ch = chr(code)
        bucket = code - ord("a")
        count = counts[bucket]
        add_step(
            "check",
            (
                f"Second pass at index {i}: '{ch}' has count {count}, so it is the first unique character."
                if count == 1
                else f"Second pass at index {i}: '{ch}' has count {count}, not unique; keep scanning."
            ),
            active=[i],
            markers={"i": i},
            variables={"i": i, "char": ch, "bucket": bucket, "count": count},
        )
        if count == 1:
            answer_index = i
            add_step(
                "found",
                f"Return '{ch}' because it is the earliest character with frequency 1.",
                active=[i],
                markers={"i": i},
                variables={"i": i, "char": ch, "code": code, "count": count},
            )
            break

    assert answer_index == 1
    add_step(
        "done",
        f"Scan complete: the first non-repeating character is '{chr(array[answer_index])}' at index {answer_index}.",
        active=[answer_index],
        markers={"i": answer_index},
        variables={"answer_index": answer_index, "char": chr(array[answer_index])},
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
