---
title: Prefix Sum
volume: arrays
slug: arrays/prefix-sum
summary: Precompute cumulative totals so range sums and counts answer in constant time.
est_minutes: 14
advanced: false
---

## Why Prefix Sum Exists

A huge share of array questions are really the same question: what is the
combined total of a contiguous slice `[l, r)`? Reporting a monthly total,
measuring rainfall between two days, or checking whether a subarray balances
to zero all reduce to a range aggregate. With only the raw array, every query
must walk the slice from scratch.

Prefix sums flip that trade-off. Spend one linear pass building a second array
of running totals, then answer each range query with one subtraction. The
preprocessing is `O(n)`, every query is `O(1)`, and the whole structure is a
dozen lines of code. That exchange — pay once up front, answer forever in
constant time — is the first real algorithmic pattern in this volume.

The same idea generalizes to counts (`prefix_count`), products, XORs, and 2D
grids. The central condition is that the operation must be **invertible** so a
range can be recovered by subtracting two prefixes; sums and XORs qualify,
while maximum does not. This lesson sticks to sums and 64-bit totals so the
proof stays tight.

## Visual: Building Prefix Totals

:::visualizer kind=array_1d title="Prefix sums and range queries"
:::

The trace uses the array `[2, -1, 3, 5, -4, 6]` with three queries:
`[1, 4)`, `[0, 6)`, and `[3, 3)`. The upper row is the original array. The
lower `aux` strip is the prefix table `prefix[0..n]`, which always begins with
`prefix[0] = 0`; after step `k` it holds `prefix[0..k]`. During construction
the active badge sits on the source element `i`, and the new entry sits at
index `k = i + 1`. During a query the active cells highlight the queried slice,
and the pointer badges `l` and `r` mark the two prefix entries being
subtracted.

Follow the first query `sum(1..4)`. The active cells are indices 1, 2, and 3.
Their total is `-1 + 3 + 5 = 7`. The prefix table reads `prefix[1] = 2` and
`prefix[4] = 9`, and `9 - 2 = 7` without touching the array cells again. The
empty query `[3, 3)` highlights no cells and gives `prefix[3] - prefix[3] = 0`,
which verifies an important boundary case.

## Brute Force: Scan Every Query

The direct solution copies the query contract literally:

```text
for each query (l, r):
    total = 0
    for i from l to r - 1:
        total += a[i]
    print total
```

For a single query on an array of length `n`, this is optimal at `O(r - l)`
time. For `q` queries it is `O(q * n)` in the worst case. With `n = 200,000`
and `q = 200,000`, that is forty billion additions — far beyond a typical time
budget. The repeated work is obvious: query `[0, n)` adds every element, query
`[1, n)` adds almost the same elements again, and query `[0, n - 1)` repeats
the effort a third time.

## Bottleneck: Re-reading Shared Prefixes

Each element of the array contributes to many overlapping queries. The raw
scan rewrites partial sums over and over instead of remembering them. What if
we stored `prefix[k] = a[0] + a[1] + ... + a[k - 1]`? Then the total of
`a[l..r)` is the sum of the first `r` elements minus the sum of the first `l`
elements:

```text
sum(l, r) = prefix[r] - prefix[l]
```

Every query becomes a single subtraction, independent of how wide the range
is. The only cost is one array of length `n + 1` and one pass to fill it.
There is no hidden catch except integer width: sums of large values can exceed
32 bits, so the implementation uses 64-bit integers in every language,
including Java's `long` and Python's unbounded `int`.

## Optimal: One Pass to Build, One Subtraction per Query

Define `prefix` with `n + 1` entries and fix the convention `prefix[0] = 0`.
For `i` from `0` to `n - 1`:

```text
prefix[i + 1] = prefix[i] + a[i]
```

Each entry depends only on the previous entry and the next array value, so a
single left-to-right loop fills the table. Query `[l, r)` (with
`0 <= l <= r <= n`) returns `prefix[r] - prefix[l]`.

- **Time:** `O(n)` preprocessing and `O(1)` per query, so `O(n + q)` overall.
- **Space:** `O(n)` for the prefix table.
- **Edge cases:** Empty ranges have `l == r` and return zero automatically.
  The empty array has `prefix = [0]` only. Negative values work because
  subtraction is exact for signed integers.

A useful variation stores counts instead of sums: replace `+ a[i]` with
`+ 1` when a property holds, then `prefix[r] - prefix[l]` counts matching
positions in `[l, r)`. The same table answers "how many elements fall in this
range" in constant time.

## Code in Four Languages

The stdin contract is token-based. First comes `n`, then `n` integers, then `q`,
then `q` pairs `l r` describing half-open ranges `[l, r)`. Output is one sum
per line in query order. All arithmetic uses 64-bit integers (or Python's
unbounded integer), so totals beyond 32 bits stay exact.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` for both the input
  and the prefix table, with portable headers.
- **C17** (`solution.c`): `malloc` for `a` and `prefix`, explicit `free` on
  every exit path, and `SCNd64`/`PRId64` format macros.
- **Python 3.12+** (`solution.py`): annotated lists, buffered token parsing and
  a single joined output string.
- **Java** (`Solution.java`): `long[]` storage inside a single `public class
  Solution` with buffered tokenized input.

The two core loops:

C++20:

```cpp
std::vector<std::int64_t> prefix(n + 1, 0);
for (std::size_t i = 0; i < n; ++i) {
    prefix[i + 1] = prefix[i] + a[i];
}
std::cout << prefix[r] - prefix[l] << '\n';
```

C17:

```c
prefix[0] = 0;
for (size_t i = 0; i < n; ++i) {
    prefix[i + 1] = prefix[i] + a[i];
}
printf("%" PRId64 "\n", prefix[r] - prefix[l]);
```

Python 3.12+:

```python
prefix = [0] * (n + 1)
for i in range(n):
    prefix[i + 1] = prefix[i] + values[i]
out.append(str(prefix[r] - prefix[l]))
```

Java:

```java
long[] prefix = new long[n + 1];
for (int i = 0; i < n; i++) {
    prefix[i + 1] = prefix[i] + a[i];
}
out.append(prefix[r] - prefix[l]).append('\n');
```

## Dry Run: Six Prefix Entries and Three Queries

Take `a = [2, -1, 3, 5, -4, 6]`. Start with `prefix = [0]`.

1. `i = 0`: `prefix[1] = 0 + 2 = 2` → `[0, 2]`.
2. `i = 1`: `prefix[2] = 2 + (-1) = 1` → `[0, 2, 1]`.
3. `i = 2`: `prefix[3] = 1 + 3 = 4` → `[0, 2, 1, 4]`.
4. `i = 3`: `prefix[4] = 4 + 5 = 9` → `[0, 2, 1, 4, 9]`.
5. `i = 4`: `prefix[5] = 9 + (-4) = 5` → `[0, 2, 1, 4, 9, 5]`.
6. `i = 5`: `prefix[6] = 5 + 6 = 11` → `[0, 2, 1, 4, 9, 5, 11]`.

Now answer the queries:

- `[1, 4)` asks for `a[1] + a[2] + a[3] = -1 + 3 + 5 = 7`. Formula:
  `prefix[4] - prefix[1] = 9 - 2 = 7`.
- `[0, 6)` asks for the whole array: `prefix[6] - prefix[0] = 11 - 0 = 11`.
- `[3, 3)` is empty: `prefix[3] - prefix[3] = 4 - 4 = 0`.

Every query inspects only two table cells regardless of range width. The trace
has 11 steps: one start, six builds, three query answers, and one completion
step.

## Proof: Correctness of Prefix Subtraction

:::proof title="Induction on the prefix length"
Claim: after the build loop finishes, `prefix[k] = sum(a[0..k))` for every
`0 <= k <= n`, and therefore `prefix[r] - prefix[l] = sum(a[l..r))` for every
valid `0 <= l <= r <= n`.

Base case: `k = 0`. The definition gives `prefix[0] = 0`, and the empty sum
`sum(a[0..0))` is also `0`.

Inductive step: suppose `prefix[k] = sum(a[0..k))` for some `k < n`. Iteration
`k` sets `prefix[k + 1] = prefix[k] + a[k]`. Substituting the inductive
hypothesis yields `sum(a[0..k)) + a[k] = sum(a[0..k + 1))`, which is exactly
the next claim.

For a query `[l, r)`:
`prefix[r] - prefix[l] = sum(a[0..r)) - sum(a[0..l))`.
The first `l` terms cancel pairwise, leaving the sum of `a[l]` through
`a[r - 1]`, which is `sum(a[l..r))`. Because `l <= r`, the subtraction order
is well-defined, and when `l == r` the two identical prefixes subtract to
zero. The bounded loop also guarantees `prefix` indices stay within
`0..n`, and safe 64-bit arithmetic avoids truncation for typical limits.
:::

## Edge Cases and Common Mistakes

:::callout title="Prefix-sum pitfalls"
- **Forgetting the leading zero.** If `prefix` has length `n` instead of
  `n + 1`, the formula breaks for `l = 0` and for empty prefixes. Reserve
  `prefix[0] = 0` and shift every stored total by one.
- **Half-open versus inclusive ranges.** This lesson uses `[l, r)`. If a
  problem supplies inclusive endpoints `[l, r]`, translate to
  `prefix[r + 1] - prefix[l]`; mixing the two conventions is the most common
  bug.
- **32-bit overflow.** Java's `int` and C/C++ `int` overflow once totals pass
  roughly two billion. Use `long`/`int64_t` throughout, and remember that in
  Java the *expression* is promoted only if an operand is `long`.
- **Mutating the array after building.** A prefix table is a snapshot. If the
  underlying array changes, either rebuild the table or switch to a structure
  that supports updates.
- **Trying to subtract a non-invertible aggregate.** Prefix sums cannot
  recover a range maximum by subtraction. Use a sparse table, segment tree, or
  sliding window for those aggregates.
- **Reading the empty array case.** When `n = 0`, no array tokens follow, and
  `prefix` is just `[0]`. Queries with `l = r = 0` must still print `0`, and
  allocation paths in C must free safely even when the input array buffer was
  never allocated.
:::

## Practice

Open the **Sheet** tab and filter by chapter `arrays/prefix-sum` or tags such
as `prefix-sum` and `range-query`.

- Implement prefix sums from memory in all four languages and confirm the seven
  cases in `tests.json`, including the empty array and the 5-billion sum.
- Turn the same table into a range counter: given a binary array, answer how
  many ones appear in `[l, r)` with one subtraction.
- Solve "subarray sum equals k" by storing prefix sums in a hash map while
  scanning; explain how the `prefix[0] = 0` base entry prevents missing
  subarrays that begin at index 0.
- Build a 2D prefix sum over a matrix and verify the four-corner inclusion-
  exclusion formula on a small grid.
- Explain out loud why `max` cannot be answered with prefix subtraction, then
  sketch which structure would restore `O(1)` or `O(log n)` queries.
