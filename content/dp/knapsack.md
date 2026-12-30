---
title: Knapsack
volume: dp
slug: dp/knapsack
summary: Choose items under a capacity budget with 0/1 and unbounded variants.
est_minutes: 20
advanced: false
---

## Why Knapsack Exists

Choosing a subset of items under a weight limit appears everywhere: packing a
bag, scheduling work into a budget, selecting features for a release, or
investing effort across tasks. Each item is a yes-or-no decision, and the
running total of weight constrains what can be taken later. The problem is
called **0/1 knapsack** because every item is either taken once or left behind.

A value-based greedy rule fails here. An item with the best value-to-weight
ratio can crowd out two smaller items that together are worth more. What saves
us is that the only information the future needs about the past is the total
weight used and the items still unprocessed. That is a compact state, and
dynamic programming turns the exponential subset search into a table over
capacity. The same template later adapts to unbounded knapsack, where items
may be reused.

## Visual: Capacity Row Updated Item by Item

:::visualizer kind=array_1d title="0/1 knapsack on one capacity row"
:::

The trace uses capacity `7` and four items: `(weight 3, value 4)`,
`(weight 4, value 5)`, `(weight 2, value 3)`, and `(weight 1, value 2)`. The
bars show `dp[0..7]`, where `dp[c]` is the best total value achievable with
capacity at most `c` using the items processed so far. The active bar marks
`c`, the capacity under consideration; the dashed comparison pair is `c` and
`c - weight`, the two entries involved in the take-or-skip decision. The
pointer marker `from` shows the source index `c - weight`, and the narration
states the old value, the candidate value, and whether the bar was improved.

The key visual pattern is right-to-left motion for each item. For item 1 with
weight `3`, capacities run `7, 6, 5, 4, 3`. Because each read of `dp[c - 3]`
happens at a smaller index that has not yet been rewritten for the current
item, the row still holds the previous item's answers below the cursor. If the
scan ran left-to-right, the same item could be picked repeatedly inside one
pass. After all four items the last bar holds `10`; the final step marks the
completed row.

## Brute Force: Enumerate Every Subset

For `n` items there are `2^n` subsets. The straightforward method tests each
subset, sums its weights and values, and keeps the largest value whose weight
does not exceed the capacity.

```text
best = 0
for mask from 0 to 2^n - 1:
    weight = 0
    value = 0
    for i from 0 to n - 1:
        if bit i is set in mask:
            weight += w[i]
            value += v[i]
    if weight <= capacity:
        best = max(best, value)
```

This is `O(n 2^n)` time and uses almost no memory. For `n = 20` there are about
one million subsets, which is already noticeable; for `n = 40` the count passes
a trillion. A recursive version that branches take/skip at each index has the
same leaf count and is even easier to write, but it also ignores the fact that
many branches face the same remaining items with the same capacity left.

A subtler issue is assuming greedy is enough. Sorting by value density and
taking items while they fit can fail on tiny instances, such as capacity `7`
with the four items in the visualizer: ratio order takes the weight-1 value-2
item, then the weight-2 value-3 item, then the weight-3 value-4 item (the
weight-4 value-5 item no longer fits), giving total value `9`; taking the
weight-4 value-5 item plus weight-2 value-3 plus weight-1 value-2 reaches `10`.
Capacity is a resource, not a continuous fraction, so leftovers matter.

## Bottleneck: Exponential Subset Revisits

The recursion tree branches at every item, but the distinct subproblems are
only pairs `(item index, remaining capacity)`. Many different partial choices
produce the same remaining capacity after the same number of items, and from
that point their futures are identical. Memoizing the best value for each such
pair cuts `2^n` leaves down to `n * capacity` states, provided capacity is
modest enough to tabulate.

The capacity bound is what makes the DP pseudo-polynomial: the running time
depends on the numeric value of the capacity, not only on the number of bits
used to write it. That is acceptable when capacities are in the tens of
thousands or lower, as in typical scheduling and budgeting tasks. When capacity
is huge and `n` is small, meet-in-the-middle or branch-and-bound is the better
tool; knapsack DP trades that dependence for simple, predictable work.

A second source of waste is storing all `n` rows of the table when item `i`
only reads row `i - 1`. Keeping one row reduces memory from `O(n * capacity)`
to `O(capacity)`. The order of the capacity loop then becomes critical, and
the next sections make that order explicit.

## Optimal: One Value per Capacity

Define a two-dimensional table `V[i][c]` as the best value obtainable using
the first `i` items with capacity `c`. The transition has two choices for item
`i`: skip it, leaving `V[i - 1][c]`, or take it if `w[i] <= c`, which adds
`v[i]` to `V[i - 1][c - w[i]]`.

| Case | Condition | Transition |
| --- | --- | --- |
| Base | `i = 0` | `0` |
| Item too heavy | `w[i] > c` | `V[i - 1][c]` |
| Item fits | `w[i] <= c` | `max(V[i - 1][c], V[i - 1][c - w[i]] + v[i])` |

For `c = 0` the transition still applies: positive-weight items are too heavy,
while zero-weight items with positive value can be taken, so `V[i][0]` is not
necessarily zero. Every state reads two entries from the previous row, so each
is `O(1)` work.
The full table takes `O(n * capacity)` time and `O(n * capacity)` space. Notice
that the recurrence writes `V[i]` from `V[i - 1]` on the right-hand side; this
is what forbids taking an item twice. For the unbounded variant, where each
item may be chosen any number of times, the take branch reads from the current
row `V[i][c - w[i]]` instead of the previous row, and the rows can still be
filled left-to-right.

The snippets implement the space-optimized one-row version directly. Use
64-bit totals for values because adding many large values overflows 32-bit
integers. Weights and capacity are read separately so an item heavier than the
budget can be ignored safely before any indexing. A weight of zero is valid:
the descending loop still visits capacity `c` once for that item, adding the
value once, which matches the 0/1 rule.

## Code in Four Languages

The input is `n capacity`, followed by `n` pairs `weight value`. All weights
and capacities are nonnegative integers; values are nonnegative integers that
fit in signed 64-bit totals. Output is the maximum value followed by a newline.
If `n` is zero the answer is `0`.

- **C++20**: a `std::vector<std::int64_t>` of length `capacity + 1`, with a
  signed descending capacity loop.
- **C17**: `calloc` for a zero-initialized row, checked allocation, and
  explicit `free` on all returns.
- **Python 3.12+**: a list of zeros and `range(capacity, weight - 1, -1)`.
- **Java**: `long[] dp`, parsing weights as `long` before casting so an
  oversized weight is skipped instead of overflowing an `int`.

The one-row core in each language:

C++20:

```cpp
for (std::size_t i = 0; i < n; ++i) {
    std::int64_t weight = 0;
    std::int64_t value = 0;
    std::cin >> weight >> value;
    if (weight < 0 || weight > capacity) {
        continue;
    }
    for (std::int64_t c = capacity; c >= weight; --c) {
        std::int64_t candidate = dp[static_cast<std::size_t>(c - weight)] + value;
        if (candidate > dp[static_cast<std::size_t>(c)]) {
            dp[static_cast<std::size_t>(c)] = candidate;
        }
    }
}
```

C17:

```c
for (size_t i = 0; i < n; ++i) {
    int64_t weight = 0;
    int64_t value = 0;
    if (scanf("%" SCNd64 " %" SCNd64, &weight, &value) != 2) {
        free(dp);
        return 1;
    }
    if (weight < 0 || weight > capacity) {
        continue;
    }
    for (int64_t c = capacity; c >= weight; --c) {
        int64_t candidate = dp[(size_t)(c - weight)] + value;
        if (candidate > dp[(size_t)c]) {
            dp[(size_t)c] = candidate;
        }
    }
}
```

Python 3.12+:

```python
for _ in range(n):
    weight = int(data[pos])
    value = int(data[pos + 1])
    pos += 2
    if weight < 0 or weight > capacity:
        continue
    for c in range(capacity, weight - 1, -1):
        candidate = dp[c - weight] + value
        if candidate > dp[c]:
            dp[c] = candidate
```

Java:

```java
for (int i = 0; i < n; i++) {
    long weight = Long.parseLong(tokens[pos++]);
    long value = Long.parseLong(tokens[pos++]);
    if (weight < 0 || weight > capacity) {
        continue;
    }
    int w = (int) weight;
    for (int c = capacity; c >= w; c--) {
        long candidate = dp[c - w] + value;
        if (candidate > dp[c]) {
            dp[c] = candidate;
        }
    }
}
```

## Dry Run: Capacity 7 with Four Items

Start with `dp = [0, 0, 0, 0, 0, 0, 0, 0]`.

1. **Item 1: weight 3, value 4.** Capacities 7 down to 3 each read a
   still-zero entry from `c - 3` and improve to `4`. Row:
   `[0, 0, 0, 4, 4, 4, 4, 4]`.
2. **Item 2: weight 4, value 5.** Capacity 7 reads `dp[3] = 4`, candidate `9`,
   so `dp[7] = 9`. Capacity 6 reads `dp[2] = 0`, candidate `5`, improving
   `4` to `5`; similarly `dp[5] = 5` and `dp[4] = 5`. Row:
   `[0, 0, 0, 4, 5, 5, 5, 9]`.
3. **Item 3: weight 2, value 3.** Capacity 7 tries `dp[5] + 3 = 8`, which
   loses to `9`. Capacity 6 tries `dp[4] + 3 = 8` and improves `5` to `8`;
   capacity 5 becomes `dp[3] + 3 = 7`; capacity 2 becomes `3`. Row:
   `[0, 0, 3, 4, 5, 7, 8, 9]`.
4. **Item 4: weight 1, value 2.** Capacity 7 tries `dp[6] + 2 = 10` and
   improves `9` to `10`; capacity 6 becomes `dp[5] + 2 = 9`; capacity 4
   becomes `6`; capacity 3 becomes `5`; capacity 1 becomes `2` while capacity
   2 stays `3`. Final row: `[0, 2, 3, 5, 6, 7, 9, 10]`.

The answer is `dp[7] = 10`, realized by items 2, 3, and 4 with weight
`4 + 2 + 1 = 7` and value `5 + 3 + 2 = 10`.

## Proof: Correctness of the Recurrence and the One-Row Loop

:::proof title="Induction on items, then invariant for the descending pass"
First consider the two-dimensional table `V[i][c]`. Claim: for every
`0 <= i <= n` and every `0 <= c <= capacity`, `V[i][c]` is the maximum value
of any subset of the first `i` items whose total weight is at most `c`.

Base case: with zero items (`i = 0`) the only subset is empty, with value `0`,
for every capacity `c`, matching the initialized row. Capacity `c = 0` is not a
separate base case: the recurrence handles it, since positive-weight items are
too heavy while zero-weight items may still be taken through the normal take
branch.

Inductive step: take any optimal subset of the first `i` items for capacity
`c`. If it does not contain item `i`, its value is at most `V[i - 1][c]` by the
induction hypothesis. If it contains item `i`, removing that item leaves a
subset of the first `i - 1` items with weight at most `c - w[i]`, so its value
is at most `V[i - 1][c - w[i]] + v[i]`. Thus the optimum is bounded by the
maximum of the two candidates in the recurrence. Conversely, each candidate
corresponds to a valid subset: skipping item `i` keeps a subset of the first
`i - 1`, and taking it adds item `i` to a subset that fits in `c - w[i]`.
Hence the recurrence attains the maximum.

Now consider the one-row array `dp`. Before processing item `i`, its entries
equal `V[i - 1][c]` for all `c`. During the descending pass for item `i`, when
the loop is at capacity `c`, every index greater than `c` has already been
overwritten with row `i` values, while every index less than or equal to `c`
still holds row `i - 1` values. The read `dp[c - w[i]]` targets an index at
most `c`, and when `w[i] > 0` it is strictly less than `c`, so it reads the
old row. Therefore the update computes exactly
`max(V[i - 1][c], V[i - 1][c - w[i]] + v[i])`. For `w[i] = 0`, the read and
write index coincide; the expression compares `dp[c]` with `dp[c] + v[i]`
once, adding the value a single time, which still matches taking item `i`
once. After the pass, every entry equals `V[i][c]`. Setting `i` to `n` gives
the claim for the answer at `c = capacity`.
:::

## Edge Cases and Common Mistakes

:::callout title="Knapsack pitfalls"
- **Ascending loop for 0/1.** Scanning capacities upward lets `dp[c - w]` see
  an already-updated value from the same item, so the item can be counted many
  times. Descend for 0/1 and climb only when you intentionally solve the
  unbounded variant.
- **Zero capacity.** With `capacity = 0`, the row has length one. Only
  zero-weight items can be chosen; make sure the loop includes `c = 0` when
  `weight = 0` and does not index out of bounds.
- **Zero-weight items.** The descending loop handles them without special
  cases as long as it runs down to and including zero. Do not treat zero
  weight as "ignore this item"; it may still carry positive value.
- **Items heavier than the budget.** Skip them before any indexing. In C and
  C++, casting a huge weight to an unsigned index can wrap, so compare in a
  signed or wider type first.
- **Negative weights or values.** This lesson assumes nonnegative weights and
  values. Negative values would need explicit skip rules; negative weights
  would break both the base case and the loop direction.
- **Overflow.** A capacity like `100000` needs `100001` entries, and values
  near `10^12` summed across items can exceed 32-bit range. Use 64-bit totals
  and remember the sentinel-free row starts at zero, so adding an unreachable
  sentinel is never a concern here.
- **Empty item list.** `n = 0` should print `0`, not fail to read pairs.
- **Confusing value with weight.** The output is the maximum value, not the
  used capacity and not the item count.
:::

:::advanced
## Space Optimization: From 2D Table to One Row

The two-dimensional recurrence is easy to trust, but it keeps `n` full rows
even though row `i` depends only on row `i - 1`. Replace the table with a
single array `dp[0..capacity]`. Before processing item `i`, `dp[c]` holds
`V[i - 1][c]`. For each capacity `c` from `capacity` down to `w[i]`, update
`dp[c] = max(dp[c], dp[c - w[i]] + v[i])`. The descending order exists
precisely so the source `dp[c - w[i]]` has not been overwritten by the current
item when `w[i] > 0`. This reduces memory to `O(capacity)` with the same
`O(n * capacity)` time.

The same skeleton distinguishes two closely related problems by loop
direction alone. For **unbounded knapsack**, where each item can be used any
number of times, the state uses the current item as well, so capacities are
visited in ascending order: `dp[c] = max(dp[c], dp[c - w[i]] + v[i])` for
`c` from `w[i]` to `capacity`. The ascending scan deliberately lets the
already-updated `dp[c - w[i]]` feed more copies of the same item into larger
capacities. Changing only the direction of `for` is a small edit with a large
semantic jump; keep the problem variants clearly labeled in your notes.

Space optimization has one cost: the one-row table no longer tells you which
items were chosen. To reconstruct a solution, either keep a parent pointer
per `(item, capacity)` decision, keep the full `O(n * capacity)` table, or
store a compact bitset of which capacities were improved by each item. A
classic alternative stores only whether capacity `c` was updated at item `i`
and then walks backward from `(n, capacity)`: if taking item `i` was recorded,
subtract `w[i]` and move to `i - 1`; otherwise move to `i - 1` without
subtracting. That reconstruction costs `O(n)` time and a bitmap of
`n * capacity` bits, which is often far smaller than a full table of 64-bit
integers.

Finally, note when this table is inappropriate. If capacity is enormous while
`n` is only around 30 to 40, split the items into two halves, enumerate subset
weight/value sums in each half in `O(2^(n/2))`, sort one half by weight with
prefix maxima of value, and sweep the other half with binary search. That
meet-in-the-middle approach avoids allocating `capacity` entries at all.
:::

## Practice

Open the **Sheet** tab and filter by the `dp/knapsack` chapter for packing and
subset-budget problems, then try the following exercises.

- Code 0/1 knapsack from memory in all four languages and run the local tests,
  including the zero-capacity case with zero-weight items, items heavier than
  the budget, duplicate weights and values, and large 64-bit values.
- Write the two-dimensional version, fill every row, and compare its last row
  against the one-row version on the same input.
- Modify the loop direction to solve unbounded knapsack and design a test
  where the 0/1 and unbounded answers differ, such as one item of weight 2 and
  value 3 with capacity 5.
- Add item reconstruction using a parent bitmap or a stored choice table, and
  verify that the selected items' weights and values sum to the reported
  answer.
- Implement the meet-in-the-middle algorithm for `n <= 36` and compare its
  results with the capacity DP on random small cases.
- Explain why a greedy value-density strategy fails on the four-item example
  from the visualizer, then write a tiny instance where the highest-density
  item is part of no optimal solution.
