#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the string-basics chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_TEXT = "mississippi"
INPUT_CODES = [ord(ch) for ch in INPUT_TEXT]

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 17, "c": 28, "py": 11, "java": 27},
    "scan": {"cpp": 20, "c": 31, "py": 14, "java": 30},
    "emit": {"cpp": 23, "c": 34, "py": 16, "java": 33},
    "done": {"cpp": 27, "c": 47, "py": 19, "java": 37},
}


def emit_trace() -> dict[str, Any]:
    array = list(INPUT_CODES)
    n = len(array)
    steps: list[dict[str, Any]] = []
    output: list[str] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        markers: dict[str, int],
        variables: dict[str, Any],
    ) -> None:
        aux = [ord(ch) for ch in "".join(output)]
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
                "aux": aux,
            }
        )

    add_step(
        "start",
        f"Begin scanning the {n}-character string at index 0 with an empty encoded output.",
        active=[],
        markers={"i": 0},
        variables={"n": n, "length": n},
    )

    i = 0
    runs = 0
    while i < n:
        j = i + 1
        ch = chr(array[i])
        add_step(
            "scan",
            f"Start a new run at index {i}: character '{ch}' has ASCII code {array[i]}.",
            active=[i],
            markers={"i": i},
            variables={"i": i, "char": ch, "code": array[i], "run_length": 1},
        )
        while j < n and array[j] == array[i]:
            add_step(
                "scan",
                (
                    f"Index {j} also holds '{ch}' ({array[j]}), matching the run start; "
                    f"the run now contains {j - i + 1} characters."
                ),
                active=[j],
                markers={"i": i, "j": j},
                variables={
                    "i": i,
                    "j": j,
                    "char": ch,
                    "run_length": j - i + 1,
                },
            )
            j += 1
        count = j - i
        output.append(ch)
        output.append(str(count))
        runs += 1
        add_step(
            "emit",
            f"The run of '{ch}' ends at index {j - 1} with length {count}; append \"{ch}{count}\" to the output.",
            active=list(range(i, j)),
            markers={"i": j},
            variables={"run_start": i, "run_end": j - 1, "char": ch, "count": count},
        )
        i = j

    assert "".join(output) == "m1i1s2i1s2i1p2i1"
    add_step(
        "done",
        f"Scan complete: {runs} runs encoded into \"{''.join(output)}\".",
        active=[],
        markers={"i": n},
        variables={"n": n, "runs": runs, "encoded_length": len(output)},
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
