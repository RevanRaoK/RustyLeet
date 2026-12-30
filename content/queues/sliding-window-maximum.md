---
title: Sliding Window Maximum
volume: queues
slug: queues/sliding-window-maximum
summary: Keep a monotonic deque of indices to report window maxima in amortized O(1).
est_minutes: 18
advanced: false
---

## Why Sliding Window Maximum Needs a Deque

Given an array of numbers and a window length `k`, report the maximum of every
contiguous window of length `k` as the window slides from left to right. With a
naive scan each window inspects `k` values, so the total is `O(n * k)`. A
priority queue improves this to `O(n log n)`, but it keeps stale indices and
requires lazy deletion.

A monotonic deque gives an `O(n)` answer with one clean idea. Keep indices of
candidates in decreasing value order from front to back. The front index is
always the maximum of the current window. When a new value arrives at index
`i`, every candidate at the back whose value is less than or equal to the new
value can never become a window maximum again: the new value is newer and at
least as large, so it will stay inside any window that still contains the old
candidate. Pop those dominated candidates from the back, push `i`, and drop
front indices that have slid out of the window.

## Visual: Maintaining a Monotonic Deque of Indices

:::visualizer kind=array_1d title="Window maximum on [1, 3, -1, -3, 5, 3, 6, 7] with k = 3"
:::

The bars are the full input array. The `i` badge tracks the current right edge
of the window. The `front` and `back` badges mark the indices currently stored
in the deque, and the `aux` row shows the deque's values from front to back.

At index 1, value 3 dominates index 0 value 1, so index 0 is popped from the
back. At index 3 the window completes and the front is index 1 value 3, the
maximum of `[1, 3, -1]`; it stays in front for the next window too, producing
`3, 3`. When value 5 arrives at index 4, index 1 expires from the front and
indices 2 and 3 are popped from the back because 5 beats them. At index 6,
value 6 clears 3 and 5; at index 7, value 7 clears 6. The remaining four
windows report `5`, `5`, `6`, and `7`, so the full output is `3 3 5 5 6 7`.

## Brute Force: Recompute Every Window

For each starting index `s` from `0` to `n - k`, scan `a[s .. s + k - 1]` and
record the largest value.

```text
for s in 0 .. n - k:
    best = a[s]
    for j in s + 1 .. s + k - 1:
        if a[j] > best: best = a[j]
    output best
```

This is straightforward and correct, uses `O(1)` extra space, and is fast when
`k` is tiny. But each element is compared up to `k` times, so for `k` near
`n / 2` the total work is roughly `n^2 / 2`. A monotonically decreasing array
is not faster for this method; every window still scans all its elements.

## Bottleneck: Rechecking Elements That Cannot Win

Most of the brute-force scan compares values that will never be a window
maximum. For instance, in `1, 3, -1, -3, 5`, the `1` is dominated as soon as
`3` appears. Even before the first full window closes, the `1` can be
discarded permanently. Similarly, while the window stays within bounds, a
smaller older value behind a larger newer value can never be the maximum of
any future window.

The missing structure is an ordered queue of only the undominated candidates,
with the oldest and largest at the front and values strictly decreasing toward
the back. That is exactly a monotonic deque: each new element pops smaller
values from the back, and expired indices leave from the front. Because a
window's maximum is just the front, reporting each maximum costs `O(1)` after
the updates.

## Optimal: Monotonic Deque in O(n) Total Time

Store indices, not values, so the front can be checked against the window's
left boundary `i - k + 1` and so equal values can be handled cleanly.

```text
deque = empty
for i in 0 .. n - 1:
    while deque not empty and deque.front <= i - k:
        deque.pop_front
    while deque not empty and a[deque.back] <= a[i]:
        deque.pop_back
    deque.push_back(i)
    if i >= k - 1:
        output a[deque.front]
```

Using `<=` when popping from the back keeps the newest index among equal
values, which is safe and slightly reduces future expirations. Using `<`
instead also works and keeps the older equal value; both report the same
maximum. Edge cases are explicit: if `k > n` or `k <= 0`, there are no valid
windows, so the output is just a newline. For `k = 1`, every index is pushed
after popping previous smaller values, and each output equals `a[i]`.

The deque is implemented with a preallocated array of indices and head/tail
counters so both ends are `O(1)` without allocations. Because each index is
appended once and removed at most once from the back or front, the total work
is `O(n)`.

## Code in Four Languages

Each snippet reads `n`, then `n` integers, then `k`, and prints the window
maxima separated by single spaces with a trailing newline. Empty input,
`k <= 0`, or `k > n` yields a blank line.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` values and maxima
  plus a `std::vector<std::size_t>` deque with head/tail counters.
- **C17** (`solution.c`): one `malloc` for values and, only when windows
  exist, index and output arrays; all freed on every exit.
- **Python 3.12+** (`solution.py`): a preallocated list `deque` of indices with
  integer `head` and `tail` pointers so no `collections.deque` dependency is
  needed.
- **Java** (`Solution.java`): `long[]` values and `int[] deque` with a
  `StringBuilder` for output.

The shrinking-back and push loop in C++20 and Java:

C++20:

```cpp
for (std::size_t i = 0; i < count; ++i) {
    while (tail > head && i - deque[head] >= window) {
        ++head;
    }
    while (tail > head && values[deque[tail - 1]] <= values[i]) {
        --tail;
    }
    deque[tail++] = i;
    if (i + 1 >= window) {
        maxima.push_back(values[deque[head]]);
    }
}
```

Java:

```java
for (int i = 0; i < n; i++) {
    while (tail > head && i - deque[head] >= window) {
        head++;
    }
    while (tail > head && values[deque[tail - 1]] <= values[i]) {
        tail--;
    }
    deque[tail++] = i;
    if (i + 1 >= window) {
        out.append(values[deque[head]]);
    }
}
```

Python and C17 keep the same head/tail array model:

```python
for i in range(n):
    while tail > head and i - deque[head] >= k:
        head += 1
    while tail > head and values[deque[tail - 1]] <= values[i]:
        tail -= 1
    deque[tail] = i
    tail += 1
    if i + 1 >= k:
        maxima.append(values[deque[head]])
```

```c
for (size_t i = 0; i < count; ++i) {
    while (tail > head && i - deque[head] >= window) {
        ++head;
    }
    while (tail > head && values[deque[tail - 1]] <= values[i]) {
        --tail;
    }
    deque[tail++] = i;
    if (i + 1 >= window) {
        maxima[maxima_count++] = values[deque[head]];
    }
}
```

## Dry Run: `[1, 3, -1, -3, 5, 3, 6, 7]`, `k = 3`

Track the deque as indices with their values.

1. **i = 0, value 1.** Deque empty; push 0. Deque `[0(1)]`. Window incomplete.
2. **i = 1, value 3.** Back value 1 <= 3, pop 0. Push 1. Deque `[1(3)]`.
   Window incomplete.
3. **i = 2, value -1.** Back value 3 <= -1 is false. Push 2. Deque
   `[1(3), 2(-1)]`. First window ends; front is 3, output `3`.
4. **i = 3, value -3.** Front index 1: `3 - 1 = 2 < 3`, still in window. Back
   value -1 <= -3 false. Push 3. Deque `[1(3), 2(-1), 3(-3)]`. Output `3`.
5. **i = 4, value 5.** Front index 1: `4 - 1 = 3 >= 3`, pop front 1. Back
   index 3 value -3 <= 5, pop; back index 2 value -1 <= 5, pop. Push 4. Deque
   `[4(5)]`. Output `5`.
6. **i = 5, value 3.** Back value 5 <= 3 false. Push 5. Deque `[4(5), 5(3)]`.
   Output `5`.
7. **i = 6, value 6.** Front index 4: `6 - 4 = 2 < 3`, stays for now. Back
   index 5 value 3 <= 6, pop; back index 4 value 5 <= 6, pop. Push 6. Deque
   `[6(6)]`. Output `6`.
8. **i = 7, value 7.** Back index 6 value 6 <= 7, pop. Push 7. Deque `[7(7)]`.
   Output `7`.
9. **Result:** `3 3 5 5 6 7`.

For the duplicate case `[4, 4, 2, 4, 4, 4]` with `k = 3`, `<=` pops the older
4 when a newer 4 arrives, so the deque keeps only the freshest equal maximum.
The output is `4 4 4 4` either way.

## Proof: Correctness of the Monotonic Deque

:::proof title="Invariant of decreasing values and valid indices"
After processing index `i`, let the deque contain indices `d0 < d1 < ... < dm`.
The invariant has three parts: every `dj` lies in the window range
`[max(0, i - k + 1), i]`, values satisfy `a[d0] > a[d1] > ... > a[dm]` (strict
when popping `<=`), and `d0` is the index of the maximum value in the current
window (when the window is complete).

Expiration: before pushing `i`, all indices with `i - dj >= k` are removed
from the front. Since indices in the deque increase, expired indices form a
prefix. What remains is inside the current window.

Dominance removal: while the back value is at most `a[i]`, the back index `j`
is removed. For any future window that contains both `j` and `i` (and every
future window ends at `i' >= i`), `i` is to the right of `j` and has value at
least as large, so `j` can never be the unique or needed maximum. Removing it
cannot change the maximum. After the loop, either the deque is empty or its
back value is strictly greater than `a[i]`, so pushing `i` preserves strictly
decreasing values from front to back.

Maximum at front: the front is the largest value among all kept indices because
the values decrease from front to back. Any index not kept was either expired
(outside the window) or dominated by a later, larger or equal element still
eligible at the time of removal. The latest such dominator itself is either
still in the deque or was dominated by something yet newer and no smaller, so
the true maximum is represented in the deque. Therefore the front value equals
the window maximum when `i >= k - 1`, and all outputs are correct.

Termination and cost: each index is pushed once and removed at most once
(either from the back or the front), so the total number of deque operations is
at most `2n`. Combined with one pass over the array, the total time is `O(n)`
and the deque uses at most `O(n)` indices.
:::

## Edge Cases and Common Mistakes

:::callout title="Sliding-window-maximum pitfalls"
- **Removing expired indices too late.** Check the front against `i - k` before
  reporting; otherwise an old maximum that left the window can be printed.
- **Comparing values instead of indices.** Store indices so you can test
  expiration and handle duplicates; storing values loses position information.
- **Wrong comparison direction.** The deque must be decreasing from front to
  back; pop from the back while `a[back] <= a[i]`. Using `>=` keeps smaller
  values and breaks the front-is-maximum invariant.
- **Equal values with `<` versus `<=`.** Both give the same outputs when you
  pop smaller-or-equal (`<=`); if you pop only strictly smaller (`<`), equal
  values accumulate but still expire correctly. Be consistent.
- **Small window and `k > n`.** For `k = 1` each output is the element itself;
  for `k > n`, `k <= 0`, or empty input, print a newline and avoid indexing the
  deque.
- **Using a dynamic `pop(0)`.** Removing the front of a Python list or shifting
  an array is `O(k)`. Use head/tail counters over a preallocated array.
- **Output spacing.** Print spaces only between maxima, then exactly one
  trailing newline.
:::

:::advanced
## Amortized Deque Analysis

A common worry is that the `while` loop popping from the back could make the
algorithm quadratic. Count the operations instead of the loop iterations. Over
the entire scan, each index `0 .. n - 1`:

1. is appended to the deque exactly once when `i` equals that index;
2. is removed from the back at most once, because an index cannot be popped
   from the back twice; and
3. is removed from the front at most once, and only if it was not already
   removed from the back.

So the total number of pops across both ends is at most `n`, and the total
number of appends is exactly `n`. The outer loop runs `n` times. Summing the
cost of each iteration plus the total pops gives at most `3n` constant-time
deque operations, which is `Theta(n)` time in the worst case, not merely on
average. This is a classic amortized accounting argument: a single iteration
can pop many elements, but those elements had been pushed earlier and can
never be popped again.

The potential-function view makes the same bound formal. Let
`Phi = deque_size` before each step. A push increases potential by 1 while
popping `p` back elements decreases it by `p`. The actual work of an iteration
is `1 + p` (one push plus `p` pops, ignoring constant checks). Then
`actual + Delta Phi = (1 + p) + (1 - p) = 2`, a constant per iteration.
Summing over `n` iterations bounds total actual work by `2n - (Phi_final -
Phi_initial) <= 2n`, confirming `O(n)`.

The deque also exposes a recurrence for the exact worst-case operation count.
An array strictly increasing from left to right causes one pop per iteration
after the first, while a strictly decreasing array causes no back pops until
elements expire from the front after `k` steps. Both cases stay linear.

Compare alternatives under the same lens:

- **Brute force:** `Theta(n * k)` time, `Theta(1)` space. Fine when `k` is
  small (for example `k <= 10`).
- **Balanced tree or heap:** `Theta(n log k)` time with lazy deletion of
  expired indices; easier when you need order statistics other than the
  maximum, but heavier constants and `Theta(k)` memory.
- **Two-stack queue or block decomposition:** `O(sqrt(n))` per query unless
  augmented with prefix/suffix maxima; good when updates happen in the middle
  of a static array.
- **Sparse table:** `Theta(n log n)` preprocessing and `Theta(1)` per range
  maximum query, better when queries are arbitrary ranges or known offline,
  and the range is static.

A related but distinct pattern is a variable-width sliding window with a sum
or count constraint. There the window shrinks from the left based on a
predicate rather than a fixed `k`, but the deque logic for a maximum is the
same once you replace the fixed expiration check with the predicate. The
amortized argument survives because each index still enters and leaves at most
once.

When implementing the deque over a plain array with head/tail counters, note
that the tail pointer never exceeds `n` even if the deque empties and refills:
each push increments tail by one and each back pop decrements it, and tail is
always at most the number of pushes so far, which is at most `n`. Therefore no
circular wrapping is required for this problem, unlike the general queue-deque
chapter where pushes and pops can happen in arbitrary order.
:::

## Practice

Filter the **Sheet** tab by `queues/sliding-window-maximum` for window and deque
problems, then work through these drills:

- Run all eight cases in `tests.json`, including empty input, `k = 1`,
  `k = n`, duplicates, decreasing values, and `k > n`.
- Modify all four snippets to print both the maximum and its index for every
  window, deciding which index to report when duplicates tie.
- Solve the sliding window minimum by flipping the comparison so the deque is
  increasing from front to back.
- Compute the sum of window maxima modulo a large prime for a 200,000-element
  array and verify the runner finishes well under the time limit.
- Add a brute-force reference in Python for random small arrays and check that
  the deque output matches on a few hundred seeds.
