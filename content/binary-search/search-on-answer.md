---
title: Search on Answer
volume: binary-search
slug: binary-search/search-on-answer
summary: Binary search a monotonic feasibility check over a numeric answer range.
est_minutes: 18
advanced: false
---

## Why Search the Answer Instead of the Data

Many problems do not give you a sorted array to search. They give you a
condition that depends on a number you have to choose: a daily capacity, a
minimum speed, a largest allowed sum. Testing one candidate is often simple and
linear, but testing every candidate one by one is far too slow when the range
of possible answers is large.

The key observation is that these conditions are usually monotone. If a
candidate fails, every smaller candidate also fails; once a candidate succeeds,
every larger one succeeds too. That creates a sorted truth table of `false`
values followed by `true` values, and binary search can locate the first `true`
without ever enumerating the range.

This chapter uses a concrete scheduling task: given a list of package weights
in fixed order and a deadline of `D` days, find the smallest daily capacity
that lets every package ship within `D` days while preserving order. Capacity
is an integer, and each day carries a consecutive slice of the list.

## Visual: Binary Search Over Capacities

:::visualizer kind=array_1d title="Finding the minimum daily capacity"
:::

The visualizer runs on weights `[3, 2, 2, 4, 1, 4]` with `D = 3` across 38
steps. The row of values is the fixed package list; there is no sorted prefix
because the array is never required to be sorted. The capacity bounds `lo`,
`hi`, `mid` and the running load are numeric answers rather than bar indices,
so they appear in the step variables panel, not as bar pointers. The `i` badge
marks the package being packed, and the highlighted items are the packages
loaded onto the current day while the feasibility check runs.

Watch how each candidate capacity is tested left to right. The algorithm only
opens a new day when adding the next package would exceed `mid`; packing a
package elsewhere could help, but preserving order forbids reordering, and
greedy loading already minimizes the number of days for a fixed capacity. The
probe at `mid = 10` needs two days, so `hi` tightens to `10`; `mid = 7` needs
three days, so `hi` becomes `7`; `mid = 5` needs four days, so `lo` rises to
`6`; finally `mid = 6` needs exactly three days. The bounds then meet at `6`.

## Brute Force: Try Every Capacity

Since the answer is an integer between the heaviest single package and the sum
of all weights, the simplest correct method tests every value in that range:

```text
low = max(weights)
high = sum(weights)
for capacity from low to high:
    if can_ship(capacity):
        return capacity
```

For a fixed capacity, `can_ship` walks the packages once, counting days with a
running load. This scan is `O(n)`. The candidate range can contain up to `S`
values where `S` is the total weight, so the brute force costs `O(n * S)`.
When weights are large numbers such as millions, `S` explodes while the array
length barely changes; incrementing the capacity by one at a time becomes
unusable.

## Bottleneck: Linear Growth in the Numeric Range

The brute force treats each candidate as unrelated to the previous one. Yet
the feasibility predicate is monotone: capacity `c` fits in `D` days implies
every capacity above `c` also fits, and a failure at `c` implies every capacity
below `c` also fails. The set of failing capacities is a prefix of the numeric
range and the set of passing capacities is the suffix.

That is exactly the shape binary search needs. The only difference from sorted
arrays is that the "array" being searched is the implicit list of integers
`[low, high]` and the comparison against the target is replaced by a call to
`can_ship(mid)`. No array of candidates is stored, so the space cost stays
constant.

## Optimal: Binary Search on the Feasibility Predicate

Define `can_ship(capacity)` as the greedy check below. It starts with day one
and zero load. For each package in order, add it to the current day if the
load stays within `capacity`; otherwise start a new day with that package. The
result is true when the number of days used is at most `D`.

```text
can_ship(capacity):
    used_days = 1
    load = 0
    for w in weights:
        if load + w > capacity:
            used_days = used_days + 1
            load = w
        else:
            load = load + w
    return used_days <= days

if weights is empty:
    return 0
lo = max(weights)
hi = sum(weights)
while lo < hi:
    mid = lo + (hi - lo) / 2
    if can_ship(mid):
        hi = mid
    else:
        lo = mid + 1
return lo
```

An empty list has no packages to ship, so the function returns `0` before
calling `max` or `sum` on an empty collection.

Each check costs `O(n)`, and the interval of integer capacities shrinks by half
each round, so there are `O(log S)` checks. Total time is `O(n log S)`, where
`S` is the sum of weights, and extra space is `O(1)`. Using 64-bit sums and the
guarded midpoint `lo + (hi - lo) / 2` keeps the arithmetic safe even for large
weight budgets.

Greedy packing is optimal for a fixed capacity: if the next package does not
fit on the current day, it cannot share a day with any package already placed
there, so beginning a new day is forced. Any other valid schedule for that
capacity uses at least as many days.

## Code in Four Languages

Input format: one line with `n` and the number of days `D`, followed by `n`
positive integer weights (the second line is omitted when `n` is zero). Output:
the minimum capacity as one integer and a newline, or `0` for an empty list.

- **C++20** (`solution.cpp`): helpers take `const std::vector<std::int64_t>&`
  and use 64-bit totals with guarded midpoints.
- **C17** (`solution.c`): `int64_t` arrays with `malloc`, `bool` from
  `<stdbool.h>`, and explicit `free` on all exit paths.
- **Python 3.12+** (`solution.py`): annotated functions over `list[int]`, using
  built-in `max` and `sum` for the initial bounds.
- **Java** (`Solution.java`): single public class using `long` for weights,
  totals, and bounds so the sum cannot overflow.

The check and search loop in C++20:

```cpp
for (std::size_t i = 0; i < weights.size(); ++i) {
    if (load + weights[i] > capacity) {
        ++used_days;
        load = weights[i];
    } else {
        load += weights[i];
    }
}
return used_days <= days;
```

```cpp
std::int64_t lo = max_weight;
std::int64_t hi = total;
while (lo < hi) {
    std::int64_t mid = lo + (hi - lo) / 2;
    if (can_ship(weights, days, mid)) {
        hi = mid;
    } else {
        lo = mid + 1;
    }
}
return lo;
```

C17:

```c
for (size_t i = 0; i < n; ++i) {
    if (load + weights[i] > capacity) {
        ++used_days;
        load = weights[i];
    } else {
        load += weights[i];
    }
}
return used_days <= days;
```

```c
int64_t lo = max_weight;
int64_t hi = total;
while (lo < hi) {
    int64_t mid = lo + (hi - lo) / 2;
    if (can_ship(weights, n, days, mid)) {
        hi = mid;
    } else {
        lo = mid + 1;
    }
}
return lo;
```

Python 3.12+:

```python
for weight in weights:
    if load + weight > capacity:
        used_days += 1
        load = weight
    else:
        load += weight
return used_days <= days
```

```python
while lo < hi:
    mid = lo + (hi - lo) // 2
    if can_ship(weights, days, mid):
        hi = mid
    else:
        lo = mid + 1
return lo
```

Java:

```java
for (int i = 0; i < weights.length; i++) {
    if (load + weights[i] > capacity) {
        usedDays++;
        load = weights[i];
    } else {
        load += weights[i];
    }
}
return usedDays <= days;
```

```java
while (lo < hi) {
    long mid = lo + (hi - lo) / 2;
    if (canShip(weights, days, mid)) {
        hi = mid;
    } else {
        lo = mid + 1;
    }
}
return lo;
```

## Dry Run: Weights `[3, 2, 2, 4, 1, 4]`, Three Days

The heaviest package is `4` and the total is `16`, so `lo = 4`, `hi = 16`.

1. **`mid = 4 + (16 - 4) / 2 = 10`.** Packing with capacity `10` gives day one
   `[3, 2, 2]` (sum `7`) and day two `[4, 1, 4]` (sum `9`). That is two days,
   which is at most three, so capacity `10` is feasible and `hi = 10`.
2. **`mid = 4 + (10 - 4) / 2 = 7`.** Day one fills to `[3, 2, 2]` (sum `7`),
   the next `4` starts day two, `1` joins it (`5`), and the last `4` starts day
   three. Three days fit the deadline, so `hi = 7`.
3. **`mid = 4 + (7 - 4) / 2 = 5`.** Day one takes `[3, 2]` (sum `5`), day two
   takes `[2]`, day three takes `[4, 1]` (sum `5`), and the last `4` needs day
   four. Four days exceeds the deadline, so `5` is too small and `lo = 6`.
4. **`mid = 6 + (7 - 6) / 2 = 6`.** Day one takes `[3, 2]`, day two takes
   `[2, 4]`, and day three takes `[1, 4]`. Exactly three days work, so
   `hi = 6`.
5. **Bounds meet.** `lo == hi == 6`. The minimum capacity is `6`.

The executable trace performs the same four probes, in the order `10`, `7`,
`5`, and `6`, and records `38` steps in total.

## Proof: Monotonicity and the First Feasible Capacity

:::proof title="Why the bound update cannot discard the answer"
Claim: `can_ship(c)` is monotone in `c`—if it is true for `c`, it is true for
every `c' > c`. With a larger capacity, the greedy loader never opens a day
sooner than before, so the number of days used is nonincreasing in capacity.

Let `lo` and `hi` always bracket the smallest feasible capacity `C*`, with the
invariant `lo <= C* <= hi` and `can_ship(hi)` true whenever the answer exists.
Initially `lo` is the heaviest package, which is a lower bound on any feasible
capacity, and `hi` is the total weight, which always fits in one day and hence
in `D >= 1` days.

At a probe `mid = lo + (hi - lo) / 2`, if `can_ship(mid)` is true then `C* <=
mid` by definition of the smallest feasible capacity, so replacing `hi` with
`mid` keeps `C*` in the interval. If `can_ship(mid)` is false, monotonicity
implies no capacity at or below `mid` works, so replacing `lo` with `mid + 1`
still keeps `C*` in the interval. Each iteration strictly reduces `hi - lo`, so
the loop terminates with `lo == hi`. Since `C*` is sandwiched between equal
values, the returned `lo` equals `C*`. Greedy packing counts the minimum days
for a given capacity because the next package cannot share the previous day
once it overflows, forcing a new day regardless of how earlier items were
grouped.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls when searching an answer"
- **Numeric overflow.** Summing weights can exceed 32-bit limits even when `n`
  is small. Accumulate totals and capacities in 64-bit integers.
- **Wrong lower bound.** Starting at `0` forces capacity `0` or below the
  heaviest item and makes `can_ship` report extra days. Start at the maximum
  single weight because no day can hold more than its capacity.
- **Off-by-one bound updates.** When a capacity works, the answer might be
  smaller or equal, so set `hi = mid`. When it fails, `mid` is impossible, so
  set `lo = mid + 1`.
- **Empty input.** With `n = 0`, the minimum capacity is `0`; returning early
  avoids taking `max` of an empty collection in Python or reading `weights[0]`
  out of bounds in the other languages.
- **Days lying to the left.** If `D` is smaller than `1` no positive capacity
  is valid; the contract guarantees `D >= 1`, so document it rather than
  silently returning garbage.
- **Midpoint overflow.** Use `lo + (hi - lo) / 2` so large sums do not wrap.
- **Feasibility that is not monotone.** If the predicate can flip from true to
  false as `mid` grows, binary search is invalid; prove monotonicity before
  using the pattern.
- **Duplicate weights.** Repeated weights do not disturb the monotone
  feasibility check; the greedy scan still preserves order and counts days the
  same way for equal values.
- **Not-found handling.** The contract guarantees `D >= 1`, so `sum(weights)`
  is always feasible. If a caller allows `D < 1` or an empty feasible range,
  detect that no capacity works and report a sentinel such as `-1` instead of
  silently returning `hi`.
- **Rotated or unsorted data.** This chapter never requires the weights to be
  sorted or rotated; the binary search runs on the implicit answer range, and
  monotonicity of the predicate is the property to verify.
:::

## Practice

Open the **Sheet** tab and filter by the `binary-search` and `search-on-answer`
tags for related exercises such as minimum speeds, split limits, and days
needed to finish tasks.

- Change the package contract to allow at most `K` days and binary search the
  minimum capacity; then reverse the roles and binary search the maximum number
  of packages shipped in a fixed capacity.
- Write a slower linear-capacity version and compare its probe count with the
  binary-search version on the same `tests.json` inputs.
- Extend the feasibility check to return the actual day-by-day schedule and
  verify that no day exceeds the tested capacity.
- Adapt the pattern to split an array of positive integers into `k` contiguous
  parts minimizing the largest part sum.
- Explain how you would prove monotonicity for a new predicate before trusting
  the search.
