---
title: Bitmask DP
volume: dp
slug: dp/bitmask-dp
summary: Encode small visited sets in integer masks to traverse subset state spaces.
est_minutes: 24
advanced: true
---

## Why Bitmask DP Exists

Many small decisions are naturally sets rather than positions. Which jobs have
already been assigned? Which cities have been visited? Which ingredients are
already in the subset? When `n` is small, say `n <= 20`, a subset can be
stored as a single integer: bit `i` is `1` when element `i` belongs to the set.
Then a DP table indexed by mask has `2^n` entries, and iterating over masks is
exactly iterating over every subset.

The trick is to make the mask tell you everything the future needs. In this
chapter the running example is **Assignment DP**: `n` jobs must be matched to
`n` time slots, one job per slot. The cost of assigning job `i` to slot `j` is
given in an `n` by `n` matrix, and a `-1` entry marks a forbidden pairing. We
want the minimum total cost of a complete assignment, or `IMPOSSIBLE` when no
valid assignment exists.

The mask records the set of jobs already placed. Its popcount tells us how
many slots are occupied, so the next job will always go into slot
`popcount(mask)`. No second dimension is needed, which makes this chapter a
clean example of 1D DP over a subset lattice.

## Visual: A DP Array Indexed by Subset Masks

:::visualizer kind=array_1d title="Assignment DP over 16 masks"
:::

The visualizer plays the trace for `n = 4` with this cost matrix:

```text
7 3 9 4
6 5 2 8
1 9 4 6
5 2 7 3
```

There are `2^4 = 16` masks, displayed as the 16 bars of `dp`. Each bar shows
the cheapest cost of assigning the jobs whose bits are set in that mask to the
first `popcount(mask)` slots. Unreached entries display as `-1` so the chart
stays readable; the algorithm itself stores a large infinity sentinel. The
active bar is the destination mask being considered, the dashed pair is
source and destination masks, and the pointer badges `mask` and `next` mark
their indices. The `sorted` marker tracks how many low masks have finished
serving as sources.

Watch mask `0` first: it assigns one job to slot `0` and writes four
single-bit masks. Then mask `1` (only job `0` placed) assigns a second job to
slot `1`, creating three-bit masks. Some candidates do not improve an already
discovered mask, and the narration says so; the bar keeps its cheaper value.
The final bar, mask `15`, holds `9`, achieved by assigning job `2` to slot `0`
(cost `1`), job `3` to slot `1` (cost `2`), job `1` to slot `2` (cost `2`), and
job `0` to slot `3` (cost `4`), totaling `9`.

## Brute Force: Try Every Assignment

The direct approach fills slots one by one, choosing any unused job for each
slot and recursing. That explores `n!` full assignments, plus internal
recursion nodes.

```text
search(slot, used):
    if slot == n: return 0
    best = infinity
    for job in 0..n-1:
        if job is unused and cost[job][slot] >= 0:
            best = min(best, cost[job][slot] + search(slot + 1, used + job))
    return best
```

For `n = 8`, `8! = 40320`, which is small enough to finish, but for `n = 12`
the count is nearly half a billion, and `n = 16` is far out of reach. Even for
`n = 8`, the same `(slot, used)` pair is reached by many different orders of
choosing the jobs already in `used`, so most of those recursive calls duplicate
work. As with all DP, the brute force shows us the state: `slot` is exactly
`popcount(used)`, so the used set alone determines everything.

## Bottleneck: Revisiting the Same Used-Set

There are `n!` orders, but only `2^n` used-sets. Fix a mask of already placed
jobs: the slots they occupy are the first `popcount(mask)` slots, and the cost
of having placed them is a single number, the cheapest such partial
assignment. Different orders that produce the same mask collapse into one
state. From a mask, the only legal next decisions are the unset bits, each
with a known cost from the matrix.

The remaining question is iteration order. A transition sets one unset bit, so
the destination mask is numerically greater than the source mask (setting a
bit never lowers the integer). Iterating masks from `0` up to `2^n - 1`
therefore guarantees that when we process `mask`, every transition into it has
already run. No queue or sorting is required. Skipping forbidden cells and
unreachable masks keeps the practical work below the worst-case bound.

## Optimal: Mask, Popcount, and Unset Bits

Let `dp[mask]` be the minimum cost of assigning the jobs in `mask` to the first
`popcount(mask)` slots. Initialize every entry to infinity and `dp[0] = 0`.
For each mask in increasing order, if `dp[mask]` is finite and
`slot = popcount(mask) < n`, try every job `i` whose bit is not set in `mask`:

- If `cost[i][slot] == -1`, skip that pairing.
- Otherwise form `next = mask | (1 << i)`. The candidate cost is
  `dp[mask] + cost[i][slot]`. If the candidate is smaller than `dp[next]`,
  replace `dp[next]`.

The answer is `dp[(1 << n) - 1]`, or `IMPOSSIBLE` if it remains at infinity.
Because every transition considers one of `n` jobs from one of `2^n` masks,
the time is `O(n * 2^n)` and the memory is `O(2^n)`.

| State | Why it holds | How it changes |
| --- | --- | --- |
| `mask` | Jobs in `mask` are assigned; exactly `popcount(mask)` slots are used | Set one unset bit to add a job |
| `dp[mask]` | Cheapest partial assignment producing this used-set | `min` over transitions from smaller masks |
| `next` | `mask | (1 << job)` | Chosen as source for later masks since `next > mask` |
| Answer | Full mask `(1 << n) - 1` | `dp[full]` or `IMPOSSIBLE` |

Small `n` is the key constraint: `n <= 8` in the snippets and tests, where
`2^n <= 256`, but the same pattern scales comfortably to `n <= 22` with
64-bit masks and a few million entries. Values can be large, so use signed
64-bit totals. For `n = 0` the full mask is `0` and `dp[0] = 0`, so the answer
is `0` without entering any transition. All expected outputs are deterministic
because each mask processes jobs in increasing index order and ties keep the
existing value.

## Code in Four Languages

Input is `n` followed by `n * n` integers in row-major order: row `i`, column
`j` is the cost of assigning job `i` to slot `j`, with `-1` meaning forbidden.
Output is the minimum total cost followed by a newline, or `IMPOSSIBLE`
followed by a newline.

- **C++20**: uses `std::popcount` from the portable `<bit>` header and
  `std::size_t` masks.
- **C17**: uses a small portable `popcount_size` loop instead of any compiler
  builtin, plus `malloc` buffers checked for failure.
- **Python 3.12+**: uses `int.bit_count()` and flat token parsing.
- **Java**: uses `Integer.bitCount` and `long[]` arrays in class `Solution`.

The transition in each language, C++20:

```cpp
for (std::size_t mask = 0; mask < total; ++mask) {
    if (dp[mask] == INF) {
        continue;
    }
    int slot = std::popcount(static_cast<unsigned int>(mask));
    if (slot >= n) {
        continue;
    }
    for (int job = 0; job < n; ++job) {
        if ((mask & (std::size_t{1} << job)) != 0) {
            continue;
        }
        std::int64_t c = cost[static_cast<std::size_t>(job)][static_cast<std::size_t>(slot)];
        if (c < 0) {
            continue;
        }
        std::size_t next = mask | (std::size_t{1} << job);
        std::int64_t candidate = dp[mask] + c;
        if (candidate < dp[next]) {
            dp[next] = candidate;
        }
    }
}
```

C17:

```c
for (size_t mask = 0; mask < total; ++mask) {
    if (dp[mask] == INF) {
        continue;
    }
    int slot = popcount_size(mask);
    if ((size_t)slot >= n) {
        continue;
    }
    for (size_t job = 0; job < n; ++job) {
        if ((mask & ((size_t)1u << job)) != 0) {
            continue;
        }
        int64_t c = cost[job * n + (size_t)slot];
        if (c < 0) {
            continue;
        }
        size_t next = mask | ((size_t)1u << job);
        int64_t candidate = dp[mask] + c;
        if (candidate < dp[next]) {
            dp[next] = candidate;
        }
    }
}
```

Python 3.12+:

```python
for mask in range(total):
    if dp[mask] == INF:
        continue
    slot = mask.bit_count()
    if slot >= n:
        continue
    for job in range(n):
        if mask & (1 << job):
            continue
        c = cost[job][slot]
        if c < 0:
            continue
        nxt = mask | (1 << job)
        candidate = dp[mask] + c
        if candidate < dp[nxt]:
            dp[nxt] = candidate
```

Java:

```java
for (int mask = 0; mask < total; mask++) {
    if (dp[mask] == INF) {
        continue;
    }
    int slot = Integer.bitCount(mask);
    if (slot >= n) {
        continue;
    }
    for (int job = 0; job < n; job++) {
        if ((mask & (1 << job)) != 0) {
            continue;
        }
        long c = cost[job][slot];
        if (c < 0) {
            continue;
        }
        int next = mask | (1 << job);
        long candidate = dp[mask] + c;
        if (candidate < dp[next]) {
            dp[next] = candidate;
        }
    }
}
```

## Dry Run: Four Jobs and Sixteen Masks

Use the visualizer matrix:

```text
job 0: 7 3 9 4
job 1: 6 5 2 8
job 2: 1 9 4 6
job 3: 5 2 7 3
```

Columns are slots `0, 1, 2, 3`.

1. **From mask `0` (slot 0).** Assign each job to slot 0:
   `dp[1] = 7`, `dp[2] = 6`, `dp[4] = 1`, `dp[8] = 5`.
2. **From single-bit masks (slot 1).** Mask `1` places job 0 at cost `7`, so
   it tries jobs 1, 2, 3 at slot 1 with costs `3, 9, 4`; this writes mask `3`
   = `10`, mask `5` = `16`, and mask `9` = `11`. Mask `2` places job 1 at cost
   `6` and tries job 0 at slot 1 cost `3` giving mask `3` = `9` (improving
   `10`), job 2 cost `9` giving mask `6` = `15`, and job 3 cost `2` giving
   mask `10` = `8`. Mask `4` places job 2 at cost `1` and tries job 0 cost `3`
   (mask `5` = `4`, improving `16`), job 1 cost `5` (mask `6` = `6`, improving
   `15`), and job 3 cost `2` (mask `12` = `3`). Mask `8` places job 3 at cost
   `5` and tries job 0 cost `3` (mask `9` = `8`, improving `11`), job 1 cost
   `5` (mask `10` = `10`, worse than `8`), and job 2 cost `9` (mask `12` =
   `14`, worse than `3`).
3. **Two-bit masks (slot 2).** Continuing the same rule, the cheapest partial
   assignments keep improving larger masks. For example, mask `5` (jobs 0 and
   2 placed, cost `4`) adds job 3 at slot 2 for `7` to produce mask `13` =
   `11`, and mask `12` (jobs 2 and 3 placed, cost `3`) adds job 1 at slot 2
   for `2` to produce mask `14` = `5`.
4. **Three-bit masks (slot 3).** From mask `14` (jobs 1, 2, 3 placed, cost
   `5`), the only unset job is job 0 at slot 3 with cost `4`, giving mask `15`
   = `9`. The other three predecessors also reach mask `15`: mask `13` (cost
   `11`) adds job 1 at slot 3 for `8` to get `19`; mask `11` (cost `10`) adds
   job 2 at slot 3 for `6` to get `16`; and mask `7` (cost `6`) adds job 3 at
   slot 3 for `3` to get `9`. The minimum stays `9`, tied between the routes
   through masks `14` and `7`.

The final answer is `dp[15] = 9`, realized by job 2 at slot 0 (`1`), job 3 at
slot 1 (`2`), job 1 at slot 2 (`2`), and job 0 at slot 3 (`4`).

## Proof: Correctness by Induction on Mask Popcount

:::proof title="Induction on the number of assigned jobs"
Claim: for every mask in `0..2^n - 1`, when the main loop finishes processing
all masks smaller than `mask`, `dp[mask]` equals the minimum total cost of
assigning exactly the jobs whose bits are set in `mask` to the first
`popcount(mask)` slots using only allowed pairings, or it is infinity when no
such assignment exists.

Base case: mask `0` has no jobs assigned to zero slots, with cost `0`. Every
other mask starts at infinity. Before any transitions run, this is correct for
mask `0`; other masks are later updated by predecessors.

Inductive step: fix a nonempty mask `m` with `k = popcount(m)`. Consider any
valid assignment of the jobs in `m` to slots `0..k-1`. Look at the job placed
in slot `k-1`, say job `j`. Removing that job yields a valid assignment of the
jobs in `m' = m without bit j` to the first `k - 1` slots. Because `m' < m`,
the induction hypothesis says `dp[m']` is at most the cost of that partial
assignment. When the loop processed `m'`, slot `k - 1` was the next slot, and
job `j` was unset in `m'`, allowed at the matrix cell, so the transition
`m' -> m` considered exactly that cost plus the pairing cost and updated
`dp[m]` with the minimum. Thus `dp[m]` is no larger than the cheapest valid
assignment. Conversely, every transition that writes `dp[m]` extends a valid
partial assignment for some smaller mask by an allowed pairing, producing a
valid assignment for `m`, so `dp[m]` is never smaller than the true optimum.
This proves equality; unreachable masks remain at infinity because no allowed
transition ever writes them.

Every transition sets one bit so it increases the numeric mask value; the
ascending loop order therefore processes all predecessors before their
dependents. The full mask `(1 << n) - 1` requires all jobs assigned, so the
answer is `dp[full]`, and infinity correctly maps to `IMPOSSIBLE`. For `n = 0`
the full mask is `0`, already equal to `0`, and the loop performs no
transitions.
:::

## Edge Cases and Common Mistakes

:::callout title="Bitmask DP pitfalls"
- **Forgetting to check forbidden pairings.** A matrix entry of `-1` must be
  skipped; treating it as a negative cost would make invalid assignments look
  artificially cheap.
- **Skipping the unreachable guard.** Only extend masks with a finite
  `dp[mask]`. Adding a cost to the infinity sentinel can overflow or produce a
  bogus finite-looking value.
- **Bit-shift width.** In C and C++, `1 << job` is an `int`; for larger `n`
  shift a wide unsigned value instead, such as `(size_t)1u << job`. Java's
  `int` masks are fine up to `n <= 30`; use `long` masks beyond that.
- **Wrong slot index.** The next slot is `popcount(mask)`, not the job index
  and not the mask value. Recomputing it from the mask avoids keeping a second
  inconsistent state variable.
- **Zero jobs.** `n = 0` should output `0`. Allocate a table of size `1` for
  the empty mask and make sure loops do not index the cost matrix.
- **All pairings blocked.** If a row or column is entirely `-1`, the full mask
  may remain infinite; print `IMPOSSIBLE` instead of a huge sentinel.
- **Duplicate entries and ties.** Equal costs are common; updating only on a
  strict improvement keeps the trace deterministic and avoids churn.
- **Masks are not permutations.** The mask alone is enough here because the
  relative order of previously placed jobs does not matter for the cost. In
  path problems that need to know the last visited city, the mask alone is not
  enough; see the advanced section.
- **Large costs.** Entries around `10^12` summed over several jobs exceed
  32-bit range, so DP values must be 64-bit.
:::

:::advanced
## Held-Karp TSP and Other Mask-State Extensions

The assignment DP fits `dp[mask]` in one number because the next slot depends
only on how many jobs are in the mask, not on which job was placed last. Many
mask problems need one extra piece of history. The classic example is the
**Travelling Salesman Problem** on a complete directed graph: start at city
`0`, visit every city exactly once, and return to `0` with minimum total edge
cost. Knowing only the set of visited cities is insufficient, because the
cost to continue depends on the current city.

Use the state `held[mask][last]`, the cheapest path that starts at `0`, visits
exactly the cities in `mask`, and ends at `last`. Initialize
`held[1 << 0][0] = 0`. For each mask and each `last` in `mask`, try every city
`nxt` not in `mask` using edge cost `w[last][nxt]` and relax
`held[mask | (1 << nxt)][nxt]`. The final answer takes the minimum over
`held[full][last] + w[last][0]`. The table has `2^n * n` entries and each
transition scans `n` cities, giving `O(n^2 * 2^n)` time and `O(n * 2^n)`
memory. For `n <= 15` that is practical; beyond that, meet-in-the-middle or
branch-and-bound variants become necessary.

A useful refinement is iterating masks by popcount or only storing states
whose `last` bit is set. Skipping entries where `last` is not in `mask` reduces
the stored states to `n * 2^(n-1)`. Another common mask pattern is the
subset-sum or partition DP: `dp[mask]` records whether `mask` can be formed or
the best partition cost, and transitions either add an element or split the
mask into two submasks. Submask enumeration `for (sub = mask; sub; sub = (sub
- 1) & mask)` visits all `2^popcount(mask)` submasks and totals `3^n` pairs
across all masks, which is still feasible for small `n` around 15 to 18.

Finally, mask DP is not limited to optimization. Counting Hamiltonian paths,
counting perfect matchings, counting topological orders of a subset
constraint system, and computing reachability in subset automata all follow
the same loop over masks with transitions on unset bits. The discipline is
always the same: define the mask, state what extra information (if any) the
transition needs, pick an iteration order that respects the subset relation,
and check the width of the mask type before trusting the code.
:::

## Practice

Open the **Sheet** tab and filter by the `dp/bitmask-dp` chapter for subset
state problems. These exercises build fluency with the pattern.

- Implement Assignment DP in all four languages and run the local tests,
  including zero jobs, a single blocked job, an entirely blocked row, duplicate
  costs, large 64-bit costs, and the deterministic four-job trace matrix.
- Add parent reconstruction to the assignment DP by storing, for each mask,
  which job was added last. Walk backward from the full mask to `0` and print a
  minimum-cost pairing; verify its cost against `dp[full]`.
- Implement Held-Karp on a small complete graph of `n <= 8` cities. Compare its
  answer with brute-force permutation enumeration for `n <= 6` to gain
  confidence in both.
- Solve the counting variant: count the number of perfect matchings in a
  bipartite graph whose allowed edges are given by a boolean matrix. Use masks
  for the left side and popcount for the slot index.
- Test the forbidden-cell behavior by making one row all `-1` and one column
  all `-1`; both should yield `IMPOSSIBLE`, while a single missing edge should
  fall back to a higher-cost valid assignment.
- Explain why the assignment DP needs only `2^n` states while Held-Karp needs
  `2^n * n`, and identify what extra piece of history forces the extra factor.
