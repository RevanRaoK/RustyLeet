#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "Usage: scripts/verify_chapter.sh <vol>/<slug>" >&2
  exit 2
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_ROOT"

slug="$1"
dir="snippets/$slug"
tests="$dir/tests.json"

if [ ! -d "$dir" ]; then
  echo "verify_chapter: snippet directory not found: $dir" >&2
  exit 1
fi

cargo run -q -p dsa-content --bin dsa-validate -- chapter "$slug"

if ! command -v python3 >/dev/null 2>&1; then
  echo "verify_chapter: python3 is required" >&2
  exit 1
fi

if [ -f "$dir/emit_trace.py" ]; then
  if ! python3 "$dir/emit_trace.py" --check "$dir/trace.json"; then
    echo "verify_chapter: trace check failed for $slug" >&2
    exit 1
  fi
fi

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/rustyleet-verify-XXXXXX")"
cleanup() {
  rm -rf "$TMP_DIR"
}
trap cleanup EXIT

run_cases() {
  local label="$1"
  local tests_file="$2"
  shift 2
  python3 - "$tests_file" "$label" "$@" <<'PY'
import json
import subprocess
import sys

tests_path = sys.argv[1]
label = sys.argv[2]
cmd = sys.argv[3:]
with open(tests_path, encoding="utf-8") as handle:
    data = json.load(handle)
for case in data["cases"]:
    name = case["name"]
    expected = case["expected_stdout"].encode("utf-8")
    payload = case["stdin"].encode("utf-8")
    try:
        proc = subprocess.run(
            cmd,
            input=payload,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=2,
        )
    except subprocess.TimeoutExpired:
        print(f"FAIL {label} {name}: timed out after 2s", file=sys.stderr)
        raise SystemExit(1)
    except OSError as err:
        print(f"FAIL {label} {name}: could not run {cmd[0]}: {err}", file=sys.stderr)
        raise SystemExit(1)
    if proc.returncode != 0:
        print(
            f"FAIL {label} {name}: exit code {proc.returncode}",
            file=sys.stderr,
        )
        print(f"  stderr: {proc.stderr!r}", file=sys.stderr)
        raise SystemExit(1)
    if proc.stdout != expected:
        print(f"FAIL {label} {name}: stdout mismatch", file=sys.stderr)
        print(f"  expected: {expected!r}", file=sys.stderr)
        print(f"  actual:   {proc.stdout!r}", file=sys.stderr)
        if proc.stderr:
            print(f"  stderr: {proc.stderr!r}", file=sys.stderr)
        raise SystemExit(1)
    print(f"PASS {label} {name}")
PY
}

cpp_found=0
for cc in g++ clang++; do
  if ! command -v "$cc" >/dev/null 2>&1; then
    echo "verify_chapter: skipping C++ compiler $cc (not installed)" >&2
    continue
  fi
  cpp_found=1

  cpp_bin="$TMP_DIR/cpp-$cc"
  if ! "$cc" -std=c++20 -O2 -Wall -Wextra -o "$cpp_bin" "$dir/solution.cpp"; then
    echo "verify_chapter: C++20 compile failed for $slug with $cc" >&2
    exit 1
  fi
  run_cases "cpp-$cc" "$tests" "$cpp_bin"

  cpp_san="$TMP_DIR/cpp-san-$cc"
  if ! "$cc" -std=c++20 -O1 -g -fsanitize=address,undefined \
    -fno-omit-frame-pointer -Wall -Wextra -o "$cpp_san" "$dir/solution.cpp"; then
    echo "verify_chapter: C++ sanitizer compile failed for $slug with $cc (ASan/UBSan runtime required)" >&2
    exit 1
  fi
  export ASAN_OPTIONS="detect_leaks=0:abort_on_error=1"
  export UBSAN_OPTIONS="halt_on_error=1"
  run_cases "cpp-san-$cc" "$tests" "$cpp_san"
  unset ASAN_OPTIONS UBSAN_OPTIONS
done
if [ "$cpp_found" -eq 0 ]; then
  echo "verify_chapter: no C++20 compiler found (tried g++, clang++)" >&2
  exit 1
fi

c_found=0
for cc in gcc clang; do
  if ! command -v "$cc" >/dev/null 2>&1; then
    echo "verify_chapter: skipping C compiler $cc (not installed)" >&2
    continue
  fi
  c_found=1

  c_bin="$TMP_DIR/c-$cc"
  if ! "$cc" -std=c17 -O2 -Wall -Wextra -o "$c_bin" "$dir/solution.c"; then
    echo "verify_chapter: C17 compile failed for $slug with $cc" >&2
    exit 1
  fi
  run_cases "c-$cc" "$tests" "$c_bin"

  c_san="$TMP_DIR/c-san-$cc"
  if ! "$cc" -std=c17 -O1 -g -fsanitize=address,undefined \
    -fno-omit-frame-pointer -Wall -Wextra -o "$c_san" "$dir/solution.c"; then
    echo "verify_chapter: C sanitizer compile failed for $slug with $cc (ASan/UBSan runtime required)" >&2
    exit 1
  fi
  export ASAN_OPTIONS="detect_leaks=0:abort_on_error=1"
  export UBSAN_OPTIONS="halt_on_error=1"
  run_cases "c-san-$cc" "$tests" "$c_san"
  unset ASAN_OPTIONS UBSAN_OPTIONS
done
if [ "$c_found" -eq 0 ]; then
  echo "verify_chapter: no C compiler found (tried gcc, clang)" >&2
  exit 1
fi

mkdir -p "$TMP_DIR/pycache"
if ! PYTHONPYCACHEPREFIX="$TMP_DIR/pycache" python3 -m py_compile "$dir/solution.py"; then
  echo "verify_chapter: Python compile failed for $slug" >&2
  exit 1
fi
run_cases "python" "$tests" python3 -I "$dir/solution.py"

if ! command -v javac >/dev/null 2>&1 || ! command -v java >/dev/null 2>&1; then
  echo "verify_chapter: javac and java are required" >&2
  exit 1
fi
mkdir -p "$TMP_DIR/java"
if ! javac -encoding UTF-8 -d "$TMP_DIR/java" "$dir/Solution.java"; then
  echo "verify_chapter: Java compile failed for $slug" >&2
  exit 1
fi
run_cases "java" "$tests" java -cp "$TMP_DIR/java" Solution

echo "verify_chapter: PASS $slug"
