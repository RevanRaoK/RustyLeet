---
title: Interval Scheduling
volume: greedy
slug: greedy/interval-scheduling
summary: Select the most non-overlapping intervals by finishing time.
est_minutes: 14
advanced: false
---

## Why Interval Scheduling Matters

Many planning problems reduce to a single question: given a collection of time
windows, how many can you keep without any two overlapping? A lecture hall has one
room, a single machine can run one batch at a time, and a person can attend only one
meeting per slot. Each accepted interval blocks every later interval that starts
before it ends, so accepting an early-ending interval frees the calendar sooner than
accepting a longer one that starts at the same moment.

The natural greedy rule is "always take the interval that finishes earliest among
the remaining compatible candidates." It is simple enough to run on a paper
calendar, yet choosing the wrong sorting key such as "shortest interval first" or
"earliest start first" produces counterexamples immediately. This lesson shows why
finishing time is the right key, proves the rule with an exchange argument, and
traces the sort-and-sweep algorithm step by step.

Intervals are half-open: `[start, end)` means the activity occupies time from
`start` up to, but not including, `end`. Two intervals are compatible when the next
one starts at or after the previous one ends, so `[1, 4)` and `[4, 6)` fit together
without conflict. This convention matches real schedules where one meeting ends at
10:00 and the next begins at 10:00.

## Visual: Sort by Finish, Then Sweep

:::visualizer kind=array_1d title="Earliest-finish selection in motion"
:::

The visualizer processes six intervals in input order `[5, 7)`, `[1, 4)`, `[8, 9)`,
`[3, 5)`, `[0, 6)`, and `[5, 9)` across 29 steps. Because the array viewer holds
integers, each interval is stored as two adjacent cells: its `start`, then its
`end`. The first phase orders the pairs by finishing time, breaking ties by smaller
start. The `sorted` marker counts array cells in the sorted prefix, so it advances
in steps of two; the dashed pair compares the finish cells of two candidate
intervals, and the solid highlight marks the pair being placed.

The second phase sweeps left to right with the `scan` marker. The lower `aux` row
holds the selected intervals flattened into the same start-end encoding. At each
pair the algorithm consults the finish boundary of the last accepted interval: if
the new start is at least that boundary, the pair is appended to `aux`; otherwise it
is skipped. On this input the sweep selects `[1, 4)`, then skips `[3, 5)` and
`[0, 6)`, selects `[5, 7)`, skips `[5, 9)`, and finally selects `[8, 9)`, for a
total of three intervals. The finish boundary never moves backward, which is the
geometric reason the sweep is safe.

## Brute Force: Search Every Subset

The definition of the problem suggests checking every subset of intervals, keeping
only those whose intervals are pairwise disjoint, and taking the largest size.

```text
best = 0
for mask from 0 to (1 << n) - 1:
    if intervals in mask overlap each other:
        continue
    best = max(best, number of intervals in mask)
return best
```

With `n` intervals this examines `2^n` subsets, and checking overlap inside each
subset adds another factor. For `n = 30` that is over a billion subsets, far past
useful runtime. Even a dynamic-programming formulation that sorts intervals and
indexes predecessors still does more bookkeeping than necessary: the greedy rule
answers the same question with one sort and one pass.

The brute force is still useful as a correctness oracle for tiny random tests. If
you implement a greedy candidate and compare it against the subset search on all
small inputs, you catch sorting-key errors quickly.

## Bottleneck: Finishing Early Dominates All Other Keys

Why is earliest finish special? Suppose an interval `A` ends before any other
interval in the collection. Any schedule whose first chosen interval is some other
interval `B` can replace `B` with `A` without reducing the number of remaining
intervals: `A` finishes no later than `B`, so every interval that started after `B`
ended also starts after `A` ends. Replacing the first pick by the earliest finisher
never makes the rest of the calendar tighter.

Other intuitive keys fail:

- **Earliest start first.** Consider `[0, 10)`, `[1, 2)`, `[2, 3)`. Taking the
  earliest start picks the long interval and blocks both short ones, leaving one
  interval instead of two.
- **Shortest interval first.** Consider `[0, 3)`, `[3, 6)`, and `[2, 4)`. The
  middle interval has length 2 and is shorter than both length-3 intervals, but it
  straddles their shared boundary at 3 and overlaps both. Shortest-first takes only
  `[2, 4)` and blocks the other two, while earliest finish takes `[0, 3)` then
  `[3, 6)` for two intervals.

The bottleneck in all naive attempts is considering combinations. Earliest finish
turns the global packing question into a local comparison: only the finish time of
the last accepted interval matters for deciding the next one.

## Optimal: Earliest Finish First

Sort the intervals by `(end, start, original index)` ascending. Initialize the
finish boundary to "none". Walk the sorted list and accept an interval exactly when
it is the first interval or its start is at least the current boundary. Update the
boundary to the accepted interval's end.

```text
order = intervals sorted by (end, start, index)
chosen = []
boundary = none
for iv in order:
    if boundary is none or iv.start >= boundary:
        chosen.append(iv)
        boundary = iv.end
return chosen
```

Sorting costs `O(n log n)` time. The sweep visits each interval once, so total time
is `O(n log n)` and the chosen list needs `O(n)` space in the worst case (or `O(1)`
extra beyond the input if you only need the count and can ignore output). The
explicit tie-break by start and then original index only makes the printed output
deterministic; it does not change the maximum count, because intervals with equal
finish time cannot both be chosen unless one has zero length, and the problem
assumes `start < end`.

## Code in Four Languages

All four snippets read `n` followed by `n` pairs `start end`, one interval per
pair (whitespace separated, so line breaks are flexible). They print the number of
selected intervals on the first line, then each selected `start end` on its own
line in selection order. For `n = 0`, only `0` followed by a newline is printed.

- **C++20** (`solution.cpp`): an `Interval` struct with `std::int64_t` endpoints,
  `std::sort` with a comparator that checks end, start, then index, and a chosen
  vector.
- **C17** (`solution.c`): a `malloc`ed array of `Interval` structs, `qsort` with
  three-level comparison, and matching `malloc` for the chosen array, both freed
  before return. Endpoints use `int64_t` and `PRId64`/`SCNd64`.
- **Python 3.12+** (`solution.py`): tuples `(start, end, index)` sorted with an
  explicit key tuple, then a linear sweep building the output lines.
- **Java** (`Solution.java`): a single `public class Solution` that parses all
  tokens with buffered input, sorts an `Integer[]` index array using `long`
  endpoint arrays, and builds output with `StringBuilder`.

The sweep is the same in every language. C++20:

```cpp
for (const Interval& iv : intervals) {
    if (!has_last || iv.start >= last_end) {
        chosen.push_back(iv);
        last_end = iv.end;
        has_last = true;
    }
}
```

C17:

```c
for (size_t i = 0; i < n; ++i) {
    if (!has_last || intervals[i].start >= last_end) {
        chosen[count++] = intervals[i];
        last_end = intervals[i].end;
        has_last = true;
    }
}
```

Python 3.12+:

```python
for start, end, _index in intervals:
    if not has_last or start >= last_end:
        chosen.append((start, end))
        last_end = end
        has_last = True
```

Java:

```java
for (int i = 0; i < n; i++) {
    int idx = order[i];
    if (!hasLast || starts[idx] >= lastEnd) {
        chosen[count++] = idx;
        lastEnd = ends[idx];
        hasLast = true;
    }
}
```

## Dry Run: Six Overlapping Intervals

Use the visualizer input in the order given: `[5, 7)`, `[1, 4)`, `[8, 9)`,
`[3, 5)`, `[0, 6)`, `[5, 9)`.

1. **Sort by finish.** Finishing times are 7, 4, 9, 5, 6, 9. Ordering by
   `(end, start)` gives `[1, 4)` (end 4), `[3, 5)` (end 5), `[0, 6)` (end 6),
   `[5, 7)` (end 7), `[5, 9)` (end 9, start 5), and `[8, 9)` (end 9, start 8).
   The last two swap relative to input order because their finish ties are broken
   by the smaller start.
2. **Sweep `[1, 4)`.** It is the first candidate, so accept it. Boundary becomes
   `4`.
3. **Sweep `[3, 5)`.** Start `3` is less than boundary `4`, so it overlaps the
   accepted interval; skip it.
4. **Sweep `[0, 6)`.** Start `0` is less than `4`; skip it.
5. **Sweep `[5, 7)`.** Start `5 >= 4`, so accept; boundary becomes `7`.
6. **Sweep `[5, 9)`.** Start `5 < 7`; skip it.
7. **Sweep `[8, 9)`.** Start `8 >= 7`, so accept; boundary becomes `9`.

The accepted count is `3`, and the program prints:

```text
3
1 4
5 7
8 9
```

The trace records 15 comparison steps during the ordering phase, 6 placement steps
that grow the sorted prefix from 0 to 12 cells, 6 sweep steps, and one summary step.
Notice that skipping `[0, 6)` matters even though it starts earlier than `[1, 4)`:
the boundary is determined by the accepted interval's finish, not by how early an
unaccepted interval begins.

## Proof: Exchange Argument and Induction

:::proof title="Earliest finish maximizes the number of compatible intervals"
Claim: for any finite set of half-open intervals with `start < end`, the
sort-by-finish sweep selects a maximum-size pairwise compatible subset.

Let `A` be an interval with the smallest ending time among all intervals. (If
several tie, any one works; our tie-break picks the one with smallest start.)

First exchange lemma: there exists an optimal solution that contains `A`. Take any
optimal compatible subset `O`. If `O` is empty, `A` alone is at least as good and
compatible. Otherwise let `B` be the interval in `O` with the smallest end time.
Because `A` has minimum end over all intervals, `end(A) <= end(B)`. Replace `B`
with `A` in `O`. All other intervals in `O` start at or after `end(B)`. Since
`end(A) <= end(B)`, every other interval also starts at or after `end(A)`.
Thus `A` is compatible with every other interval of `O`, and `O' = (O - {B}) ∪
{A}` is feasible with the same size. So some optimum contains the first greedy
choice.

Now apply induction on the number of intervals. After accepting `A`, every interval
compatible with `A` must start at or after `end(A)`. Let `R` be that remaining set.
Any optimal solution containing `A` consists of `A` plus a feasible subset of `R`,
and the claim restricted to `R` says our sweep recursively selects a maximum subset
of `R`. Therefore the total count `1 + OPT(R)` is optimal.

Finally, the sweep's boundary check matches this recursion exactly: because the
intervals are sorted by finish, the first interval not skipped after accepting `A`
is the earliest-finishing interval whose start is at least `end(A)`, which is the
same interval the induction would choose next. By induction on the number of
accepted intervals, the sweep returns an optimal set.
:::

## Edge Cases and Common Mistakes

:::callout title="Interval scheduling traps"
- **Closed versus half-open.** This chapter treats intervals as `[start, end)`, so
  `start == boundary` is allowed. If the statement uses closed intervals `[start,
  end]`, a meeting ending at 10:00 conflicts with another starting at 10:00; change
  the check to `start > boundary` consistently everywhere.
- **Sorting by start or length.** Both fail. Always sort by finish time.
- **Updating the boundary on skipped intervals.** The boundary must move only when
  an interval is accepted. Updating it on every visited interval silently rejects
  valid later choices.
- **Ties on finish time.** Equal finishes give the same maximum count, but output
  order differs across languages unless the comparator includes start and original
  index. Our snippets include both so stdout is identical.
- **Empty input.** `n = 0` must print `0` and nothing else. Do not crash reading a
  first interval that does not exist.
- **Negative timestamps.** Intervals before time zero are valid; only relative
  order matters. Use signed 64-bit integers and initialize the boundary only when
  the first interval is accepted, not to zero, or every negative-start interval
  will be mishandled.
- **Zero-length intervals.** The protocol assumes `start < end`. If zero-length
  intervals were allowed, every such interval would be compatible with itself and
  the tie rules would need an extra policy; document the domain instead of guessing.
- **Overflow in comparator subtraction.** As in the previous chapter, compare with
  `<` branches instead of returning `a.end - b.end` in C.
:::

## Practice

Use the **Sheet** tab and filter by tags such as interval scheduling, greedy
sorting, and calendar overlap. Attempt these exercises after reproducing the
exchange proof on your own.

- Reimplement the sort-and-sweep in all four languages, then verify the eight cases
  in `tests.json`, including the touching-boundary case `[0, 2)`, `[2, 4)`,
  `[4, 6)` that selects all three intervals.
- Modify the program to also print how many intervals were skipped, and check that
  the trace's narration agrees with the boundary updates.
- Solve the variant where each interval has a weight and the goal is maximum total
  weight of compatible intervals. Explain why the simple earliest-finish rule no
  longer works and derive a dynamic program over sorted intervals with predecessor
  lookups.
- Solve the "minimum number of rooms" variant where all intervals must be assigned
  to rooms. Compare the sweep-line algorithm using a min-heap of end times with the
  greedy selection in this lesson.
- Construct a small input where earliest finish and shortest interval produce
  different counts, then run both against a subset brute force to confirm which is
  optimal.
