---
title: Merge Intervals
volume: greedy
slug: greedy/merge-intervals
summary: Sort by start, then sweep and combine overlapping ranges.
est_minutes: 14
advanced: false
---

## Why Merge Intervals Matters

Calendars, numeric ranges, memory segments, and coverage windows all arrive as
lists of intervals that may overlap. Before you can count free gaps, check coverage,
or send a compact summary, you often need to collapse the list into disjoint merged
ranges. The output should be as small as possible and ordered left to right.

Merging is another greedy sweep. Sort by starting point so that any interval that
could possibly overlap the current group arrives next. Keep one open merged
interval and compare each incoming interval's start against its end. Because starts
are nondecreasing, once an incoming start passes the open end, no later interval can
ever reach back across the gap, so the group can be finalized safely.

This chapter uses closed intervals `[start, end]` with `start <= end`. Two intervals
overlap or touch when the next start is less than or equal to the current end, so
`[1, 3]` and `[3, 5]` merge into `[1, 5]`. Point intervals such as `[8, 8]` are
allowed and merge with any interval that reaches or crosses 8. Contrast this with
the interval scheduling chapter, where touching half-open intervals stayed separate;
always confirm whether the problem's intervals include their endpoints.

## Visual: Sorting and Sweeping the Ranges

:::visualizer kind=array_1d title="Merging six closed intervals"
:::

The visualizer takes six intervals in scrambled input order: `[6, 8]`, `[1, 4]`,
`[0, 6]`, `[9, 11]`, `[3, 5]`, and `[10, 12]`. Each interval occupies two adjacent
cells of the array, its start followed by its end. Across 29 steps the first phase
sorts the pairs by start, breaking ties by end. The `sorted` marker counts cells in
the sorted prefix, moving by two per placed interval; the dashed pair highlights
the start cells being compared.

The sweep phase uses the `scan` marker and a lower `aux` row that holds the merged
output in the same flattened encoding. `[0, 6]` opens the first group; `[1, 4]` and
`[3, 5]` fall inside it and change nothing; `[6, 8]` touches at 6 and extends the
open end to 8; then `[9, 11]` starts a new group after the gap; `[10, 12]` overlaps
it and stretches the end to 12. In the trace, the continue/extend branches are
visible in the step variables and the `aux` row changes only when a range opens or
its right end grows.

Notice the gap between 8 and 9. The sweep does not need to revisit `[0, 6]` or
`[6, 8]` once `[9, 11]` lands past 8: sorted starts guarantee all future intervals
begin at 9 or later, so no future range can connect back to the first group.

## Brute Force: Repeated Pairwise Merging

A direct approach repeatedly scans for any two intervals that overlap, replaces
them with their union, and restarts until no overlapping pair remains.

```text
current = copy of intervals
while true:
    found = false
    for i in current:
        for j after i in current:
            if i.start <= j.end and j.start <= i.end:
                replace i and j with [min(start), max(end)]
                found = true
                break loops
    if not found:
        break
return current sorted by start
```

This terminates because every merge reduces the interval count by one, so it is
correct and easy to reason about. The cost is the problem: each pass can scan
`O(n^2)` pairs, and up to `n - 1` merges can happen, giving `O(n^3)` time in the
worst case with naive restart logic. Even a single sorting pass followed by
repeated insertion is far cheaper than repeatedly searching all pairs.

## Bottleneck: Unsorted Order Hides the Open Group

The core difficulty is that overlapping intervals may be scattered through the
input. Without sorting, you cannot tell whether an interval that starts before the
current group's end still exists later in the list. The repeated-pair brute force
compensates by rescanning everything after every union.

Sorting by start removes that uncertainty. Suppose the intervals are ordered by
nondecreasing `start`. When processing interval `i`, every later interval `j > i`
has `start[j] >= start[i]`. If `start[i] > current_end`, then `start[j] >= start[i]
> current_end` as well, so no later interval can overlap the open group. That single
inequality lets the algorithm finalize the group and never look back.

A subtle second bottleneck is updating the open end. A merged group's right edge
must be the maximum end seen so far, not the most recent interval's end. Input
`[0, 10]`, `[1, 2]`, `[3, 4]` shows why: after `[1, 2]` is absorbed, the group end
must remain 10, otherwise `[3, 4]` would look disjoint.

## Optimal: Sort by Start, Sweep Left to Right

Sort intervals by `(start, end, original index)`. Maintain a list of merged ranges.
For each interval:

- If the merged list is empty or the interval starts strictly after the last merged
  end, append a new merged range.
- Otherwise the interval overlaps or touches the last range; set its end to
  `max(last_end, interval.end)`.

```text
order = intervals sorted by (start, end, index)
merged = []
for start, end in order:
    if merged is not empty and start <= merged[-1].end:
        merged[-1].end = max(merged[-1].end, end)
    else:
        merged.append([start, end])
return merged
```

Sorting dominates at `O(n log n)` time, and the sweep is `O(n)`. The merged output
takes `O(n)` space in the worst case when no intervals overlap; the index tie-break
does not affect the resulting ranges because equal starts with different ends merge
into the larger end regardless of order, but it keeps output ordering predictable
for duplicate intervals.

## Code in Four Languages

All four snippets read `n` followed by `n` pairs `start end` (whitespace
separated). They print the number of merged ranges on the first line, then each
range as `start end` on its own line. Input `n = 0` prints `0` followed by a
newline.

- **C++20** (`solution.cpp`): a struct of two `std::int64_t` endpoints plus an
  index, sorted with `std::sort`, and a `std::vector<Interval>` for the output where
  the back element's end is updated in place.
- **C17** (`solution.c`): `malloc`ed input and output arrays of `Interval` structs,
  `qsort` with a full `(start, end, index)` comparator, and cleanup on every path.
- **Python 3.12+** (`solution.py`): a list of `(start, end, index)` tuples sorted
  by a key tuple, then a list of mutable `[start, end]` pairs for merged ranges.
- **Java** (`Solution.java`): a single `public class Solution` that parses tokens
  with buffered input, sorts `Integer[]` indices, and maintains parallel
  `mergedStarts`/`mergedEnds` arrays.

The merge step is the same shape everywhere. C++20:

```cpp
for (const Interval& iv : intervals) {
    if (!merged.empty() && iv.start <= merged.back().end) {
        if (iv.end > merged.back().end) {
            merged.back().end = iv.end;
        }
    } else {
        merged.push_back(iv);
    }
}
```

C17:

```c
for (size_t i = 0; i < n; ++i) {
    if (count > 0 && intervals[i].start <= merged[count - 1].end) {
        if (intervals[i].end > merged[count - 1].end) {
            merged[count - 1].end = intervals[i].end;
        }
    } else {
        merged[count++] = intervals[i];
    }
}
```

Python 3.12+:

```python
for start, end, _index in intervals:
    if merged and start <= merged[-1][1]:
        if end > merged[-1][1]:
            merged[-1][1] = end
    else:
        merged.append([start, end])
```

Java:

```java
for (int i = 0; i < n; i++) {
    int idx = order[i];
    if (count > 0 && starts[idx] <= mergedEnds[count - 1]) {
        if (ends[idx] > mergedEnds[count - 1]) {
            mergedEnds[count - 1] = ends[idx];
        }
    } else {
        mergedStarts[count] = starts[idx];
        mergedEnds[count] = ends[idx];
        count++;
    }
}
```

## Dry Run: Scrambled Input to Two Ranges

Take the visualizer's input order: `[6, 8]`, `[1, 4]`, `[0, 6]`, `[9, 11]`,
`[3, 5]`, `[10, 12]`.

1. **Sort by start.** Comparing starts gives the order `[0, 6]`, `[1, 4]`,
   `[3, 5]`, `[6, 8]`, `[9, 11]`, `[10, 12]`. Notice that `[6, 8]` was first in
   the input and ends up fourth.
2. **Process `[0, 6]`.** No merged range exists yet, so open `[0, 6]`.
3. **Process `[1, 4]`.** Start `1 <= 6`; it overlaps the open range. Its end `4`
   is no larger than `6`, so the merged end stays `6`.
4. **Process `[3, 5]`.** Start `3 <= 6`; absorbed similarly, end stays `6`.
5. **Process `[6, 8]`.** Start `6 <= 6` counts as touching under closed-interval
   semantics, and end `8 > 6`, so the open range extends to `[0, 8]`.
6. **Process `[9, 11]`.** Start `9 > 8`, so the first group closes and `[9, 11]`
   opens a new range.
7. **Process `[10, 12]`.** Start `10 <= 11`; its end `12 > 11` extends the range
   to `[9, 12]`.

Two ranges remain, so the output is:

```text
2
0 8
9 12
```

The trace's ordering phase uses 15 comparisons and 6 placements; the sweep uses 6
steps, including two no-op absorptions where the incoming end was already inside
the open range. Tracking the open end correctly is the whole game: if step 5 had
replaced end `6` with `8` only by accident or if step 3 had set the end to `4`, the
final interval count would be wrong.

## Proof: Sweep Invariant and Optimality

:::proof title="The sweep outputs exactly the union as disjoint sorted ranges"
Claim: after sorting by start and running the sweep, the output ranges are sorted,
pairwise disjoint with positive gaps (under closed semantics no shared endpoints
among separate ranges), and their union equals the union of all input intervals.

Loop invariant: at the start of iteration `i`, the merged list holds disjoint
sorted ranges whose union equals the union of the first `i` sorted intervals (or is
empty when `i = 0`). Base case `i = 0` is vacuous.

Inductive step: let the next interval be `[s, e]`. If the merged list is empty,
appending `[s, e]` preserves the invariant trivially. Otherwise let `[L, R]` be the
last merged range.

- Case `s > R`: because intervals are sorted by start, every previously processed
  range ends at or before `R` (the merged list is ordered), and `s > R` means the
  new interval shares no point with any earlier range. Appending `[s, e]` keeps
  disjointness and sortedness, and the union grows by exactly the new interval.
- Case `s <= R`: every point of `[s, e]` is in `[L, R] ∪ [s, e]`, and because
  `s <= R` those two closed ranges overlap at least at `R` when `s <= R` and `e >=
  s`; their union is `[L, max(R, e)]`. Replacing `[L, R]` by `[L, max(R, e)]`
  leaves the total union unchanged and preserves disjointness from the earlier
  ranges because the last range's left endpoint `L` did not change and all earlier
  ranges end strictly before `L`.

In both cases the invariant holds for `i + 1`. After all `n` intervals are
processed, the merged list covers exactly the input union. Because the algorithm
never splits an interval and only appends a range when no earlier processed range
can reach it, the output is precisely the minimal sorted list of disjoint closed
ranges representing that union. Termination is immediate: the loop advances by one
interval per step.
:::

## Edge Cases and Common Mistakes

:::callout title="Merge interval pitfalls"
- **Using the wrong end when extending.** Always take `max(current_end, new_end)`.
  A contained interval with a smaller end must not shrink the open range; test case
  `nested` and the three-interval trace sequence catch this.
- **Closed versus half-open touching.** Closed intervals `[1, 3]` and `[3, 5]`
  merge because `start <= end`. Half-open intervals `[1, 3)` and `[3, 5)` do not
  overlap and would use `start < end_end` to merge only on strict overlap. Pick one
  convention from the problem statement and document it.
- **Forgetting the final range.** If you only emit a range when the next one is
  disjoint, remember to append the last open group at the end of the sweep.
- **Empty input.** With `n = 0` there is no open group; print only the count line
  `0`. Do not index into an empty array.
- **Point intervals and duplicates.** `[8, 8]` touching `[6, 8]` merges to `[6, 8]`.
  Duplicate intervals merge into one copy. Our `(start, end, index)` sort key keeps
  processing deterministic even when duplicates are present.
- **Sorting only by end.** Sorting by start is what guarantees that no future
  interval can overlap an already finalized group. Sorting by end can interleave
  ranges and break the one-pass invariant.
- **Signed 64-bit endpoints.** Negative coordinates are common with offsets and
  timestamps before an origin. Use signed 64-bit values and never initialize an
  open range's end to zero before processing the first interval.
- **Formatting.** Each range prints on its own line with a single space between
  start and end, and the first line is the count. Extra blank lines fail exact-byte
  tests.
:::

## Practice

Use the **Sheet** tab and filter for interval merging, sweep-line, and coverage
problems. Try the exercises below once you can explain why sorting by start is
sufficient.

- Reimplement the algorithm in all four languages, then run all eight cases in
  `tests.json`, including the touching chain and the negative-coordinate chain.
- Write a variant that also inserts a new interval into an already merged list
  without re-sorting everything, and argue its complexity in terms of the number of
  existing ranges.
- Solve "insert one interval and report how many existing ranges it absorbs" on top
  of the merged list. Use binary search to locate the first range that could
  overlap, then explain why only a contiguous block of ranges can be affected.
- Adapt the sweep to half-open intervals and confirm on `[1, 3)` and `[3, 5)` that
  the output keeps them separate. Then state the single comparison that changes.
- Consider merging intervals on a circle where the first and last ranges may wrap
  around and touch. Explain why a linear sweep alone is not enough and how time
  splitting or a doubled array resolves the wrap-around case.
