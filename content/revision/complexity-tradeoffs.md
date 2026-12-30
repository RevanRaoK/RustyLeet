---
title: Complexity Tradeoffs
volume: revision
slug: revision/complexity-tradeoffs
summary: Compare time and space options under interview constraints and pick defensibly.
est_minutes: 12
advanced: false
---

## Why Complexity Tradeoffs Matter

Most interview problems have several correct solutions. The one you write
should follow from the constraints: how large the input can be, how much
memory is available, how many queries arrive, and whether values fit in a
fixed-width integer. Saying "this is `O(n)` so it is better" is incomplete if
the constant factor is enormous, if it uses `O(n^2)` memory, or if the input is
small enough that a simpler version is safer.

This revision chapter uses the Fibonacci recurrence as a compact laboratory for
comparing approaches. The input is one integer `n` (`0 <= n <= 92` in the
snippets that use 64-bit integers), and the output is `F(n)` with `F(0) = 0`,
`F(1) = 1`, and `F(n) = F(n - 1) + F(n - 2)`. The same three-way comparison —
naive recursion, memoized recursion, and iterative rolling state — appears in
many dynamic programming problems.

## Visual: Pruning the Recursion Tree With a Memo Table

:::visualizer kind=recursion_tree title="Memoized fib(6) recursion tree"
:::

The trace shows a memoized call of `fib(6)` over 24 steps. The tree has 11
frames: `fib(6)` calls `fib(5)` first, which calls `fib(4)`, which calls
`fib(3)`, which calls `fib(2)`; `fib(2)` calls the base cases `fib(1)` and
`fib(0)`. After `fib(2)` returns 1, `fib(3)` calls the base case `fib(1)` once
more and returns 2. From there the cache takes over: `fib(4)` asks for
`fib(2)` and reuses the stored 1, `fib(5)` asks for `fib(3)` and reuses 2, and
`fib(6)` asks for `fib(4)` and reuses 3.

In the visualizer, a cached call is still a frame so you can see the lookup,
but its exit step is labeled as a cache hit and returns without creating
children. That is the pruning effect: the naive tree would expand every
repeated subtree again. The `memo_keys` variable in the trace grows as new
values are stored; after the run it contains the computed entries `2`, `3`,
`4`, `5`, and `6`, while `0` and `1` return from the base case before touching
the table.

## Brute Force: Direct Recursion on the Recurrence

Transcribing the definition gives the simplest program:

```text
fib(n):
    if n <= 1: return n
    return fib(n - 1) + fib(n - 2)
```

It is concise and obviously correct by the definition. Its cost, however,
grows exponentially. Let `T(n)` be the number of calls made by `fib(n)`; then
`T(n) = T(n - 1) + T(n - 2) + 1`, which is proportional to the Fibonacci
number itself, roughly `φ^n` with `φ ≈ 1.618`. For `n = 40` that is over a
hundred million calls; for `n = 50` it is more than one billion. The recursion
stack uses only `O(n)` space, so space is not the problem; repeated work is.

## Bottleneck: Overlapping Subproblems Reused Across Branches

Look at what `fib(6)` computes twice: `fib(4)` is evaluated once inside
`fib(5)` and again as the second child of `fib(6)`. Inside `fib(4)`, `fib(2)`
appears twice; at deeper levels the repeats multiply. The recurrence has only
`n + 1` distinct subproblems (`fib(0)` through `fib(n)`), yet naive recursion
solves some of them an exponential number of times. This is the signature of
overlapping subproblems.

The bottleneck is therefore not the arithmetic and not the recursion depth;
it is recomputation. Any fix must remember results of subproblems after they
are solved. That immediately introduces a space tradeoff: remembering all
`n + 1` results costs `O(n)` memory, or you can keep only the last two values
if you compute bottom-up. Choosing between those options depends on how much
memory is available and whether you need the whole table for reconstruction.

## Optimal: Memoized Recursion and Its Iterative Alternatives

The snippet turns the naive recursion into top-down dynamic programming. Allocate
a memo table initialized to a sentinel such as `-1` (valid here because
Fibonacci values are nonnegative). Before recursing, check whether the entry is
already present; if so return it. Otherwise compute both children, store the
sum, and return it. Each `n > 1` is computed at most once: the first call fills
the entry, and every later call hits the table. Time becomes `O(n)` because
there are `n` states with constant work per state, and space is `O(n)` for the
table plus `O(n)` recursion depth. In Python the snippet uses a dictionary
keyed by `n`, which has the same asymptotic cost; the other languages use an
array indexed by `n`.

There are two useful reductions. Bottom-up iteration fills `dp[0..n]` from the
base cases upward with no recursion, still `O(n)` time and `O(n)` space.
Keeping only the previous two values in two variables gives `O(n)` time and
`O(1)` extra space, which is usually the best answer for a single `F(n)`
query. For extremely large `n` (far beyond 64-bit values, computed modulo a
modulus), fast doubling or matrix exponentiation reduces time to `O(log n)`.
The right choice depends on constraints:

| Approach | Time | Extra space | When it fits |
| --- | --- | --- | --- |
| Naive recursion | `O(φ^n)` | `O(n)` stack | Teaching the recurrence; tiny `n` only |
| Top-down memo | `O(n)` | `O(n)` table + stack | Recursive state is easy; sparse reachable states |
| Bottom-up table | `O(n)` | `O(n)` | Need all intermediate values or reconstruction |
| Rolling variables | `O(n)` | `O(1)` | Single final value; minimal memory |
| Fast doubling | `O(log n)` | `O(log n)` or `O(1)` | Huge `n`; modulus arithmetic |

## Code in Four Languages

The four snippets implement the memoized version with the same JSON-style
token contract: read `n`, print `F(n)` followed by a newline. All use 64-bit
storage; the C version validates `0 <= n <= 92` before touching a fixed-size
memo array.

- **C++20** (`solution.cpp`): recursive `fib` receives a
  `std::vector<std::int64_t>&` memo and uses portable headers only.
- **C17** (`solution.c`): static `int64_t memo[93]`, initialized to `-1` in
  `main` before the call.
- **Python 3.12+** (`solution.py`): annotated `dict[int, int]` memo passed
  through the recursion; arbitrary precision avoids overflow.
- **Java** (OpenJDK 17–25+): static `long[] memo` filled with `Arrays.fill`.

The memoized core is:

C++20:

```cpp
static std::int64_t fib(int n, std::vector<std::int64_t>& memo) {
    if (n <= 1) {
        return n;
    }
    if (memo[static_cast<std::size_t>(n)] != -1) {
        return memo[static_cast<std::size_t>(n)];
    }
    std::int64_t value = fib(n - 1, memo) + fib(n - 2, memo);
    memo[static_cast<std::size_t>(n)] = value;
    return value;
}
```

C17:

```c
static int64_t fib(int n) {
    if (n <= 1) {
        return (int64_t)n;
    }
    if (memo[n] != -1) {
        return memo[n];
    }
    int64_t value = fib(n - 1) + fib(n - 2);
    memo[n] = value;
    return value;
}
```

Python 3.12+:

```python
def fib(n: int, memo: dict[int, int]) -> int:
    if n <= 1:
        return n
    if n in memo:
        return memo[n]
    value = fib(n - 1, memo) + fib(n - 2, memo)
    memo[n] = value
    return value
```

Java:

```java
private static long fib(int n) {
    if (n <= 1) {
        return n;
    }
    if (memo[n] != -1) {
        return memo[n];
    }
    long value = fib(n - 1) + fib(n - 2);
    memo[n] = value;
    return value;
}
```

## Dry Run: Memoized fib(6)

Follow the call order with `memo` initially empty.

1. `fib(6)` is uncached. It calls `fib(5)` first.
2. `fib(5)` calls `fib(4)`, which calls `fib(3)`, which calls `fib(2)`.
3. `fib(2)` calls `fib(1)` (base case returns 1) and `fib(0)` (base case
   returns 0), stores `memo[2] = 1`, and returns 1.
4. `fib(3)` calls `fib(1)` (base case returns 1), adds `1 + 1 = 2`, stores
   `memo[3] = 2`, and returns 2.
5. `fib(4)` calls `fib(2)`. That call is a cache hit returning 1 without
   recursing. `fib(4)` computes `2 + 1 = 3`, stores `memo[4] = 3`, and returns 3.
6. `fib(5)` calls `fib(3)`, a cache hit returning 2. It computes `3 + 2 = 5`,
   stores `memo[5] = 5`, and returns 5.
7. `fib(6)` calls `fib(4)`, a cache hit returning 3. It computes `5 + 3 = 8`
   and returns 8. The trace has 11 frames and 24 steps, including start and
   done; its three cached frames are `fib(2)` inside `fib(4)`, `fib(3)` inside
   `fib(5)`, and `fib(4)` inside `fib(6)`.

Without memoization, the same `n = 6` would make 25 calls instead of 11 frames
and would recompute `fib(4)` and `fib(3)` completely each time. The gap widens
quickly: `fib(40)` is 102,334,155 in the memoized version's 40-odd states, while
the naive call count exceeds 300 million.

## Proof: Correctness and Linear Complexity

:::proof title="Strong induction and accounting"
Claim: for every integer `n >= 0` within the representable range, `fib(n)`
returns the exact Fibonacci value `F(n)`, and after the call the memo contains
`F(k)` for every `k` in `2..n` that was computed.

Base cases: `n = 0` and `n = 1` return `n` directly without consulting the
memo, matching `F(0) = 0` and `F(1) = 1`.

Inductive step: let `n >= 2`. If `memo[n]` is present, the cached value was
written in an earlier completed call for `n`; by the induction hypothesis that
value is `F(n)`, so returning it is correct. Otherwise the code calls
`fib(n - 1)` and `fib(n - 2)`. Both arguments are nonnegative and strictly
smaller than `n`, so by strong induction they return `F(n - 1)` and `F(n - 2)`.
Their sum is `F(n)` by the recurrence, and storing it in `memo[n]` preserves the
claim. All recursive calls terminate because arguments strictly decrease and
hit a base case.

For complexity, consider the call tree with memoization. The base cases
`0` and `1` do constant work. For `n >= 2`, the first time `n` is entered with
no cached value, it performs one or two recursive calls and writes `memo[n]`;
every later entry for the same `n` returns immediately in constant time. Hence
each of the `n + 1` states is expanded as a computed frame at most once, and
each computed state creates at most two child calls. The total number of frames
is at most `2n + 1` plus cached lookups that return immediately, and each frame
does `O(1)` work, so total time is `O(n)`. The memo uses `n + 1` entries and
recursion depth is at most `n`, giving `O(n)` space. Bottom-up rolling
variables achieve the same time with `O(1)` space by discarding values that are
no longer needed.
:::

## Edge Cases and Common Mistakes

:::callout title="Tradeoff mistakes and boundary bugs"
- **Sentinel collisions.** Using `-1` as "uncomputed" is safe for Fibonacci
  because values are nonnegative, but the same shortcut breaks if a DP state
  can legitimately equal `-1`. Use a separate seen array, a nullable value, or
  an impossible sentinel in that case.
- **Forgetting to store the result.** Checking the memo on entry but leaving
  out the assignment turns memoized recursion back into exponential work.
- **Overflow.** `F(92)` is the largest Fibonacci number fitting in a signed
  64-bit integer. Validate `n` before indexing or computing if the input can be
  larger, and use modular arithmetic for huge `n`.
- **Shared cache across runs.** A static memo filled for one input can leak
  into another test case if values or recursion depth differ. In the C and Java
  snippets, initialize the whole table in `main` before the call.
- **Index type underflow.** For `n = 0`, computing `n - 1` as an unsigned
  size would wrap; check `n <= 1` before subtracting and use signed indices or
  guard allocations so the array always has at least two slots.
- **Recursion depth limits.** Linear recursion is fine for `n <= 92`, but the
  same recurrence with `n = 10^6` in languages with small call stacks should be
  written iteratively.
- **Ignoring space in the answer.** Interviewers often ask for `O(1)` space
  after you present memoization. Keeping only `prev` and `curr` is both
  simpler and faster for a single query.
- **Claiming `O(n)` without accounting for output.** For this problem output is
  one number, so `O(n)` is accurate. For table/backtracking problems, include
  the cost of writing the result.
:::

## Practice

Filter the **Sheet** tab by `revision/complexity-tradeoffs` or by dynamic
programming topics for related problems. Use a three-column note — time, extra
space, and precondition — when comparing options.

- Implement the iterative rolling-variable Fibonacci and test that it matches
  the memoized version for `n = 0` through `50`.
- Add a naive recursive version behind a small test harness and count calls for
  `n = 5, 10, 15, 20`; plot the growth against `φ^n`.
- Generalize the memoization template to counting climb-stairs ways or minimum
  coin change, and explain which state must be included in the key.
- Compare sorting plus binary search (`O(n log n)` preprocessing, `O(log n)`
  queries) against a hash set (`O(n)` build, expected `O(1)` queries) for a
  membership problem; state which you would pick under memory limits.
- Take one sheet problem with `n = 10^5` and one with `n = 20`, and explain why
  the acceptable exponential or quadratic approaches differ between them.
