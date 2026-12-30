#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the expression-parsing chapter."""

import json
import sys
from pathlib import Path
from typing import Any

EXPRESSION = "3+5*2-4"

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 57, "c": 67, "py": 37, "java": 52},
    "number": {"cpp": 71, "c": 81, "py": 50, "java": 68},
    "push_op": {"cpp": 101, "c": 109, "py": 71, "java": 98},
    "apply": {"cpp": 14, "c": 16, "py": 10, "java": 14},
    "done": {"cpp": 119, "c": 128, "py": 82, "java": 120},
}


def precedence(op: str) -> int:
    return 1 if op in "+-" else 2


def emit_trace() -> dict[str, Any]:
    values: list[int] = []
    ops: list[str] = []
    steps: list[dict[str, Any]] = []

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        compare: list[int] | None,
        markers: dict[str, int],
        variables: dict[str, Any],
    ) -> None:
        steps.append(
            {
                "step_index": len(steps),
                "narration": narration,
                "variables": variables,
                "line_map": dict(OP_LINES[op]),
                "array": list(values),
                "active": list(active),
                "compare": list(compare) if compare is not None else None,
                "markers": dict(markers),
                "aux": None,
            }
        )

    def reduce_once(pos: int, next_op: str) -> None:
        op = ops[-1]
        left = values[-2]
        right = values[-1]
        add_step(
            "apply",
            f"Before pushing '{next_op}', pop '{op}' with higher or equal precedence; its operands are {left} and {right}.",
            active=[],
            compare=[len(values) - 2, len(values) - 1],
            markers={"top": len(values) - 1},
            variables={"pos": pos, "op": op, "left": left, "right": right},
        )
        ops.pop()
        values.pop()
        values.pop()
        if op == "+":
            result = left + right
        elif op == "-":
            result = left - right
        elif op == "*":
            result = left * right
        else:
            assert right != 0
            result = abs(left) // abs(right)
            if (left >= 0) != (right >= 0):
                result = -result
        values.append(result)
        add_step(
            "apply",
            f"Apply {left} {op} {right} = {result}; push {result} onto the value stack.",
            active=[len(values) - 1],
            compare=None,
            markers={"top": len(values) - 1},
            variables={"pos": pos, "op": op, "result": result},
        )

    add_step(
        "start",
        "Scan the infix expression left to right with a value stack and an operator stack.",
        active=[],
        compare=None,
        markers={},
        variables={"expression": EXPRESSION, "pos": 0},
    )
    i = 0
    while i < len(EXPRESSION):
        c = EXPRESSION[i]
        if "0" <= c <= "9":
            start = i
            number = 0
            while i < len(EXPRESSION) and "0" <= EXPRESSION[i] <= "9":
                number = number * 10 + (ord(EXPRESSION[i]) - ord("0"))
                i += 1
            values.append(number)
            add_step(
                "number",
                f"Read number {number}; push it onto the value stack.",
                active=[len(values) - 1],
                compare=None,
                markers={"top": len(values) - 1},
                variables={"pos": start, "number": number},
            )
            continue
        if c in "+-*/":
            while ops and ops[-1] != "(" and precedence(ops[-1]) >= precedence(c):
                reduce_once(i, c)
            ops.append(c)
            add_step(
                "push_op",
                f"Push operator '{c}' onto the operator stack after the pending reductions.",
                active=[] if not values else [len(values) - 1],
                compare=None,
                markers={} if not values else {"top": len(values) - 1},
                variables={"pos": i, "op": c, "ops": "".join(ops)},
            )
        else:
            if c == "(":
                ops.append(c)
            elif c == ")":
                while ops and ops[-1] != "(":
                    reduce_once(i, ")")
                ops.pop()
        i += 1
    while ops:
        reduce_once(i, "end")
    add_step(
        "done",
        f"The stack holds one value, {values[0]}; that is the expression result.",
        active=[0],
        compare=None,
        markers={"top": 0},
        variables={"result": values[0]},
    )
    assert values == [9]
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
