---
title: Fixed Window
volume: two-pointers
slug: two-pointers/fixed-window
summary: Maintain a constant-width window and update its aggregate incrementally.
est_minutes: 15
advanced: false
---

## Why Fixed Windows Matter

Every contiguous subarray of a given length is a candidate in a family of
questions: the hottest span of `k` consecutive days, the busiest `k` minutes of
traffic, or the highest-scoring run of `k` plays. Recomputing each candidate
from scratch repeats almost all of its terms. When the window width is fixed,
moving the window one position removes exactly one outgoing element and adds
one incoming element — `O(1)` work per slide.

This is the first true sliding-window pattern. It differs from opposite-ends
pointers because both boundaries travel in the same direction, keeping a
constant gap between them. The same trick underpins averages, counts of
matches, and rolling hashes. Crucially, the aggregate must support removing an
element as cheaply as adding it: sums, counts, and XORs work, while a maximum
needs an extra monotonic deque.

## Visual: Sliding a Window of Width Three

:::visualizer kind=array_1d title="Max sum of a width-3 window"
:::

The trace examines `[3, -1, 4, 2, -5, 6, 1]` with window width `k = 3`. The
pointer badges `l` and `r` mark the current inclusive window ends. The first
three build steps grow the initial window one cell at a time until the sum
reaches `3 + (-1) + 4 = 6`, which becomes `best`. Every later slide step
highlights the outgoing left cell and the incoming right cell; the following
compare step highlights the whole new window and states whether the sum beats
`best`.

Watch the sums trough and recover: `6 → 5 → 1 → 3 → 2`. Negative values are
handled without special logic because subtraction of a negative outgoing
value adds it back. The maximum stays `6` from the initial window through the
end, and the final step shows the last valid window `[-5, 6, 1]`.

## Brute Force: Sum Each Window From Scratch

The direct version loops over every starting index and adds `k` cells:

```text
best = -infinity
for l from 0 to n - k:
    sum = 0
    for i from l to l + k - 1:
        sum += a[i]
    best = max(best, sum)
return best
```

This is `O((n - k + 1) * k)` time, which degrades to `O(n^2)` when `k` is
proportional to `n`. For `n = 100,000` and `k = 50,000`, each of the fifty
thousand windows touches fifty thousand cells — about 2.5 billion additions
for an answer that needs only one pass view of the array.

## Bottleneck: Neighbor Windows Share `k - 1` Values

Two consecutive windows share all but two elements. Window `[l, l + k)` and
window `[l + 1, l + k + 1)` share the `k - 1` indices `l + 1` through
`l + k - 1`. The brute force recomputes those shared values for every window
instead of reusing the previous total. With a cheap add and a cheap remove,
the sum satisfies

```text
next_sum = current_sum - a[l] + a[l + k]
```

so each slide becomes two arithmetic operations regardless of `k`. The only
prerequisite is that the aggregate can be updated both ways: if the task were
"maximum inside the window" instead of "sum of the window", removing an
element that happened to be the maximum would require knowing the next largest
value, and a plain running scalar would be insufficient.

## Optimal: Build Once, Then Slide

1. **Guard invalid widths.** If `k <= 0` or `k > n`, no valid window exists;
   report `none` (an empty width has no maximum sum by convention).
2. **Build the first window** `[0, k)` in `O(k)` by summing its elements and
   store it as `best`.
3. **Slide `right` from `k` to `n - 1`.** The outgoing index is
   `right - k`, the entering index is `right`. Update
   `current += a[right] - a[right - k]` and set `best = max(best, current)`.

Complexity is `O(n)` time — each element enters and leaves once — and `O(1)`
extra space. The algorithm is online-friendly: it can update `best` as soon as
a new element arrives. Note that the loop uses `int64_t`/`long` accumulators
because summing many large integers can overflow 32 bits even when each input
fits.

## Code in Four Languages

Input is token-based: `n`, then `n` integers, then the width `k`. Output is the
maximum sum among all length-`k` contiguous windows, or `none` when `k <= 0` or
`k > n`. All four languages validate `k` before allocating any window and use
64-bit arithmetic for the running sum and best value.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` with `std::size_t`
  indices and portable headers only.
- **C17** (`solution.c`): `malloc`-allocated `int64_t` array, explicit `free`
  on every exit path, and `(uint64_t)` comparison to guard unsigned width.
- **Python 3.12+** (`solution.py`): annotated list and integer arithmetic.
- **Java** (`Solution.java`): `long[]` storage and `long` accumulators inside a
  single `public class Solution`.

The sliding loop:

C++20:

```cpp
std::size_t width = static_cast<std::size_t>(k);
std::int64_t current = 0;
for (std::size_t i = 0; i < width; ++i) {
    current += a[i];
}
std::int64_t best = current;
for (std::size_t right = width; right < n; ++right) {
    current += a[right] - a[right - width];
    if (current > best) {
        best = current;
    }
}
std::cout << best << '\n';
```

C17:

```c
size_t width = (size_t)k;
int64_t current = 0;
for (size_t i = 0; i < width; ++i) {
    current += a[i];
}
int64_t best = current;
for (size_t right = width; right < n; ++right) {
    current += a[right] - a[right - width];
    if (current > best) {
        best = current;
    }
}
printf("%" PRId64 "\n", best);
```

Python 3.12+:

```python
current = 0
for i in range(k):
    current += values[i]
best = current
for right in range(k, n):
    current += values[right] - values[right - k]
    if current > best:
        best = current
sys.stdout.write(f"{best}\n")
```

Java:

```java
int width = (int) k;
long current = 0;
for (int i = 0; i < width; i++) {
    current += a[i];
}
long best = current;
for (int right = width; right < n; right++) {
    current += a[right] - a[right - width];
    if (current > best) {
        best = current;
    }
}
System.out.println(best);
```

## Dry Run: Max Width-3 Sum on `[3, -1, 4, 2, -5, 6, 1]`

1. **Build `[0, 2]`.** Add `3`, then `-1`, then `4`; sum `6`. Set `best = 6`.
2. **Slide to `[1, 3]`.** Remove `3`, add `2`: `6 - 3 + 2 = 5`. `5 <= 6`, so
   `best` stays `6`.
3. **Slide to `[2, 4]`.** Remove `-1`, add `-5`: `5 - (-1) + (-5) = 1`.
   `best` stays `6`.
4. **Slide to `[3, 5]`.** Remove `4`, add `6`: `1 - 4 + 6 = 3`. `best` stays
   `6`.
5. **Slide to `[4, 6]`.** Remove `2`, add `1`: `3 - 2 + 1 = 2`. `best` stays
   `6`.

The five windows are `[3, -1, 4]`, `[-1, 4, 2]`, `[4, 2, -5]`, `[2, -5, 6]`,
and `[-5, 6, 1]` with sums `6, 5, 1, 3, 2`. The trace records 14 steps: three
build steps, one initialization of `best`, four slides, four comparisons, a
start, and a done step.

## Proof: Correctness of Incremental Sliding

:::proof title="Window sum invariant under sliding"
Claim: after processing `right = r` (or after building the first window when
`r = k - 1`), `current` equals the sum of `a[r - k + 1..r]` and `best` equals
the maximum sum over all windows ending at indices up to `r`.

Base case: after the build loop finishes, `current = a[0] + ... + a[k - 1]`,
which is the sum of the first window `[0, k - 1]`. `best` is set to that same
value, the only window seen so far, so the maximum claim holds.

Inductive step: assume the invariant holds for `right = r - 1`, so `current`
is the sum of `a[r - k..r - 1]`. For the next right index `r`:

```text
new_current = current + a[r] - a[r - k]
            = sum(a[r - k..r - 1]) + a[r] - a[r - k]
            = sum(a[r - k + 1..r])
```

because `a[r - k]` cancels the one element leaving the window. The following
comparison sets `best = max(old_best, new_current)`, so `best` is the maximum
over all windows ending at or before `r`. Since every valid window of length
`k` ends at some index from `k - 1` to `n - 1`, after the loop finishes `best`
is the global maximum. The guard ensures no window is processed when `k <= 0`
or `k > n`, and every index used (`i < width <= n` and
`right - width >= 0`) is in bounds.
:::

## Edge Cases and Common Mistakes

:::callout title="Fixed-window pitfalls"
- **Forgetting the width guard.** `k = 0`, negative `k`, or `k > n` have no
  valid windows. Without a guard, the initial build loop can sum nothing and
  report `0` as a maximum, or read past the end.
- **Off-by-one in the slide.** For `right` as the entering index, the leaving
  index is `right - k`, not `right - k + 1`. Test the boundary window that
  ends at the last element.
- **All-negative windows.** Initialize `best` to the first real window sum,
  never to `0`. Otherwise a window of negative numbers is incorrectly reported
  as `0`.
- **Overflow.** Summing `k` values near `10^9` exceeds 32-bit range. Use
  `int64_t`/`long` in C, C++, and Java from the start; casting only the final
  result is too late.
- **Assuming add/remove works for any aggregate.** Maximum, minimum, and
  distinct counts are not invertible with a simple scalar. Use a monotonic
  deque or frequency map when the window needs those aggregates.
- **Wrong half-open arithmetic.** The code stores window endpoints as
  inclusive `[l, r]` in the explanation but uses `width` as a length in the
  loop; mixing the two by subtracting `right - width + 1` double-removes a
  cell.
- **Printing "none" for zero arrays.** With `n = 0` every `k` fails the
  guard, and the token reader still expects `k` after the absent values.
:::

## Practice

Open the **Sheet** tab and filter by chapter `two-pointers/fixed-window` or
tags such as `sliding-window` and `fixed-window`.

- Implement the width-`k` maximum sum in all four languages and run the seven
  cases in `tests.json`, including width zero and the 6-billion case.
- Compute the maximum average of any width-`k` window; note that dividing at
  the end is safer than maintaining a floating average per slide.
- Count how many width-`k` windows contain at least `t` ones in a binary array
  by maintaining the count incrementally.
- Replace the sum with a rolling XOR to answer XOR of every length-`k` window
  in `O(n)`; explain why XOR supports the remove operation while sum of
  squares also would, but maximum would not.
- For a window that needs both sum and distinct values, combine this sliding
  loop with a frequency hash map and shrink the window only when duplicates
  appear.
