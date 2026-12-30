---
title: Variable Window
volume: two-pointers
slug: two-pointers/variable-window
summary: Grow and shrink a window under a monotonic constraint to find optimal ranges.
est_minutes: 18
advanced: false
---

## Why Variable Windows Matter

Fixed-width windows answer questions about spans of known length. Many harder
questions have no preset length: the longest stretch of days whose spending
stays under budget, the shortest subarray whose sum reaches a threshold, or
the longest run with at most two distinct symbols. Here the right boundary
keeps expanding, and the left boundary moves only as much as a constraint
demands.

This is the **variable sliding window**. The two pointers still travel in the
same direction, but the gap between them changes. The method works whenever
the constraint is *monotonic under shrinking*: if a window is valid, every
smaller window inside it is also valid, and if a window is invalid, every
larger window containing it stays invalid. With positive numbers, sum limits
have this property cleanly; with counts or distinct symbols, frequency
invariants provide it.

## Visual: Longest Window With Sum at Most 6

:::visualizer kind=array_1d title="Growing and shrinking under a sum limit"
:::

The trace scans `[2, 1, 3, 2, 1, 1]` with limit `6`. The pointer badges `l`
and `r` mark the current inclusive window. Each expand step moves `r` to the
next index and adds its value to the running sum. If the sum passes `6`, one
or more shrink steps highlight the outgoing left cell and deduct it. Finally a
check step highlights the current valid window and compares its length with
`best`.

Follow the critical moments at `r = 3`, `r = 4`, and `r = 5`. At `r = 3`,
expanding adds `2`, taking the sum from `6` to `8`; the shrink step drops
`a[0] = 2`, returning the sum to `6` with `l = 1`, and window `[1, 3]` has
length 3, tying the earlier best `[0, 2]`. At `r = 4`, one shrink drops
`a[1] = 1` (sum `7 → 6`, `l = 2`, window `[2, 4]`, length 3). At `r = 5`, one
shrink drops `a[2] = 3` (sum `7 → 4`, `l = 3`, window `[3, 5]`, length 3). The
strict comparison keeps the earliest best, so the answer remains `3 0`, and
the maximum length never exceeds 3. The trace has 17 steps across three
single-shrink steps at `r = 3`, `r = 4`, and `r = 5`.

## Brute Force: Enumerate Every Start and End

The literal solution tries every subarray:

```text
best = 0
for left from 0 to n - 1:
    sum = 0
    for right from left to n - 1:
        sum += a[right]
        if sum <= limit:
            best = max(best, right - left + 1)
        else:
            break   # only valid for positive values
return best
```

For positive values the early `break` helps, but a large limit or a single
pass over a failing array still costs `O(n^2)` comparisons. Without the
positivity assumption the inner loop cannot even stop early, because adding a
negative later value could bring an over-limit sum back down. Either way the
nested loops repeat work that a moving left boundary can share.

## Bottleneck: Restarting From Scratch

When the window ending at `right` violates the constraint, the brute force
discards the entire prefix and starts a new `left` loop from scratch. In fact,
the previous valid window is still almost usable: only the leftmost elements
need to leave until the constraint holds again. Because every element is
non-negative (or because removing an element can only help a monotone
property), once a `left` value becomes too large, all smaller `left` values
are also invalid for the current `right`. That means the left pointer never
needs to move backward.

Each element is added once when `right` visits it and removed at most once
when `left` passes it. The total number of additions and removals is at most
`2n`, making the algorithm `O(n)` regardless of how many different window
widths are considered along the way.

## Optimal: Expand Right, Shrink Left While Invalid

Keep `left = 0`, `total = 0`, and the best answer pair
`(best_len, best_left) = (0, 0)`. For each `right` from `0` to `n - 1`:

1. **Expand:** `total += a[right]`.
2. **Shrink while the window is invalid:** while `total > limit` and
   `left <= right`, subtract `a[left]` and increment `left`.
3. **Record:** the current window is now valid (or empty when `left > right`);
   its length is `right - left + 1` if non-empty, else `0`. If this length is
   strictly greater than `best_len`, update `best_len` and `best_left`.

The strict `>` comparison keeps the earliest start among ties. The condition
`left <= right` prevents moving past the current element when even a single
value exceeds the limit; in that case the window becomes empty and `total`
returns to `0`. Because all values are positive, `left` only moves forward and
each step is amortized `O(1)`. Total time is `O(n)` and extra space is `O(1)`.

## Code in Four Languages

Input is token-based: `n`, then `n` positive integers, then the limit. Output
is two integers on one line: the maximum valid length and its smallest starting
index. If no non-empty window fits, print `0 0`. Every implementation uses
64-bit sums so long positive arrays do not overflow.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` and `std::size_t`
  pointers with portable headers.
- **C17** (`solution.c`): `malloc`-allocated `int64_t` array with explicit
  `free` on every path and `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): annotated list with integer pointers.
- **Java** (`Solution.java`): `long[]` and `int` pointers inside one public
  class.

The core loop:

C++20:

```cpp
std::size_t left = 0;
std::int64_t total = 0;
std::size_t best_len = 0;
std::size_t best_left = 0;
for (std::size_t right = 0; right < n; ++right) {
    total += a[right];
    while (total > limit && left <= right) {
        total -= a[left];
        ++left;
    }
    std::size_t length = (left <= right) ? right - left + 1 : 0;
    if (length > best_len) {
        best_len = length;
        best_left = left;
    }
}
```

C17:

```c
size_t left = 0;
int64_t total = 0;
size_t best_len = 0;
size_t best_left = 0;
for (size_t right = 0; right < n; ++right) {
    total += a[right];
    while (total > limit && left <= right) {
        total -= a[left];
        ++left;
    }
    size_t length = (left <= right) ? right - left + 1 : 0;
    if (length > best_len) {
        best_len = length;
        best_left = left;
    }
}
```

Python 3.12+:

```python
left = 0
total = 0
best_len = 0
best_left = 0
for right in range(n):
    total += values[right]
    while total > limit and left <= right:
        total -= values[left]
        left += 1
    length = right - left + 1 if left <= right else 0
    if length > best_len:
        best_len = length
        best_left = left
```

Java:

```java
int left = 0;
long total = 0;
int bestLen = 0;
int bestLeft = 0;
for (int right = 0; right < n; right++) {
    total += a[right];
    while (total > limit && left <= right) {
        total -= a[left];
        left++;
    }
    int length = (left <= right) ? right - left + 1 : 0;
    if (length > bestLen) {
        bestLen = length;
        bestLeft = left;
    }
}
```

## Dry Run: Limit 6 on `[2, 1, 3, 2, 1, 1]`

1. `right = 0`: total `2`, valid window `[0, 0]`, length `1` → best `(1, 0)`.
2. `right = 1`: total `3`, valid window `[0, 1]`, length `2` → best `(2, 0)`.
3. `right = 2`: total `6`, valid window `[0, 2]`, length `3` → best `(3, 0)`.
4. `right = 3`: total `8 > 6`; shrink `a[0] = 2` → total `6`, `left = 1`.
   Window `[1, 3]` length `3` ties best; keep `(3, 0)`.
5. `right = 4`: total `7 > 6`; shrink `a[1] = 1` → total `6`, `left = 2`.
   Window `[2, 4]` length `3` ties best; keep `(3, 0)`.
6. `right = 5`: total `7 > 6`; shrink `a[2] = 3` → total `4`, `left = 3`.
   Window `[3, 5]` length `3` ties best; keep `(3, 0)`.

The final answer is `3 0`. Notice the sum at `right = 4` returns to exactly
the limit after one shrink, and at `right = 5` one shrink drops the sum well
below it. The trace records 17 steps: start, six expansions, three shrink
steps, six check steps, and done.

## Proof: Correctness of the Shrinking Window

:::proof title="Every valid window is considered"
Claim: for each `right`, the left pointer after shrinking is the smallest
index `l` such that `sum(a[l..right]) <= limit` (or `right + 1` when no
non-empty window ending at `right` is valid). Consequently, the longest valid
window ending at `right` has length `right - l + 1`, and taking the maximum
over all `right` produces the global longest valid window.

Base case: before any iteration `left = 0` and `total = 0`, the empty window
is valid and no elements are included.

Inductive step: suppose at the start of iteration `right` that `left` is the
smallest valid start for `right - 1`, and `total = sum(a[left..right - 1])`.
Adding `a[right]` yields the sum of `[left, right]`. While `total > limit`,
moving `left` one step right subtracts `a[left]`, and since every array value
is positive, each subtraction strictly decreases `total`. The loop stops at
the first index with sum at most `limit`, which is minimal because the
previous start had sum above `limit`. If even `[right, right]` is too large,
`left` reaches `right + 1` and the loop stops with an empty window.

Any valid window ending at `right` starts at some `l' >= left`, because
smaller starts were shown to exceed the limit. Therefore the longest such
window starts at the smallest valid `left`, has length `right - left + 1`,
and is at least as long as every other valid window ending at `right`. Taking
the strict maximum over all `right` gives the global optimal length, and
keeping the first occurrence gives the smallest starting index among ties.
Both pointers stay within `[0, n]`, and each element is added once and
removed at most once, so total work is `O(n)`.
:::

## Edge Cases and Common Mistakes

:::callout title="Variable-window pitfalls"
- **Shrinking without a bound.** If `a[right]` alone exceeds `limit`, the
  while condition must include `left <= right`; otherwise `left` runs past
  `right` and subtracts elements that are not in the window (or goes out of
  bounds).
- **Assuming negatives are fine.** With a negative value, removing the left
  element can increase the sum, breaking monotonicity. This template needs
  non-negative values; otherwise use prefix sums and a different search.
- **Recording before shrinking.** Measuring length before restoring validity
  counts invalid windows. Always shrink first, then record.
- **Tie-breaking mismatch.** Using `>=` updates `best_left` on ties and
  returns the last optimal window instead of the earliest. The contract here
  uses strict `>`.
- **Overflow in the running sum.** In Java, `int total` overflows on long
  positive arrays; use `long`. Also compare with a `long` limit.
- **Empty answers.** For `n = 0`, or when every element exceeds the limit,
  the answer is `0 0`. Ensure the output still prints the two zeros and a
  newline.
- **Forgetting to subtract on shrink.** Moving `left` without updating
  `total` keeps invalid windows alive forever. Pair every `++left` with
  `total -= a[left_before]`.
:::

:::advanced
## Advanced: At-Most-K Variant Analysis

The same expand-then-shrink skeleton solves counting problems with an
*ordinal* constraint instead of a numeric sum. Suppose the task is to count
how many contiguous subarrays contain **at most `K` distinct values**. Maintain
a frequency map for the current window and a scalar `distinct` count. Expand
`right`, increment the frequency of `a[right]`, and if it became `1` increment
`distinct`. While `distinct > K`, decrement the frequency of `a[left]`, drop
the key when it reaches `0` (decrementing `distinct`), and advance `left`.

The key counting step is different from maximizing length. Once the window
`[left, right]` has at most `K` distinct values, every smaller window that
ends at `right` and starts at any index from `left` to `right` also has at
most `K` distinct values, because dropping elements cannot introduce new
distinct values. Therefore the number of valid subarrays ending at `right` is
exactly `right - left + 1`. Summing that quantity over all `right` gives the
total count:

```text
count_at_most_k(a, k):
    if k < 0:
        return 0
    left = 0
    distinct = 0
    freq = map()
    answer = 0
    for right from 0 to n - 1:
        freq[a[right]] += 1
        if freq[a[right]] == 1:
            distinct += 1
        while distinct > k:
            freq[a[left]] -= 1
            if freq[a[left]] == 0:
                distinct -= 1
            left += 1
        answer += right - left + 1
    return answer
```

Why this predicate is monotone: if a window contains more than `K` distinct
values, any superarray formed by extending either boundary still contains at
least those same `K + 1` values, so the violation never disappears by growing
the right side. Shrinking from the left removes values, so `distinct` never
increases during the `while` loop. Both pointers move forward only, and each
array element is added once and removed once, giving `O(n)` expected time with
a hash map (or `O(n log n)` worst case with a balanced map).

A common follow-up asks for **exactly `K` distinct**. Do not write a second
window with a `distinct == K` condition; equality is not monotone and the
left pointer would no longer be uniquely determined. Instead subtract two
counts:

```text
exactly_k(a, k) = count_at_most_k(a, k) - count_at_most_k(a, k - 1)
```

Every subarray with at most `K` distinct values either has at most `K - 1`
distinct values or has exactly `K`; the difference isolates the latter. Handle
`K = 0` explicitly: every non-empty subarray has at least one distinct value,
so `count_at_most_k(a, 0)` is `0` for every input array. The loop still works
because `distinct > 0` shrinks `left` past `right`, adding
`right - (right + 1) + 1 = 0` each step; guard negative `K` with the early
return shown above. The subtraction formula then works for all `K >= 0`
(`exactly_0` is also `0` for non-empty subarrays).

Other at-most-`K` variants reuse the identical loop: at most `K` zeros in a
binary array, at most `K` vowels in a string, or at most `K` replacements to
make a run uniform. The only changes are how the window frequency is updated
and what makes the constraint exceed `K`. For "longest substring with at most
`K` replacements", maximize `right - left + 1` as in the main lesson; for
"count subarrays", add `right - left + 1` after every shrink. This duality
between longest-window and counting-window problems is why the variable
window is one of the highest-leverage templates in interview preparation.
:::

## Practice

Open the **Sheet** tab and filter by chapter `two-pointers/variable-window` or
tags such as `sliding-window` and `two-pointers`.

- Implement the longest sum-constrained window in all four languages and run
  the seven cases in `tests.json`, including the empty input and tie-breaking
  case.
- Solve "minimum length subarray with sum at least target" by shrinking while
  the sum is still large enough and recording before shrinking further.
- Implement longest substring without repeating characters with a frequency
  map and the same `while` loop.
- Code `count_at_most_k` and `exactly_k` for at most/exactly `K` distinct
  integers, and verify them against brute force on small random arrays.
- Extend the fixed-window template to a variable window for "longest
  subarray with at most `K` flips" over a binary array.
- Prove by contradiction why a window with at most `K` distinct values cannot
  become invalid when elements are removed from its left side.
