#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the sliding-window-maximum chapter."""

import json
import sys
from pathlib import Path
from typing import Any

VALUES = [1, 3, -1, -3, 5, 3, 6, 7]
K = 3

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 21, "c": 32, "py": 11, "java": 30},
    "expire": {"cpp": 29, "c": 47, "py": 17, "java": 35},
    "pop_back": {"cpp": 32, "c": 50, "py": 19, "java": 38},
    "push": {"cpp": 35, "c": 53, "py": 21, "java": 41},
    "window": {"cpp": 37, "c": 55, "py": 24, "java": 46},
    "done": {"cpp": 41, "c": 59, "py": 25, "java": 51},
}


def emit_trace() -> dict[str, Any]:
    steps: list[dict[str, Any]] = []
    deque: list[int] = []
    maxima: list[int] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        compare: list[int] | None,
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
                "array": list(VALUES),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": list(aux) if aux is not None else None,
            }
        )

    def deque_values() -> list[int] | None:
        return [VALUES[index] for index in deque] if deque else None

    def current_markers(i: int) -> dict[str, int]:
        markers = {"i": i}
        if deque:
            markers["front"] = deque[0]
            markers["back"] = deque[-1]
        return markers

    add_step(
        "start",
        "Start with an empty deque of indices; it will hold candidates in decreasing value order.",
        active=[],
        compare=None,
        markers={},
        aux=None,
        variables={"n": len(VALUES), "k": K},
    )
    for i, value in enumerate(VALUES):
        while deque and i - deque[0] >= K:
            expired = deque.pop(0)
            add_step(
                "expire",
                f"Index {expired} is outside the window ending at {i}; drop it from the deque front.",
                active=[expired],
                compare=None,
                markers=current_markers(i),
                aux=deque_values(),
                variables={"i": i, "expired": expired},
            )
        while deque and VALUES[deque[-1]] <= value:
            back_index = deque[-1]
            add_step(
                "pop_back",
                f"Back index {back_index} has value {VALUES[back_index]} <= {value}; pop it because it can never lead this window.",
                active=[],
                compare=[back_index, i],
                markers=current_markers(i),
                aux=deque_values(),
                variables={
                    "i": i,
                    "back": back_index,
                    "back_value": VALUES[back_index],
                    "value": value,
                },
            )
            deque.pop()
        deque.append(i)
        if i + 1 >= K:
            maximum = VALUES[deque[0]]
            maxima.append(maximum)
            add_step(
                "window",
                f"Push index {i}; window ending at {i} has maximum {maximum} at deque front index {deque[0]}.",
                active=[i],
                compare=None,
                markers=current_markers(i),
                aux=deque_values(),
                variables={
                    "i": i,
                    "front": deque[0],
                    "window_max": maximum,
                    "outputs": len(maxima),
                },
            )
        else:
            add_step(
                "push",
                f"Push index {i}; the window is not full yet ({i + 1} of {K} elements).",
                active=[i],
                compare=None,
                markers=current_markers(i),
                aux=deque_values(),
                variables={"i": i, "front": deque[0], "size": len(deque)},
            )
    add_step(
        "done",
        "Every window of length 3 has been processed; maxima are 3 3 5 5 6 7.",
        active=[],
        compare=None,
        markers={},
        aux=[VALUES[index] for index in deque],
        variables={"result": "3 3 5 5 6 7", "windows": len(maxima)},
    )
    assert maxima == [3, 3, 5, 5, 6, 7]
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
