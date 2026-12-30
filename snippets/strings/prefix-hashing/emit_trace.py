#!/usr/bin/env python3
"""Deterministically emit the Array1D trace for the prefix-hashing chapter."""

import json
import sys
from pathlib import Path
from typing import Any

INPUT_TEXT = "abacaba"
QUERIES = [(0, 3, 4, 7), (0, 4, 1, 4)]
MOD1 = 1000000007
MOD2 = 1000000009
BASE = 131

# 1-based source line numbers for each traced operation, per language.
OP_LINES: dict[str, dict[str, int]] = {
    "start": {"cpp": 32, "c": 48, "py": 25, "java": 39},
    "build": {"cpp": 36, "c": 54, "py": 31, "java": 47},
    "length": {"cpp": 50, "c": 81, "py": 46, "java": 61},
    "hash": {"cpp": 58, "c": 86, "py": 53, "java": 69},
    "result": {"cpp": 67, "c": 96, "py": 59, "java": 78},
    "done": {"cpp": 69, "c": 103, "py": 60, "java": 80},
}


def emit_trace() -> dict[str, Any]:
    array = [ord(ch) for ch in INPUT_TEXT]
    n = len(array)
    h1 = [0] * (n + 1)
    h2 = [0] * (n + 1)
    p1 = [1] * (n + 1)
    p2 = [1] * (n + 1)
    steps: list[dict[str, Any]] = []

    def sub_hash(h: list[int], p: list[int], l: int, r: int, mod: int) -> int:
        value = (h[r] - (h[l] * p[r - l]) % mod) % mod
        if value < 0:
            value += mod
        return value

    def add_step(
        op: str,
        narration: str,
        *,
        active: list[int],
        markers: dict[str, int],
        variables: dict[str, Any],
        aux_len: int,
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
                "aux": list(h1[:aux_len]),
            }
        )

    add_step(
        "start",
        f"Allocate prefix-hash and power arrays of length {n + 1} for \"{INPUT_TEXT}\" with moduli {MOD1} and {MOD2}.",
        active=[],
        markers={"i": 0},
        variables={"n": n, "base": BASE, "mod1": MOD1, "mod2": MOD2},
        aux_len=1,
    )

    for i in range(n):
        ch = chr(array[i])
        code = array[i] - ord("a") + 1
        h1[i + 1] = (h1[i] * BASE + code) % MOD1
        h2[i + 1] = (h2[i] * BASE + code) % MOD2
        p1[i + 1] = (p1[i] * BASE) % MOD1
        p2[i + 1] = (p2[i] * BASE) % MOD2
        add_step(
            "build",
            (
                f"Append '{ch}' with code {code}: h1[{i + 1}] = ({h1[i]} * {BASE} + {code}) mod {MOD1} "
                f"= {h1[i + 1]}; h2[{i + 1}] = {h2[i + 1]}."
            ),
            active=[i],
            markers={"i": i},
            variables={
                "i": i,
                "char": ch,
                "code": code,
                "h1": h1[i + 1],
                "h2": h2[i + 1],
                "p1": p1[i + 1],
                "p2": p2[i + 1],
            },
            aux_len=i + 2,
        )

    for l1, r1, l2, r2 in QUERIES:
        len1 = r1 - l1
        len2 = r2 - l2
        union_active = sorted(set(range(l1, r1)) | set(range(l2, r2)))
        markers = {"l1": l1, "r1": r1, "l2": l2, "r2": r2}
        if len1 != len2:
            add_step(
                "length",
                (
                    f"Compare [{l1}, {r1}) with [{l2}, {r2}): lengths {len1} and {len2} differ, "
                    "so the substrings cannot be equal."
                ),
                active=union_active,
                markers=markers,
                variables={"l1": l1, "r1": r1, "l2": l2, "r2": r2, "len1": len1, "len2": len2},
                aux_len=n + 1,
            )
            add_step(
                "result",
                f"Different lengths force output 0 for [{l1}, {r1}) vs [{l2}, {r2}).",
                active=union_active,
                markers=markers,
                variables={"output": 0, "verified": False},
                aux_len=n + 1,
            )
            continue

        a1 = sub_hash(h1, p1, l1, r1, MOD1)
        b1 = sub_hash(h1, p1, l2, r2, MOD1)
        a2 = sub_hash(h2, p2, l1, r1, MOD2)
        b2 = sub_hash(h2, p2, l2, r2, MOD2)
        add_step(
            "hash",
            (
                f"Compare length-{len1} substrings [{l1}, {r1}) and [{l2}, {r2}): "
                f"hash1 {a1} vs {b1}; hash2 {a2} vs {b2}."
            ),
            active=union_active,
            markers=markers,
            variables={
                "l1": l1,
                "r1": r1,
                "l2": l2,
                "r2": r2,
                "len": len1,
                "h1_left": a1,
                "h1_right": b1,
                "h2_left": a2,
                "h2_right": b2,
            },
            aux_len=n + 1,
        )
        if a1 == b1 and a2 == b2:
            text1 = INPUT_TEXT[l1:r1]
            text2 = INPUT_TEXT[l2:r2]
            verified = all(INPUT_TEXT[l1 + t] == INPUT_TEXT[l2 + t] for t in range(len1))
            add_step(
                "result",
                (
                    f"Both hashes match; direct character verification confirms '{text1}' == '{text2}', "
                    f"so output {1 if verified else 0}."
                ),
                active=union_active,
                markers=markers,
                variables={"output": 1 if verified else 0, "verified": verified},
                aux_len=n + 1,
            )
        else:
            add_step(
                "result",
                "The double hashes differ, so the substrings differ and the output is 0 without direct verification.",
                active=union_active,
                markers=markers,
                variables={"output": 0, "verified": False},
                aux_len=n + 1,
            )

    add_step(
        "done",
        f"Preprocessing and all {len(QUERIES)} queries complete; the prefix hashes answered each comparison.",
        active=[],
        markers={"i": n},
        variables={"n": n, "queries": len(QUERIES)},
        aux_len=n + 1,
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
