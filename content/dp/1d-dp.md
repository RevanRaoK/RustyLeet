---
title: 1D DP
volume: dp
slug: dp/1d-dp
summary: Define one-dimensional states and transitions for sequences like stairs and robberies.
est_minutes: 16
advanced: false
---

## Why 1D DP Exists

Many sequence problems look like they require exploring every subset of choices.
Climbing a staircase, skipping adjacent houses, or paying tolls along a bridge
all share the same shape: at each position you make a small local choice, and
the future depends only on a bounded window of recent positions. Dynamic
programming turns that observation into a table of best answers for prefixes.

The core move is to write down what a state means before writing a loop. For a
sequence of length `n`, a natural state is `dp[i]`: the best cost or score for
the first `i` positions. When `dp[i]` can be derived from `dp[i - 1]` and
`dp[i - 2]`, the whole problem collapses to one array and one forward pass.
That is the 1D DP pattern: one index, one meaning, a constant number of
predecessors.

In this lesson the running example is **Stair Toll**. You start on step `0` at
no cost. Each step `1..n` has a toll; reaching the top means arriving at step
`n` using jumps of length `1` or `2`. A toll of `-1` marks a blocked step.
Find the minimum total toll, or report that the top is unreachable.

## Visual: Filling the DP Row Step by Step

:::visualizer kind=array_1d title="Stair Toll DP row"
:::

The visualizer plays the trace for tolls `[4, 7, 3, 9, 2, 5]`. The bars are the
`dp` array of length `7`: index `0` holds the base cost, and each later bar is
the minimum toll to stand on that step. On the comparison step the two dashed
bars are the candidate predecessors `i - 1` and `i - 2`; the pointer badges `i`,
`prev1`, and `prev2` mark the indices being read. On the update step the new
bar becomes solid and joins the green finalized prefix tracked by the `sorted`
marker. Unfilled bars read as zero until their turn arrives.

Watch step `4` in particular. Step `4` ties the two predecessors at `7`, so
the tie rule keeps the nearer predecessor and the update adds `9` for `16`,
while step `5` jumps from the earlier, cheaper step `3` and pays only
`7 + 2 = 9`. Local greedy choices would have taken `3` at step `1` only if it
were cheaper, but the DP never guesses: it compares both predecessors every
time.

## Brute Force: Try Every Jump Sequence

Without memoization, recursively enumerate every path from step `0` to step
`n`: from position `i`, branch to `i + 1` and `i + 2`, adding the toll on
landing. Stop at blocked steps and take the minimum over all branches.

```text
reach(pos):
    if pos == n: return 0
    best = infinity
    for next in (pos + 1, pos + 2):
        if next <= n and not blocked[next]:
            best = min(best, toll[next] + reach(next))
    return best
```

Here `reach(pos)` is the cheapest toll from step `pos` to the top, charging
only the steps landed on after `pos`; `reach(0)` is the answer. This is easy to
trust because it literally lists every legal path. Its cost is also easy to
see: the recursion tree grows like the Fibonacci numbers, roughly `1.618^n`
leaves, because each call branches into the next one and two steps. For
`n = 40` that is already over 165 million calls. The brute force is also
redundant in a second way: it recomputes the same suffix optimum from the same
position over and over.

A naive iterative alternative generates all subsets of steps and checks which
ones form a valid climb. That is even worse at `O(n 2^n)` and needs extra care
to reject subsets that skip a blocked step or overshoot the top.

## Bottleneck: Overlapping Suffixes and Repeated Work

The recursive tree is large not because there are exponentially many distinct
subproblems, but because the same subproblem appears many times. The optimum
from step `i` depends only on `i`; whether you arrived from `i - 2` or `i - 1`
does not change it. The recursion graph is a line of `n + 1` nodes with at most
two outgoing edges each, and every node is revisited exponentially often.

There is a second, subtler trap: defining a state that remembers the path
history. If the state were "the best total cost given the exact list of steps
used so far," there would be `2^n` states, and the pattern would be lost. The
right state captures only what affects the future. Here that is simply the
current step index, because future tolls depend only on future landings.

So the bottleneck is duplicated work over a tiny state space. Caching one
number per position removes the duplication, and because each state reads only
the two states immediately before it, the dependency order is the index order
itself.

## Optimal: One Row, Two Predecessors

Process steps from left to right. Maintain `dp[i]` as the minimum toll to reach
step `i`, with `dp[0] = 0`. For each `i` from `1` to `n`:

- If step `i` is blocked, `dp[i]` is unreachable.
- Otherwise `dp[i]` is the toll of step `i` plus the smaller of the reachable
  values among `dp[i - 1]` and `dp[i - 2]`. Only include `dp[i - 2]` when
  `i >= 2`, and treat an unreachable predecessor as infinity. If both
  predecessors are unreachable, step `i` stays unreachable too.

The transition table for the three situations is small enough to memorize:

| Situation at step `i` | Candidates | `dp[i]` |
| --- | --- | --- |
| `i = 1`, step allowed | `dp[0]` | `dp[0] + toll[1]` |
| `i >= 2`, step allowed | `dp[i - 1]`, `dp[i - 2]` | `min(reachable candidates) + toll[i]` |
| Step blocked | none | unreachable |

Because each entry touches at most two earlier entries, every state is computed
once in `O(1)` time. The whole table takes `O(n)` time and `O(n)` memory; a
rolling pair of previous values reduces memory to `O(1)`, which is a useful
follow-up once the full table is understood.

Use a sentinel value for unreachable states and guard every addition with it.
In 64-bit code, pick an infinity comfortably above any reachable total, such as
`4_000_000_000_000_000_000`, and never add a toll to that sentinel. All four
implementations below use signed 64-bit values because a long staircase of
large tolls can exceed 32-bit range.

## Code in Four Languages

All four snippets read `n` and then `n` toll values (a `-1` means blocked) and
write either the minimum toll or `IMPOSSIBLE`. When the input is missing, they
exit quietly or with a non-zero code; the tested contract always supplies `n`
followed by its tolls.

- **C++20**: `std::vector<std::int64_t>` for both the tolls and the DP row,
  with portable headers only.
- **C17**: two `malloc` arrays sized `n + 1`, checked for allocation failure and
  freed on every return path.
- **Python 3.12+**: integer lists built from raw stdin bytes, using a module
  constant for infinity.
- **Java**: `long[]` arrays and a single `public class Solution`.

The transition is identical in each language. C++20:

```cpp
for (std::size_t i = 1; i <= n; ++i) {
    if (cost[i] == -1) {
        continue;
    }
    std::int64_t best = dp[i - 1];
    if (i >= 2 && dp[i - 2] < best) {
        best = dp[i - 2];
    }
    if (best != INF) {
        dp[i] = best + cost[i];
    }
}
```

C17:

```c
for (size_t i = 1; i <= n; ++i) {
    if (cost[i] == -1) {
        continue;
    }
    int64_t best = dp[i - 1];
    if (i >= 2 && dp[i - 2] < best) {
        best = dp[i - 2];
    }
    if (best != INF) {
        dp[i] = best + cost[i];
    }
}
```

Python 3.12+:

```python
for i in range(1, n + 1):
    if cost[i] == -1:
        continue
    best = dp[i - 1]
    if i >= 2 and dp[i - 2] < best:
        best = dp[i - 2]
    if best != INF:
        dp[i] = best + cost[i]
```

Java:

```java
for (int i = 1; i <= n; i++) {
    if (cost[i] == -1) {
        continue;
    }
    long best = dp[i - 1];
    if (i >= 2 && dp[i - 2] < best) {
        best = dp[i - 2];
    }
    if (best != INF) {
        dp[i] = best + cost[i];
    }
}
```

## Dry Run: Tolls `[4, 7, 3, 9, 2, 5]`

Initialize `dp = [0, inf, inf, inf, inf, inf, inf]`.

1. **`i = 1`.** Only predecessor `dp[0] = 0`. `dp[1] = 0 + 4 = 4`.
   Row: `[0, 4, inf, inf, inf, inf, inf]`.
2. **`i = 2`.** Compare `dp[1] = 4` with `dp[0] = 0`; take `0`.
   `dp[2] = 0 + 7 = 7`.
3. **`i = 3`.** Compare `dp[2] = 7` with `dp[1] = 4`; take `4`.
   `dp[3] = 4 + 3 = 7`.
4. **`i = 4`.** Compare `dp[3] = 7` with `dp[2] = 7`; tie, keep the first
   candidate `7`. `dp[4] = 7 + 9 = 16`.
5. **`i = 5`.** Compare `dp[4] = 16` with `dp[3] = 7`; take `7`.
   `dp[5] = 7 + 2 = 9`.
6. **`i = 6`.** Compare `dp[5] = 9` with `dp[4] = 16`; take `9`.
   `dp[6] = 9 + 5 = 14`.

The answer is `dp[6] = 14`. Tracing the chosen predecessors backward,
`dp[6]` came from `dp[5]`, which came from `dp[3]`, which came from `dp[1]`,
which came from `dp[0]`. The route is `0 -> 1 -> 3 -> 5 -> 6` with tolls
`4 + 3 + 2 + 5 = 14`. Other routes cost more: for example `0 -> 2 -> 4 -> 6`
costs `7 + 9 + 5 = 21`.

## Proof: Optimal Substructure and Induction

:::proof title="Induction on the step index"
Claim: after the loop processes index `i`, `dp[i]` equals the minimum total
toll of any legal climb from step `0` to step `i`, and it is unreachable
exactly when no such climb exists.

Base case: `i = 0`. The empty climb starts and ends at step `0` with cost `0`,
and no climb can have negative cost since every allowed toll is nonnegative.
So `dp[0] = 0` is correct.

Inductive step: assume the claim holds for every index smaller than `i`.
Consider a legal climb ending at `i >= 1`. Its previous landing must be `i - 1`
or `i - 2`, and if `i` is blocked no legal climb ends at `i`. If `i` is open,
the minimum cost of a climb ending at `i` equals `toll[i]` plus the minimum
cost of a legal climb ending at some valid predecessor. By the induction
hypothesis those predecessor costs are exactly `dp[i - 1]` and, when defined,
`dp[i - 2]`. The algorithm takes their minimum among reachable values and adds
`toll[i]` only when such a predecessor exists. That reproduces the definition
of the optimum: a reachable predecessor yields a valid climb with that cost,
and every legal climb must pass through one of those predecessors, so no
cheaper route is missed.

Termination is immediate: the loop advances `i` from `1` to `n` once. When
`dp[n]` remains at infinity, the induction says no legal climb reaches `n`, so
printing `IMPOSSIBLE` is correct. For `n = 0`, the base case already gives
`dp[0] = 0` and the output is `0`.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls in 1D DP"
- **Blocked steps.** A `-1` toll means the step cannot be landed on. Skip it
  instead of treating it as a negative cost; a negative cost could otherwise
  corrupt the minimum.
- **Unreachable arithmetic.** Never add a toll to the infinity sentinel. An
  unreachable predecessor must stay excluded, and if both predecessors are
  unreachable the current state is unreachable too.
- **Index `i = 1` has one predecessor.** Guard `i - 2` with `i >= 2`; do not
  wrap around to a negative index in C, C++, or Java.
- **Empty staircase.** `n = 0` means you are already at the top, so the answer
  is `0`, not `IMPOSSIBLE`.
- **Tie handling.** Keeping either predecessor on a tie yields the same cost.
  The snippets keep `dp[i - 1]`, which is deterministic and convenient when
  reconstructing a route later.
- **Overflow.** Sums of many large tolls can pass the 32-bit limit. Store
  costs and the DP row in 64-bit integers, and choose an infinity that no valid
  total can reach.
- **Wrong state meaning.** `dp[i]` stores the cost *including* the toll on step
  `i`. If the recurrence forgets to add `toll[i]`, or adds it twice on a tie,
  the induction no longer goes through.
:::

:::advanced
## Rolling Pair and House-Robber Variants

The full `dp` row is unnecessary when only the answer is needed. Keep two
scalars, `prev1 = dp[i - 1]` and `prev2 = dp[i - 2]`, and update them together
after computing the current value. Memory drops from `O(n)` to `O(1)`, while
time stays `O(n)`. In C, C++, and Java this also avoids allocating the second
array; in Python it avoids building `n + 1` integers. The trade-off is that
route reconstruction is no longer possible from the pair alone; if you need the
actual steps, keep the full row or store one predecessor choice per index.

The same shape solves the classic **non-adjacent sum** problem: given values
`v[1..n]`, choose a subset with no two adjacent indices maximizing the sum.
There the state is `take[i] = max sum using positions up to i`, and the
transition is `take[i] = max(take[i - 1], take[i - 2] + v[i])` with base
`take[0] = 0` and `take[1] = max(0, v[1])` when skipping positions is allowed.
Swapping `max` for `min`, adding a toll, and making blocked states explicit
produces the Stair Toll recurrence used above. Recognizing this shared
skeleton lets you transfer the proof and the edge-case checklist from one
problem to the other.
:::

## Practice

Use the **Sheet** tab and filter by the `dp/1d-dp` chapter or the `dynamic
programming` topic for problems that reduce to prefix states with a constant
number of predecessors.

- Reproduce Stair Toll from memory in all four languages and confirm the
  trace's predecessor choices on `[4, 7, 3, 9, 2, 5]`.
- Run the local test cases, paying attention to the empty staircase, blocked
  steps, zero tolls, duplicate tolls, and the large 64-bit totals.
- Rewrite the solution with the rolling pair from the advanced section and
  check that all tests still pass.
- Add a `predecessor[i]` array to reconstruct the cheapest route, then verify
  that its tolls sum to `dp[n]`.
- Solve the non-adjacent sum variant and explain in one paragraph why its proof
  is the same induction with `max` instead of `min`.
- Design a test where the greedy choice at step `1` looks cheap locally but
  leads to an expensive step later, and confirm the DP avoids that trap.
