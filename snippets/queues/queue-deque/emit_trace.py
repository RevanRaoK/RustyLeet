#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the queue-deque chapter."""

import json
import sys
from pathlib import Path
from typing import Any

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 15, "c": 18, "py": 12, "java": 23},
    "push_front": {"cpp": 24, "c": 32, "py": 22, "java": 31},
    "push_back": {"cpp": 30, "c": 41, "py": 28, "java": 36},
    "pop_front": {"cpp": 36, "c": 47, "py": 34, "java": 42},
    "pop_back": {"cpp": 46, "c": 56, "py": 42, "java": 51},
    "front": {"cpp": 52, "c": 62, "py": 47, "java": 57},
    "back": {"cpp": 58, "c": 68, "py": 52, "java": 63},
    "size": {"cpp": 61, "c": 71, "py": 54, "java": 66},
    "done": {"cpp": 64, "c": 74, "py": 55, "java": 69},
}

# Fixed command script mirroring the chapter's dry run.
SCRIPT: list[tuple[str, int | None]] = [
    ("push_back", 2),
    ("push_front", 1),
    ("push_back", 3),
    ("pop_front", None),
    ("push_back", 4),
    ("back", None),
    ("pop_back", None),
    ("front", None),
]


def emit_trace() -> dict[str, Any]:
    deque: list[int] = []
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        variables: dict[str, Any],
    ) -> None:
        markers: dict[str, int] = {}
        if deque:
            markers["front"] = 0
            markers["back"] = len(deque) - 1
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(deque),
                "active": list(active),
                "compare": None,
                "markers": markers,
                "aux": None,
            }
        )

    add_step(
        "start",
        "Start with an empty deque; front and back are both undefined.",
        active=[],
        variables={"size": 0},
    )
    for op, value in SCRIPT:
        if op == "push_back":
            assert value is not None
            deque.append(value)
            add_step(
                "push_back",
                f"push_back {value}: append {value} at the right end in O(1).",
                active=[len(deque) - 1],
                variables={"op": "push_back", "value": value, "size": len(deque)},
            )
        elif op == "push_front":
            assert value is not None
            deque.insert(0, value)
            add_step(
                "push_front",
                f"push_front {value}: prepend {value} at the left end in O(1).",
                active=[0],
                variables={"op": "push_front", "value": value, "size": len(deque)},
            )
        elif op == "pop_front":
            removed = deque.pop(0)
            add_step(
                "pop_front",
                f"pop_front removes {removed}; the next element becomes the new front.",
                active=[0] if deque else [],
                variables={"op": "pop_front", "removed": removed, "size": len(deque)},
            )
        elif op == "pop_back":
            removed = deque.pop()
            add_step(
                "pop_back",
                f"pop_back removes {removed} from the right end in O(1).",
                active=[len(deque) - 1] if deque else [],
                variables={"op": "pop_back", "removed": removed, "size": len(deque)},
            )
        elif op == "back":
            add_step(
                "back",
                f"back peeks at {deque[-1]} without removing it.",
                active=[len(deque) - 1],
                variables={"op": "back", "result": deque[-1], "size": len(deque)},
            )
        elif op == "front":
            add_step(
                "front",
                f"front peeks at {deque[0]} without removing it.",
                active=[0],
                variables={"op": "front", "result": deque[0], "size": len(deque)},
            )
    add_step(
        "done",
        "The final deque reads 2 3 from front to back.",
        active=[],
        variables={"size": len(deque), "result": "2 3"},
    )
    assert deque == [2, 3]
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
