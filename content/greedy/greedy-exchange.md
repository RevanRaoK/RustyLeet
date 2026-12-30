---
title: Greedy Exchange
volume: greedy
slug: greedy/greedy-exchange
summary: Prove greedy choices with exchange arguments before trusting local decisions.
est_minutes: 16
advanced: false
---

## Why Greedy Exchange Matters

A greedy algorithm builds an answer one decision at a time and never reconsiders.
That is attractive because it is usually short and fast, but it is also dangerous:
a local preference can quietly destroy global optimality. The exchange argument is
the standard tool for checking whether a greedy rule is safe. You take an optimal
schedule that disagrees with the greedy choice, swap its first conflicting decision
for the greedy one, and show the total cost does not get worse. Repeating the swap
turns any optimum into the greedy output.

This lesson uses one of the cleanest exchange proofs in scheduling: single-machine
job sequencing that minimizes the sum of completion times. You are given job
durations. All jobs are available at time zero and one job runs at a time. Finishing
a job earns a completion time equal to the total elapsed processing so far; the goal
is to make the sum of those completion times as small as possible. The greedy rule
"run the shortest remaining job first" sounds obvious, and this time it is provably
optimal.

The lesson also sharpens the habit behind that rule. Whenever you propose a greedy
choice, ask which optimal solution disagrees with it and whether exchanging one item
keeps feasibility and improves or preserves the objective. If the exchange always
works, the greedy algorithm is correct; if you cannot build the exchange, look for a
counterexample before shipping the code.

## Visual: Building the Shortest-First Schedule

:::visualizer kind=array_1d title="Shortest processing time in motion"
:::

The visualizer works through the six durations `[7, 2, 5, 1, 4, 3]` in 28 steps.
The upper row is the duration array. The first phase repeatedly finds the smallest
remaining duration and moves it into the next slot of a growing sorted prefix, which
the `sorted` marker tracks. A dashed comparison pair marks the current minimum
candidate and the value being inspected; the solid highlight marks the value that
lands in the next sorted position. The snippets delegate ordering to the standard
sort with an explicit original-index tie-break, so the selection-style animation is
a visible model of how the ordering is established rather than a line-for-line
mirror of the library routine.

After the array reads `[1, 2, 3, 4, 5, 7]`, the `scan` pointer walks left to right.
The lower `aux` row collects completion times `1, 3, 6, 10, 15, 22`; adding that
prefix gives the minimum total of `57`. Watch the running total grow in the step
variables as each position joins the schedule. Notice that the decision at every
step depended only on the remaining durations, not on a search over permutations.

## Brute Force: Try Every Ordering

There are `n` jobs, so there are `n!` possible processing orders. For each ordering
you can simulate the machine in `O(n)` time: keep an elapsed clock, add the next
duration, and add the new clock to the running sum. Taking the smallest total across
all orderings is certainly correct because it directly checks the definition of the
optimum.

```text
best = infinity
for each permutation order of jobs:
    clock = 0
    total = 0
    for job in order:
        clock += duration[job]
        total += clock
    best = min(best, total)
return best
```

For small hand-checkable inputs this is a fine oracle. It becomes useless almost
immediately: `10!` is about 3.6 million orders, `12!` is nearly 479 million, and a
modest input of 20 jobs has more orders than a laptop can enumerate. The brute force
also hides the structure of the objective. It never asks why one ordering beats
another, so it gives us no clue how to avoid the enumeration.

## Bottleneck: Adjacent Inversions Waste Time

Consider two jobs that run back to back, with duration `a` followed by duration `b`,
starting when the machine clock is already `t`. The jobs before them finish at the
same times regardless of this swap, so only these two completion times matter.

- Order `a` then `b`: completion times are `t + a` and `t + a + b`.
- Order `b` then `a`: completion times are `t + b` and `t + a + b`.

The second completion time is identical in both orders. The first differs by exactly
`a - b`. If `a > b`, swapping to put the smaller job first lowers the sum by
`a - b`, strictly improving the schedule. The entire objective responds only to
these local inversions: any ordering that is not sorted by nondecreasing duration
contains some adjacent pair with `a > b`, and fixing that pair strictly lowers the
cost.

This is why the brute force is unnecessary. The optimal schedule cannot contain an
adjacent inversion, because an exchange would improve it. Step by step, swapping
inverted neighbors sorts the schedule without ever increasing the objective. The
bottleneck in the naive approach was searching a huge space when a simple structural
property characterized every optimum.

## Optimal: Shortest Processing Time First

The optimal policy is known as shortest processing time first (SPT): sort jobs by
nondecreasing duration, break ties by original input index, then process them in
that order while accumulating elapsed time and the total completion sum. The stable
tie rule matters for deterministic output when two jobs have equal durations; it
does not change the minimum sum, because swapping equal durations changes nothing.

```text
order = indices 0 .. n-1 sorted by (duration, index)
clock = 0
total = 0
for idx in order:
    clock += duration[idx]
    total += clock
return total, order
```

The sorting step costs `O(n log n)` comparisons and the scan costs `O(n)`, giving
`O(n log n)` time overall. The order index array uses `O(n)` auxiliary space (and the
sort may allocate a comparable amount internally in some languages). For huge
inputs, 64-bit accumulators are essential: a sum of completion times grows roughly
with `n` squared times the average duration, which overflows 32-bit integers long
before the job list itself becomes large.

Notice how the proof effort pays for itself. Once you trust the exchange, you do not
need to test alternative permutations, dynamic programming tables, or heuristics.
You simply maintain the invariant that the earliest slots hold the smallest jobs.

## Code in Four Languages

All four snippets read one input contract. The first token is `n`, followed by `n`
integer durations (zero or more, on the same or subsequent lines). Every
implementation sorts job indices by `(duration, original index)`, then computes the
minimum sum of completion times and the 1-based job order. Output has two lines: the
minimum sum, then the chosen job indices separated by single spaces. For `n = 0`
the first line is `0` and the second line is empty.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` durations, an index
  vector ordered by `std::stable_sort` with an explicit tie-break comparator, and
  `std::int64_t` accumulators. Only portable headers are included.
- **C17** (`solution.c`): a `Job` struct array allocated with `malloc`, ordered by
  `qsort` with a strict weak-ordering comparator that checks duration and then
  index, and freed on every exit path.
- **Python 3.12+** (`solution.py`): annotated `list[int]` values, `sorted` with a
  tuple key, and raw stdin byte tokenization.
- **Java** (`Solution.java` on OpenJDK 17–25+): a single `public class Solution`
  that tokenizes buffered input, sorts `Integer[]` indices with a lambda comparator,
  and accumulates with `long`.

The greedy core is identical everywhere. C++20:

```cpp
std::int64_t total = 0;
std::int64_t elapsed = 0;
for (std::size_t i = 0; i < n; ++i) {
    elapsed += durations[order[i]];
    total += elapsed;
}
```

C17:

```c
int64_t total = 0;
int64_t elapsed = 0;
for (size_t i = 0; i < n; ++i) {
    elapsed += jobs[i].duration;
    total += elapsed;
}
```

Python 3.12+:

```python
total = 0
elapsed = 0
for idx in order:
    elapsed += durations[idx]
    total += elapsed
```

Java:

```java
long total = 0;
long elapsed = 0;
for (int i = 0; i < n; i++) {
    elapsed += durations[order[i]];
    total += elapsed;
}
```

## Dry Run: Six Jobs

Take the trace input `[7, 2, 5, 1, 4, 3]`, where jobs are numbered 1 through 6 in
input order.

1. **Order the durations.** Sorting by duration gives `1` (job 4), `2` (job 2),
   `3` (job 6), `4` (job 5), `5` (job 3), `7` (job 1). The stable tie rule is not
   exercised because every duration is distinct.
2. **Schedule the shortest job.** Job 1 in the sorted list has duration `1`; it
   completes at `1`. Total so far: `1`.
3. **Next shortest.** Duration `2` starts at time `1` and completes at `3`. Total:
   `1 + 3 = 4`.
4. **Third.** Duration `3` completes at `6`. Total: `4 + 6 = 10`.
5. **Fourth.** Duration `4` completes at `10`. Total: `10 + 10 = 20`.
6. **Fifth.** Duration `5` completes at `15`. Total: `20 + 15 = 35`.
7. **Last.** Duration `7` completes at `22`. Total: `35 + 22 = 57`.

The output is:

```text
57
4 2 6 5 3 1
```

Compare this with the original input order, which would give completion times
`7, 9, 14, 15, 19, 22` and sum `86`. Putting the short jobs first saved 29 units of
waiting time simply by eliminating adjacent inversions. In the visualizer, the 15
comparison steps and 5 placement steps show the ordering phase, then 6 scan steps
accumulate the completion times before the final summary step reports the total.

## Proof: Exchange Argument for SPT

:::proof title="Adjacent exchanges turn any optimal schedule into SPT order"
Claim: sorting jobs by nondecreasing duration and breaking ties by input index
minimizes the sum of completion times.

Take any optimal schedule `S` (one exists because there are finitely many orders).
Suppose `S` contains two adjacent jobs `a` immediately followed by `b` with
`duration[a] > duration[b]`. Let `t` be the completion time of all jobs before this
pair. In `S`, these two jobs contribute `(t + duration[a]) + (t + duration[a] +
duration[b])`. If we swap them, they contribute `(t + duration[b]) + (t +
duration[b] + duration[a])`. Every job after the pair sees the same elapsed time as
before, because the pair's total duration is unchanged. The difference between the
swapped and original contribution is `duration[a] - duration[b] > 0`, so the swapped
schedule has a strictly smaller total. That contradicts the optimality of `S`.

Therefore no optimal schedule has an adjacent inversion. A sequence with no
adjacent pair `a > b` is nondecreasing in duration, so every optimal schedule is
sorted by duration (up to the order of equal-duration jobs, which contributes
identically). Our algorithm produces such an order, so its total equals the optimal
total. This argument is constructive: repeatedly swapping adjacent inversions
terminates because each swap reduces the sum by at least 1, and it terminates at an
SPT schedule, giving another proof that the sorted schedule beats every starting
order.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls when trusting a greedy rule"
- **Assuming greedy works without proof.** Many natural rules fail. Swapping the
  objective to minimizing the maximum lateness, for example, changes the optimal
  ordering. Always write the exchange argument or find a counterexample.
- **Forgetting the tie-break.** When two durations are equal, any relative order
  gives the same total, but the printed job sequence differs across languages unless
  all four implementations sort by `(duration, index)`. Our snippets enforce that
  rule so stdout matches byte for byte.
- **32-bit overflow.** The sum of completion times grows quadratically. A few
  thousand jobs with million-scale durations already exceed a 32-bit signed integer;
  use `long long`, `int64_t`, `int` in Python (unbounded), and `long` in Java.
- **Comparator bugs in C.** A `qsort` comparator must return negative, zero, or
  positive. Subtracting two large `int64_t` values can overflow and reverse the
  ordering; compare with `<` and `>` branches instead.
- **Empty input.** For `n = 0`, still print the total `0` and the empty order line.
  Do not return before writing both newlines; the tests check exact bytes.
- **Wrong job numbering.** The order line reports 1-based job indices in original
  input order, not the sorted durations. Converting the index twice or printing the
  durations themselves is a common off-by-one mistake.
- **Mutating durations while sorting.** Sort an index array (or pairs carrying the
  original index) rather than relying on a structure whose tie behavior is
  unspecified across standard libraries.
:::

## Practice

Browse the **Sheet** tab for problems tagged with greedy exchange ideas: sorting by
a key, pairwise swap arguments, and scheduling objectives. Solve them after you can
reproduce the exchange proof from memory.

- Implement SPT from scratch in all four languages without looking at the snippets,
  then compare your output on `[7, 2, 5, 1, 4, 3]` with the 28-step visualizer.
- Run the local runner against all seven cases in `tests.json`, including the empty
  input and the tie case where two jobs have duration `1`.
- Write down the exchange argument for minimizing the **maximum** completion time
  instead of the sum. Which ordering is optimal then, and why does the same adjacent
  swap argument fail?
- Add a weighted variant where job `i` has weight `w_i` and the objective is
  `sum(w_i * completion_i)`. The optimal rule sorts by `duration / weight`; adapt
  the proof to handle rational comparisons without floating-point error.
- Find a small counterexample to the greedy rule "pick the job with the earliest
  deadline first" when the objective is the sum of completion times. Explain which
  step of the exchange proof breaks.
