---
title: Sorted Arrays
volume: binary-search
slug: binary-search/sorted-arrays
summary: Halve the candidate interval on sorted data using a clear loop invariant.
est_minutes: 14
advanced: false
---

## Why Sorted Order Changes the Search

Scanning a list from front to back is the honest way to find a value, and it is
the only option when the data has no order. A sorted list, however, carries
information in every position: if a probe in the middle is too small for the
target, then every slot to its left is also too small. One comparison can throw
away an entire region instead of a single element.

This chapter builds the most reusable version of that idea: return the first
index holding a target in a nondecreasing array, or `-1` when the target is
absent. Returning the first index matters when duplicates exist, because a
plain lookup might land on any copy. The same boundary-finding loop, called
lower bound, answers both questions and is the base pattern for many other
binary-search problems.

## Visual: Shrinking the Interval

:::visualizer kind=array_1d title="Lower bound on a sorted array"
:::

The visualizer traces a search for `8` in `[1, 3, 3, 5, 8, 8, 8, 12, 15]`
across 12 steps. The pointer badges `lo` and `hi` mark the half-open candidate
window, and `mid` points at the probed index. The green sorted prefix covers
the entire array because order is an input guarantee here. Watch the window
shrink from `[0, 9)` to `[0, 4)`, then to `[3, 4)`, and finally to `[4, 4)`:
the loop stops only when the window is empty, leaving `lo` on the first value
that is not smaller than the target.

The probe at index 4 reads `8`, which is not smaller than the target, so the
upper bound moves to `4` instead of stepping past it. That choice is what makes
the search find the first duplicate: even on an exact match the loop keeps
looking left until no smaller index remains.

## Brute Force: Linear Scan From the Start

The direct approach walks from index `0` upward and returns the first match.
It is easy to trust because it visits positions in exactly the order a human
would:

```text
for i from 0 to n - 1:
    if a[i] == target:
        return i
    if a[i] > target:
        return -1
return -1
```

The early exit on `a[i] > target` helps when the target is missing near the
front, but it does nothing for a target at the end or one smaller than every
element. In the worst case all `n` positions are inspected. For an array of a
million values that is a million comparisons, even though the sorted layout
could have ruled out almost all of them after twenty probes.

## Bottleneck: Discarding Only One Element per Step

The linear scan ignores the strongest consequence of sorted order. Suppose a
probe at index `mid` shows `a[mid] < target`. Then positions `0` through `mid`
all hold values at most `a[mid]`, so none of them can equal the target. A linear
scan would still test them one by one. The wasted work grows with the size of
the array: every comparison resolves a single index instead of a whole range.

To do better, keep a candidate interval `[lo, hi)` that is guaranteed to contain
the first position whose value is at least the target. Initially `lo = 0` and
`hi = n`. Probing the midpoint splits the interval into two parts. Because the
array is nondecreasing, the predicate `a[i] < target` is true on a prefix of
the array and false on the remaining suffix. Binary search finds the boundary
between true and false, and each probe cuts the interval roughly in half.

## Optimal: Boundary Binary Search

The loop invariant is: every index below `lo` has value strictly less than the
target, and every index at or above `hi` has value at least the target (or lies
outside the array). The first qualifying index, if it exists, therefore sits in
`[lo, hi)`.

```text
lo = 0
hi = n
while lo < hi:
    mid = lo + (hi - lo) / 2
    if a[mid] < target:
        lo = mid + 1
    else:
        hi = mid
if lo < n and a[lo] == target:
    return lo
return -1
```

Two details protect correctness. First, the midpoint uses `lo + (hi - lo) / 2`
rather than `(lo + hi) / 2`; the latter can overflow in fixed-width integer
languages when both bounds are large. Second, the interval is half-open, so
`hi` may equal `n` and the loop terminates once `lo == hi`. The final check is
necessary because `lo` may land on the first element larger than the target,
which is not a match.

Each iteration halves `hi - lo`, so the loop runs at most `floor(log2 n) + 1`
times. Time is `O(log n)`, extra space is `O(1)`, and the input is never
modified.

## Code in Four Languages

All four programs share one contract. The first line contains `n` and the
target separated by a space; the second line contains `n` nondecreasing
integers and is omitted when `n` is zero. The program prints the first index of
the target or `-1`, followed by a newline. Values are 64-bit integers so large
sentinels behave consistently across languages.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` with `std::size_t`
  bounds and portable headers only.
- **C17** (`solution.c`): `int64_t` buffers allocated with `malloc`, released on
  every path, and formatted with `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): annotated `list[int]` input parsed from raw
  bytes and integer floor division for the midpoint.
- **Java** (`Solution.java`): a single public class using `long[]`, `int`
  indices, and character input read into a token buffer.

The shared loop in C++20:

```cpp
while (lo < hi) {
    std::size_t mid = lo + (hi - lo) / 2;
    if (a[mid] < target) {
        lo = mid + 1;
    } else {
        hi = mid;
    }
}
```

C17 uses the same shape with `size_t` bounds and `int64_t` values:

```c
while (lo < hi) {
    size_t mid = lo + (hi - lo) / 2;
    if (a[mid] < target) {
        lo = mid + 1;
    } else {
        hi = mid;
    }
}
```

Python 3.12+:

```python
while lo < hi:
    mid = lo + (hi - lo) // 2
    if values[mid] < target:
        lo = mid + 1
    else:
        hi = mid
```

Java:

```java
while (lo < hi) {
    int mid = lo + (hi - lo) / 2;
    if (a[mid] < target) {
        lo = mid + 1;
    } else {
        hi = mid;
    }
}
```

## Dry Run: First Eight in a Sorted List

Search for `8` in `a = [1, 3, 3, 5, 8, 8, 8, 12, 15]` with `n = 9`.

1. **Start.** `lo = 0`, `hi = 9`. The first position with value at least `8`
   lies in `[0, 9)`.
2. **Probe `mid = 0 + (9 - 0) / 2 = 4`.** `a[4] = 8`. Is `8 < 8`? No, so the
   boundary cannot be to the right of `4`; set `hi = 4`.
3. **Probe `mid = 0 + (4 - 0) / 2 = 2`.** `a[2] = 3`, which is less than `8`.
   Every index up to and including `2` is too small, so set `lo = 3`.
4. **Probe `mid = 3 + (4 - 3) / 2 = 3`.** `a[3] = 5`, also less than `8`. Set
   `lo = 4`.
5. **Exit loop.** `lo == hi == 4`. Check `lo < n` and `a[4] == 8`: true. Return
   index `4`.

The trace records three probes. Notice that the match at index `4` did not end
the loop immediately; the algorithm kept `hi = 4` so that a duplicate at index
`1` or `2` would still have been discovered if it existed. For the same array
searching `7` would converge on `lo = 4` as well, but the final equality check
would fail and return `-1`.

## Proof: Invariant, Termination, and First Occurrence

:::proof title="Loop invariant across the half-open window"
Maintain the window `[lo, hi)` with `0 <= lo <= hi <= n` and the invariant:
every index `j < lo` satisfies `a[j] < target`, and every index `j >= hi`
satisfies `a[j] >= target`. At the start `lo = 0` and `hi = n`, so both ranges
are empty and the invariant holds vacuously.

Inside the loop, `lo < hi`, so `mid = lo + (hi - lo) / 2` satisfies
`lo <= mid < hi` and is a valid array index. If `a[mid] < target`, then setting
`lo = mid + 1` preserves the first clause for the newly excluded prefix because
the array is nondecreasing: every `j <= mid` has `a[j] <= a[mid] < target`. If
`a[mid] >= target`, setting `hi = mid` preserves the second clause for the newly
excluded suffix because every `j >= mid` has `a[j] >= a[mid] >= target`.

Each iteration strictly shrinks `hi - lo` while keeping both bounds ordered, so
the loop terminates with `lo == hi`. Together the two clauses imply that for
every `j < lo` the value is less than the target and for every `j >= lo` the
value is at least the target. Hence `lo` is exactly the lower bound: the first
index whose value is not less than the target. If `lo < n` and `a[lo] == target`,
`lo` is the first occurrence of the target. Otherwise either `lo == n` (all
values are smaller) or `a[lo] > target`, which means the target appears nowhere
in the array, so returning `-1` is correct.
:::

## Edge Cases and Common Mistakes

:::callout title="Boundary traps in binary search"
- **Integer midpoint overflow.** `(lo + hi) / 2` overflows when the sum exceeds
  the integer type's maximum. Always write `lo + (hi - lo) / 2` in C, C++, and
  Java.
- **Duplicates.** With `if a[mid] <= target: lo = mid + 1`, the search skips
  past matching values and reports a later occurrence. Use `<` to keep `mid`
  in the window and find the first occurrence.
- **Missing target.** The lower bound may point at the first greater value or
  at `n`. Check both `lo < n` and `a[lo] == target` before returning `lo`.
- **Empty input.** For `n = 0`, `lo` and `hi` are both `0`, the loop body never
  runs, the bounds check fails, and the answer is `-1`.
- **Inclusive upper bound.** Mixing `[lo, hi]` with `while (lo < hi)` either
  drops the last element or loops forever. Pick one convention and keep it
  everywhere.
- **Single element.** Test both the hit and miss paths for `n = 1`; off-by-one
  errors often hide there.
- **Non-sorted input.** Binary search silently returns wrong answers if order
  is broken. Confirm the precondition before narrowing the window.
- **Rotated arrays.** A rotation breaks global order, so the midpoint rule no
  longer tells you which half was discarded. The next chapter shows how to
  check which side is still sorted before pruning.
- **Universal not-found path.** Every miss, whether below the first element,
  between two values, or past the last element, must end at the same final
  equality check and return `-1`; test all three positions.
:::

## Practice

Open the **Sheet** tab and filter by the `binary-search` and `sorted-arrays`
tags for exercises that reuse lower bound and upper bound.

- Implement `lower_bound`, then derive `upper_bound` and use both to count
  duplicates of a value in `O(log n)`.
- Modify the loop to find the first element strictly greater than the target
  and explain how the invariant changes.
- Run the local runner against every case in `tests.json`, including the empty
  array and the duplicate cluster.
- Write a version that returns the insertion index where the target would keep
  the array sorted, then check it on targets below, inside, and above the range.
- Explain aloud why the algorithm requires `O(log n)` probes even when the
  target appears many times.
