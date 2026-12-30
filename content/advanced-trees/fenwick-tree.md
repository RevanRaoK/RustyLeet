---
title: Fenwick Tree
volume: advanced-trees
slug: advanced-trees/fenwick-tree
summary: Use a compact index tree to maintain prefix sums with point updates.
est_minutes: 20
advanced: true
---

## Why Fenwick Trees Exist

A Fenwick tree, also called a binary indexed tree or BIT, solves one narrow
problem exceptionally well: maintain an array under point additions and answer
prefix-sum or range-sum queries in `O(log n)` time using a single array of
`n` values and very little code. Unlike a segment tree, it does not store
interval nodes explicitly or recurse; its structure is encoded in index
arithmetic using the lowest set bit of each index.

The trick is to let each internal cell `i` (one-based) store the sum of a
specific short suffix ending at `i`. The suffix length is `lowbit(i) = i & -i`,
the largest power of two dividing `i`. Cell `4` covers elements `1..4`, cell
`6` covers `5..6`, and cell `7` covers only `7`. Any prefix `1..k` can then be
partitioned into at most `popcount(k)` of these aligned blocks by repeatedly
clearing the lowest set bit. Updating one element touches at most `log2 n`
cells by repeatedly adding the lowest set bit.

## Visual: The Index Tree in an Array Row

:::visualizer kind=array_1d title="Fenwick build, prefix queries, and point add"
:::

The trace uses the original array `5 2 8 1 9`, shown in the lower `aux` row.
The upper row is the Fenwick array `bit[1..n]` displayed at indices `0..n-1`
(so display index `0` holds cell `1`). During build, each element is placed at
its own cell and propagated to its parent cell by adding the lowest set bit;
the active cells show which entries changed. The built array reads
`5 7 8 16 9`: cell `2` covers `1..2` (`5 + 2 = 7`), cell `4` covers `1..4`
(`5 + 2 + 8 + 1 = 16`), and the other cells cover short aligned blocks.

To answer range sum `[1,3]`, the trace computes `prefix(4) - prefix(1)`.
Prefix `4` reads cell `4` (`16`) and then jumps to zero; prefix `1` reads cell
`1` (`5`), so the answer is `11`. Next a point add of `4` at zero-based index
`2` updates cell `3` (`8 -> 12`) and its parent cell `4` (`16 -> 20`). The
range query `[0,4]` reads cell `5` (`9`) and cell `4` (`20`) for a total of
`29`, matching the new original-array sum.

## Brute Force: Recompute Prefix or Range by Scanning

A direct range-sum implementation loops from `l` to `r` and adds elements in
`O(r - l + 1)` time; point updates write `a[i] += delta` in `O(1)`. If queries
dominate this may be fine for small `n`, but a single full-range query costs
`O(n)` and alternating updates plus queries can reach `O(q n)`.

The opposite extreme keeps the prefix-sum array from the arrays volume. A
range sum becomes `prefix[r + 1] - prefix[l]` in `O(1)`, but every point update
must modify all prefix entries `i >= index + 1`, costing `O(n)` and destroying
the prefix values until the repair finishes.

## Bottleneck: Rebuilding Suffix Information After Every Update

Both extremes are fast on one operation and linear on the other because the
stored summaries either ignore updates or depend on every later position.
Segment trees solved this by storing a balanced hierarchy of intervals in
`O(n)` memory using about `4n` slots and recursion. Fenwick trees achieve the
same `O(log n)` bounds with only `n` slots by exploiting binary representation
of indices: adding a value only needs to touch the cells whose covered block
contains that index, and those cells are found by `i += i & -i`.

The reason a prefix query works is that the blocks `[i - lowbit(i) + 1, i]`
selected by repeatedly subtracting `lowbit(i)` partition `[1, k]` exactly.
No two selected blocks overlap, and together they cover every position from
`1` to `k`, so summing their values yields the prefix sum. Similarly, adding
`lowbit(i)` visits exactly the cells whose covered suffix contains position
`i`, so a point update propagates to every relevant summary and nothing else.

## Optimal: One-Indexed BIT With Lowbit Jumps

The Fenwick array uses one-based indexing to make `i & -i` directly meaningful.
A linear-time build can initialize `bit[i]` from `a[i - 1]` and push each cell
to its parent:

```text
build(a):
    n = a.length
    bit = [0] * (n + 1)
    for i in 1..n:
        bit[i] += a[i - 1]
        parent = i + (i & -i)
        if parent <= n:
            bit[parent] += bit[i]

add(index, delta):          # index is zero-based
    i = index + 1
    while i <= n:
        bit[i] += delta
        i += i & -i

prefix_sum(count):          # sum of first count elements a[0..count-1]
    result = 0
    i = count
    while i > 0:
        result += bit[i]
        i -= i & -i
    return result

range_sum(l, r):            # inclusive zero-based
    return prefix_sum(r + 1) - prefix_sum(l)
```

Time is `O(log n)` for add, prefix sum, and range sum; build is `O(n)` rather
than `O(n log n)` because each cell propagates once to its parent. Space is
`O(n)` and the constants are tiny: one array, a loop, and bitwise operations.
Sums should use signed 64-bit integers because prefix totals easily grow past
32-bit range.

## Code in Four Languages

Input format:

1. First line: `n`, the array length.
2. Second line: `n` signed integers.
3. Third line: `q`, the number of operations.
4. Each of the next `q` lines is `U i delta` (zero-based point addition) or
   `S l r` (inclusive zero-based range sum). `S` prints the sum on its own
   line; `U` prints nothing.

- **C++20** (`solution.cpp`): a `Fenwick` class holding `std::vector<int64_t>`
  bit and the three operations.
- **C17** (`solution.c`): a `calloc`-allocated `int64_t` bit array with
  `PRId64` output and explicit `fenwick_free`.
- **Python 3.12+** (`solution.py`): a typed class over a list of Python
  integers (arbitrary precision, matching 64-bit results here).
- **Java** (`Solution.java`): one `public class Solution` with a `long[]` bit
  array.

The update and prefix loops are the same in all four languages:

C++20:

```cpp
void add(int index, std::int64_t delta) {
    for (int i = index + 1; i <= n; i += i & -i) {
        bit[static_cast<std::size_t>(i)] += delta;
    }
}

std::int64_t prefix_sum(int count) const {
    std::int64_t result = 0;
    for (int i = count; i > 0; i -= i & -i) {
        result += bit[static_cast<std::size_t>(i)];
    }
    return result;
}
```

C17:

```c
for (int i = index + 1; i <= fenwick->n; i += i & -i) {
    fenwick->bit[i] += delta;
}
for (int i = count; i > 0; i -= i & -i) {
    result += fenwick->bit[i];
}
```

Python 3.12+:

```python
i = index + 1
while i <= self.n:
    self.bit[i] += delta
    i += i & -i
while i > 0:
    result += self.bit[i]
    i -= i & -i
```

Java:

```java
for (int i = index + 1; i <= n; i += i & -i) {
    bit[i] += delta;
}
for (int i = count; i > 0; i -= i & -i) {
    result += bit[i];
}
```

## Dry Run: Array `5 2 8 1 9`

Build step by step with one-based cells:

1. `i = 1`: `bit[1] += 5 -> 5`; parent `2` gets `+= 5`, so `bit[2] = 5`.
2. `i = 2`: `bit[2] += 2 -> 7`; parent `4` gets `+= 7`, so `bit[4] = 7`.
3. `i = 3`: `bit[3] += 8 -> 8`; parent `4` gets `+= 8`, so `bit[4] = 15`.
4. `i = 4`: `bit[4] += 1 -> 16`; parent `8 > 5`, stop.
5. `i = 5`: `bit[5] += 9 -> 9`; parent `6 > 5`, stop.
6. Final Fenwick cells `bit[1..5] = 5, 7, 8, 16, 9`.

Range sum `S 1 3`: compute `prefix(4) - prefix(1)`.

- `prefix(4)`: `i = 4`, add `bit[4] = 16`; `i -= lowbit(4) = 4` gives `0`.
- `prefix(1)`: `i = 1`, add `bit[1] = 5`; `i -= 1` gives `0`.
- Result `16 - 5 = 11`, which equals `2 + 8 + 1`.

Point add `U 2 4` (zero-based index `2`, delta `+4`):

- Start `i = 3`: `bit[3] += 4 -> 12`; next `i = 3 + lowbit(3) = 4`.
- `i = 4`: `bit[4] += 4 -> 20`; next `i = 8 > 5`, stop. Original array
  becomes `5 2 12 1 9`.

Range sum `S 0 4`: `prefix(5) - prefix(0)`.

- `prefix(5)`: `i = 5`, add `bit[5] = 9`; `i -= 1 -> 4`; add `bit[4] = 20`;
  `i -= 4 -> 0`; total `29`. `prefix(0) = 0`. Result `29`, matching the new
  total `5 + 2 + 12 + 1 + 9`.

## Proof: Lowbit Partition and Propagation

:::proof title="Prefix decomposition and update coverage"
Claim: for every `k` with `0 <= k <= n`, `prefix_sum(k)` equals the sum of
`a[0..k-1]`, and after any `add(index, delta)`, each `bit[i]` equals the sum
of the original plus applied deltas over the range `[i - lowbit(i) + 1, i]`.

Prefix decomposition: repeatedly setting `i := i - lowbit(i)` clears the
lowest set bit of `i`. If `i > 0`, the cell covers exactly the interval
`[i - lowbit(i) + 1, i]`, and the next value `i' = i - lowbit(i)` is the
right endpoint of the remaining prefix `[1, i']`. Since `i' < i` and each step
removes one set bit, the process terminates in at most `floor(log2 n) + 1`
steps. The selected intervals are adjacent and disjoint, and together cover
`[1, k]`, so adding the stored cell sums gives the exact prefix sum.

Build invariant: before processing index `i`, cells `< i` already hold their
correct block sums, and `bit[i]` contains contributions from children already
processed. Adding `a[i - 1]` incorporates the element at position `i`. Its
parent `p = i + lowbit(i)` is the unique next cell whose covered block
contains `i`; adding `bit[i]` into `bit[p]` propagates the summary so that
when `p` is eventually processed, all of its children's contributions are
present. After the loop every cell satisfies the block-sum invariant, giving a
correct structure in `O(n)` operations.

Update coverage: for a zero-based update at position `j = index + 1`, the loop
visits `j, j + lowbit(j), ...`. A cell `i` is visited exactly when its block
`[i - lowbit(i) + 1, i]` contains `j`, because the first step reaches the
smallest aligned block containing `j` and each subsequent step moves to the
smallest aligned parent block containing the previous one. Thus every cell
whose block includes `j` receives `+delta`, and no unrelated cell changes.
The block-sum invariant is preserved, so subsequent prefix and range queries
remain exact. Range sum correctness follows from
`prefix(r + 1) - prefix(l)`, which subtracts the common prefix `[1, l]` and
leaves exactly `a[l..r]`.
:::

## Edge Cases and Common Mistakes

:::callout title="Fenwick pitfalls"
- **Zero-based versus one-based.** All external indices are zero-based, but
  the internal cell for `a[i]` is `i + 1`. Confusing these shifts every query
  by one.
- **`lowbit(0)` loop.** `while (i > 0)` is required in prefix queries; if `i`
  reaches zero and the loop continues, `i -= i & -i` never changes zero.
- **`i += i & -i` termination.** In updates, stop when `i > n`; for large
  indices near `INT_MAX`, the addition can overflow signed ints. Using 64-bit
  or checking carefully avoids undefined behavior; typical array sizes are far
  below that bound.
- **Range sum endpoints.** With inclusive zero-based `[l, r]`, the formula is
  `prefix(r + 1) - prefix(l)`, not `prefix(r) - prefix(l)`.
- **64-bit accumulation.** Prefix sums of large values overflow 32-bit
  integers quickly; use `int64_t`/`long` consistently, including deltas and
  formatting.
- **Negative updates.** `delta` can be negative; the add loop must always
  add the delta and keep moving upward.
- **Only addition with invertible groups.** The subtraction formula for range
  sums relies on additive inverses. For min/max or non-invertible aggregates,
  use a segment tree instead.
:::

:::advanced
## Order Statistics, Two Dimensions, and Comparisons

A Fenwick tree can also find the smallest index whose prefix sum reaches a
target when all values are nonnegative. Starting at the highest power of two
not exceeding `n`, let `pos = 0` and `sum = 0`; for each power `step` halving
down to one, if `pos + step <= n` and `sum + bit[pos + step] < target`, advance
`pos` and add that cell. The final answer is `pos + 1`. This binary-lifting
search runs in `O(log n)` and turns a frequency BIT into an order-statistic
tree supporting k-th smallest queries and, with coordinate compression, dynamic
inversion counting.

A **two-dimensional Fenwick tree** handles point updates and rectangle sums on
an `R x C` grid with `O(log R log C)` time and `O(R C)` memory when built as an
array of BIT rows. For sparse grids with `q` updates, an offline coordinate
compression per row or a Fenwick tree of ordered maps keeps memory near
`O(q log R)`. Each cell `(i, j)` covers the rectangle of rows
`[i - lowbit(i) + 1, i]` and columns `[j - lowbit(j) + 1, j]`, and both update
and query nest the same lowbit loops over rows and columns.

Compared with a segment tree, a Fenwick tree uses much less memory and usually
fewer operations, but it only supports group operations that have inverses and
simple prefix/point patterns. Segment trees handle arbitrary associative
aggregates, lazy range updates, and non-invertible operations like min or gcd.
When a problem asks for dynamic prefix sums, counts, or k-th order statistics
on a bounded domain, the Fenwick tree is often the shortest and fastest correct
solution. Both are worth carrying in your toolkit, and both reward the same
habit of checking index bases and 64-bit widths on small examples before
trusting them on large inputs.
:::

## Practice

Open the **Sheet** tab and filter by `advanced-trees/fenwick-tree` for dynamic
prefix sum and inversion-count tasks. Derive small examples by hand to verify
the lowbit jumps.

- Count inversions in an array with coordinate compression and a Fenwick tree
  over ranks, updating and querying in `O(n log n)`.
- Implement the order-statistic search on a Fenwick tree of frequencies and
  verify k-th smallest queries against a sorted list.
- Support two-dimensional point updates and rectangle sum queries with nested
  BIT arrays.
- Solve offline range queries grouped by right endpoint by adding each element
  to a BIT and answering prefix counts.
- Compare runtime and memory of Fenwick versus segment tree for dynamic range
  sums on large random arrays.
- Run all seven cases in `tests.json`, including single-element arrays,
  negative updates, duplicates, and sums exceeding 32-bit range, across all four
  languages.
