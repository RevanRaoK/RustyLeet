---
title: Pattern Checklist
volume: revision
slug: revision/pattern-checklist
summary: Map problem signals to the right data structure and algorithmic pattern quickly.
est_minutes: 12
advanced: false
---

## Why a Pattern Checklist Matters

Interview time disappears quickly when you start coding before classifying the
problem. A short checklist converts clues in the statement into candidate
patterns: input order, required output shape, repeated queries, constraints,
and whether the data changes. The goal is not memorizing solution code; it is
recognizing which invariant or data structure turns an expensive scan into a
bounded search.

This revision chapter is still a working code lesson. The reference snippet is
a boundary search: given a sorted array and a target, report the first index
whose value is at least the target, or `n` if every value is smaller. That is
the lower-bound query, and it is one of the highest-yield patterns to
implement from memory because off-by-one errors show up immediately.

Input format: first line `n`, second line `n` sorted integers (omitted or blank
when `n` is zero), third line the target. Output is one integer on its own
line: the lower-bound index.

## Visual: Lower Bound by Shrinking the Window

:::visualizer kind=array_1d title="Lower bound for target 12"
:::

The visualizer plays the trace for the sorted array
`[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 12, 12, 14]` with target `12`. There are
10 steps. The marker `sorted` is always 14 because the whole array is sorted;
`l` and `r` are the inclusive bounds, `mid` is the probed index, and `ans`
appears once a candidate has been recorded. The solid active highlight sits on
the midpoint being examined.

The first probe lands at index 6 with value 7. Since `7 < 12`, no index at or
left of 6 can be the first value at least 12, so `l` jumps to 7. The next probe
at index 10 finds value 12, records `ans = 10`, and shrinks the right bound to
9 to look for an even earlier occurrence. Probing index 8 sees 9, then probing
index 9 sees 10, and both push `l` rightward. When `l` passes `r`, the loop
ends and the recorded answer 10 is final. This is the first of the three
duplicate 12s, which is exactly what a lower-bound search must return.

## Brute Force: Scan Until the First Match

The direct solution walks from index 0 upward and returns the first index `i`
with `a[i] >= target`, or `n` if none exists. On a sorted array this is
obviously correct: once the scan stops, every earlier value has been checked
and found below target. Its cost is `O(n)` time and `O(1)` extra space.

A linear scan is not wrong; it is just the wrong default when the array is
sorted and queries repeat. For one query on a tiny array, the constant factor
favors the scan. For `q` queries on `n = 10^5` values, repeated scans cost up
to `10^10` comparisons, while binary search needs about `17 * q` comparisons.
The sorted order is information you already paid to obtain; ignoring it is the
real waste.

## Bottleneck: Discarding Only One Element per Comparison

Each comparison in a linear scan rules out a single array position. Binary
search uses the sorted order to rule out roughly half of the remaining
interval at once. If the midpoint value is strictly below the target, then the
entire left half is below the target as well, by monotonicity. If the midpoint
value is at least the target, then the answer cannot lie to the right of the
midpoint: every index greater than `mid` is also at least the answer's value
bound, so searching left is sufficient to find the earliest qualifying index.

The failure modes are not conceptual but boundary-related. Using a half-open
interval with `while (lo < hi)` is elegant but requires deciding whether the
returned position is `lo` and whether `mid` rounds down; using an inclusive
interval with `while (lo <= hi)` needs an explicit `answer` variable. Mixing
the two conventions produces infinite loops, missed elements, or wrong results
on duplicate values. The snippet chooses the inclusive form and keeps an
`answer` initialized to `n`, which handles an all-too-small target without
special cases.

## Optimal: Inclusive Binary Search With a Candidate Answer

Maintain `lo = 0`, `hi = n - 1`, and `answer = n`. While `lo <= hi`, compute
the guarded midpoint `mid = lo + (hi - lo) / 2`. If `a[mid] < target`, every
index up to `mid` is too small, so set `lo = mid + 1`. Otherwise `a[mid]` is
eligible, so record `answer = mid` and shrink the right side with
`hi = mid - 1`. When the window is empty, `answer` is the smallest qualifying
index or `n`.

The guarded midpoint avoids overflow in fixed-width integer languages where
`lo + hi` could wrap for very large indices. The loop runs at most
`floor(log2 n) + 1` iterations, so time is `O(log n)` and extra space is
`O(1)`. This is optimal in the comparison model for searching a sorted array.

Use this table as a quick first-pass classifier before writing code:

| Signal in the statement | First pattern to consider |
| --- | --- |
| Sorted array, first/last true predicate, boundary | Binary search with a clear invariant |
| Next greater or previous smaller element | Monotonic stack |
| Shortest path in an unweighted grid or graph | BFS with a visited set |
| Overlapping intervals, meeting rooms, merge ranges | Sort by start or end, then sweep |
| Many range-sum queries, immutable values | Prefix sums |
| Contiguous window with nonnegative weights | Sliding window with two pointers |
| Top or bottom `k` values in a stream | Bounded heap |
| All subsets, permutations, partitions, paths | Backtracking with undo |
| Ordering tasks with prerequisites | Topological sort |
| Repeated connectivity merges or cycle checks | Disjoint set union |
| Optimal value with overlapping subproblems | Dynamic programming with a state definition |

## Code in Four Languages

All four snippets read `n`, then `n` sorted integers, then the target, and
print the lower-bound index. They share the inclusive window and the guarded
midpoint.

- **C++20** (`solution.cpp`): 64-bit `std::int64_t` bounds and values so index
  arithmetic cannot overflow; portable standard headers only.
- **C17** (`solution.c`): `int64_t` values allocated only when `n > 0`, paired
  with `free` before every return.
- **Python 3.12+** (`solution.py`): annotated function and list, integer floor
  division for the midpoint.
- **Java** (OpenJDK 17–25+): iterative `lowerBound` helper with `int` indices
  and `long[]` values.

The core loop in each language:

C++20:

```cpp
std::int64_t lo = 0;
std::int64_t hi = n - 1;
std::int64_t answer = n;
while (lo <= hi) {
    std::int64_t mid = lo + (hi - lo) / 2;
    if (values[static_cast<std::size_t>(mid)] < target) {
        lo = mid + 1;
    } else {
        answer = mid;
        hi = mid - 1;
    }
}
```

C17:

```c
int64_t lo = 0;
int64_t hi = n - 1;
int64_t answer = n;
while (lo <= hi) {
    int64_t mid = lo + (hi - lo) / 2;
    if (values[mid] < target) {
        lo = mid + 1;
    } else {
        answer = mid;
        hi = mid - 1;
    }
}
```

Python 3.12+:

```python
lo = 0
hi = len(values) - 1
answer = len(values)
while lo <= hi:
    mid = lo + (hi - lo) // 2
    if values[mid] < target:
        lo = mid + 1
    else:
        answer = mid
        hi = mid - 1
```

Java:

```java
int lo = 0;
int hi = values.length - 1;
int answer = values.length;
while (lo <= hi) {
    int mid = lo + (hi - lo) / 2;
    if (values[mid] < target) {
        lo = mid + 1;
    } else {
        answer = mid;
        hi = mid - 1;
    }
}
```

## Dry Run: Lower Bound of 12

Array: `[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 12, 12, 14]`, `n = 14`,
`target = 12`. Start with `lo = 0`, `hi = 13`, `answer = 14`.

1. `mid = 0 + (13 - 0) / 2 = 6`. `a[6] = 7 < 12`, so set `lo = 7`.
2. `mid = 7 + (13 - 7) / 2 = 10`. `a[10] = 12 >= 12`, so set
   `answer = 10` and `hi = 9`.
3. `mid = 7 + (9 - 7) / 2 = 8`. `a[8] = 9 < 12`, so set `lo = 9`.
4. `mid = 9 + (9 - 9) / 2 = 9`. `a[9] = 10 < 12`, so set `lo = 10`.
5. Now `lo = 10 > hi = 9`, so the loop stops and the answer is `10`.

Four probes took ten trace steps including the initial and final snapshots. If
the target were `11`, the same probes would leave `answer = 10`. If the target
were `15`, the probes would be indices 6, 10, 12, and 13 (values 7, 12, 12, and
14, all below 15), so `answer` would remain `14`, meaning insertion after the
last element. If the target were `0`, every probe would take the `else` branch,
record a smaller `answer`, and shrink `hi`, ending with `answer = 0`.

## Proof: Invariant and Termination

:::proof title="Binary-search invariant"
At the start of every loop iteration, the following three facts hold:
(1) every index `i < lo` satisfies `a[i] < target`;
(2) every index `i > hi` and `i < n` satisfies `a[i] >= target`; and
(3) `answer` is the smallest index in `(hi, n]` (where `n` represents "no
such index") with `a[answer] >= target`, or `n` if no such index has been
seen yet.

Initialization: `lo = 0` makes (1) vacuous; `hi = n - 1` makes (2) vacuous;
`answer = n` satisfies (3) as the sentinel.

Preservation: let `mid = lo + (hi - lo) / 2`, so `lo <= mid <= hi` whenever
the loop body runs. If `a[mid] < target`, by sortedness every index
`i <= mid` has `a[i] <= a[mid] < target`, so updating `lo = mid + 1` preserves
(1) and leaves (2) and (3) unchanged. If `a[mid] >= target`, then any index strictly
greater than `mid` cannot be the smallest qualifying index because `mid`
itself qualifies, so setting `hi = mid - 1` preserves (2). Setting
`answer = mid` preserves (3): the old answer was at least `mid + 1` (or the
sentinel `n`), so every index in `[mid + 1, n]` is at least the old answer, and
`mid` is now the smallest qualifying index in `(hi, n]`.

Termination: each iteration changes either `lo` to `mid + 1 > lo` or `hi` to
`mid - 1 < hi`, so the integer interval length strictly decreases; the loop
halts with `lo = hi + 1`. At that point all indices `i < lo` are below target
by (1), and `answer` is the smallest qualifying index in `(hi, n] = [lo, n]`
by (3). Hence `answer` is exactly the first index with `a[i] >= target`, or `n`
if none exists. The guarded midpoint computes the same floor value as
`(lo + hi) / 2` for nonnegative bounds without risking overflow.
:::

## Edge Cases and Common Mistakes

:::callout title="Boundary traps to check before coding"
- **Empty array.** `n = 0` means `hi = -1`, so the loop never runs and the
  answer must be `0`. Initialize `answer = n` and do not use unsigned index
  variables that underflow when subtracting one.
- **Target below every element.** Every probe takes the `else` branch and
  shrinks `hi`; the answer must become 0.
- **Target above every element.** Every probe takes the `if` branch; the
  answer must remain `n`, not `-1` or the last index.
- **Duplicates.** With three copies of 12, the loop must keep shrinking `hi`
  after seeing a match. Returning immediately on equality would find an
  arbitrary copy instead of the first one.
- **Off-by-one updates.** Writing `lo = mid` or `hi = mid` with an inclusive
  loop causes an infinite loop when `lo == hi`. Move past the probed index.
- **Midpoint overflow.** Use `lo + (hi - lo) / 2` in C, C++, and Java instead
  of `(lo + hi) / 2`.
- **Unsorted input.** The half-elimination argument depends on sorted order.
  Confirm the precondition or sort first at `O(n log n)`.
- **Built-in shortcut mismatch.** Language library lower-bound functions often
  use half-open ranges; if you call one, verify its contract on empty input and
  duplicates rather than assuming it matches an inclusive implementation.
- **Output format.** Print exactly one integer and a newline, including `0` for
  an empty array.
:::

## Practice

Open the **Sheet** tab and filter by the `revision` volume or the chapter
`revision/pattern-checklist` for mixed drills. Use the checklist before writing
code on each one.

- Derive `upper_bound` (first index strictly greater than target) from the
  lower-bound code and test both on arrays containing duplicates.
- Implement "first true" search over a monotonic predicate function instead of
  array values, keeping the same invariant and proof.
- Write a `count_less_or_equal` query using lower and upper bounds in two
  calls, then check its result against a linear count on random sorted arrays.
- Take five problems from the sheet covering a stack, a heap, a graph, a grid,
  and dynamic programming; identify the signal from the table above before
  opening the editorial.
- Run all eight local runner cases for this chapter, paying attention to empty
  input, duplicates, and targets outside the value range.
