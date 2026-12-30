---
title: Rotated Arrays
volume: binary-search
slug: binary-search/rotated-arrays
summary: Locate rotations and search them by deciding which half stays sorted.
est_minutes: 16
advanced: false
---

## Why Rotation Breaks Naive Binary Search

Take an ascending array and shift it around a cut point. The result still has
two ascending runs, but the drop from the end of one run to the start of the
other sits somewhere in the middle. A plain binary search assumes the whole
array is nondecreasing, so its midpoint comparisons can discard the half that
actually contains the target.

You can often recover the search by first finding the rotation offset with a
separate binary search, then searching the appropriate sorted run. A more
compact approach does both jobs at once: at every step, one side of the
midpoint is guaranteed to be sorted, and the target's position relative to
that sorted side decides which half to keep. This chapter returns any index
holding the target, or `-1` when it is absent, and includes a rule for duplicate
values that can make both sides look identical.

## Visual: Choosing the Sorted Half

:::visualizer kind=array_1d title="Searching a rotated array for 5"
:::

The visualizer searches for `5` in `[15, 19, 22, 3, 5, 8, 11]` across 13 steps.
The pointer badges `lo`, `hi`, and `mid` track the inclusive window. The
highlighted range shows which side the code classifies as sorted, and the
dashed bracket marks the two indices compared during that classification.

At the first probe, `mid = 3` holds `3`. Because `a[lo] = 15` is greater than
`3`, the drop happened somewhere before the midpoint, so the right block
`[3, 5, 8, 11]` is the sorted one and `5` falls inside it. The lower bound
moves to `4`. The next midpoint at index `5` holds `8`, and now `a[lo] = 5` is
at most `a[mid]`, so the left block `[5, 8]` is sorted. Since `5` lies in that
block, the upper bound steps back to `4`. The final probe lands on index `4`
and matches.

## Brute Force: Linear Scan of the Whole Array

Ignoring the rotation entirely, a single loop checks each index and returns on
the first match:

```text
for i from 0 to n - 1:
    if a[i] == target:
        return i
return -1
```

This is `O(n)` time and `O(1)` space, and it works whether the array is
rotated, sorted, or has duplicates. The downside is obvious: every element may
be touched even though the array's structure still allows most of it to be
discarded after a single comparison. For large arrays, especially when many
queries arrive, linear scanning is the bottleneck.

## Bottleneck: Not Knowing Where the Order Wraps

The difficulty is that the sorted order is broken at an unknown pivot. A
midpoint comparison `a[mid] < target` no longer tells you whether the target
is left or right, because values on the left can be larger than values on the
right. Trying to compare both sides blindly leads back to checking elements
one by one.

The structural rescue is simple: no matter where the rotation cut falls,
splitting at any midpoint leaves at least one half in sorted order. If
`a[lo] <= a[mid]`, then the segment from `lo` to `mid` did not cross the drop,
so it is nondecreasing. Otherwise the drop lies in `[lo, mid]`, which means the
segment from `mid` to `hi` cannot contain the drop and is nondecreasing. Once
you know which half is sorted, you can compare the target with that half's
endpoints to tell whether the target belongs there, exactly like ordinary
binary search.

Duplicates complicate the test: `a[lo] == a[mid] == a[hi]` makes both halves
look identical at the edges, so neither sorted-side test can separate them.
When the middle value is not the target, the target can still hide deeper in
the interior, so the safe move is to trim one element from both ends and
continue.

## Optimal: Binary Search With a Sorted-Side Test

Use inclusive bounds `lo = 0` and `hi = n - 1` and loop while `lo <= hi`. The
midpoint uses the guarded form `lo + (hi - lo) / 2` to avoid overflow. The
full algorithm:

```text
lo = 0
hi = n - 1
while lo <= hi:
    mid = lo + (hi - lo) / 2
    value = a[mid]
    if value == target:
        return mid
    left = a[lo]
    right = a[hi]
    if left == value and value == right:
        lo = lo + 1
        hi = hi - 1
    elif left <= value:
        if left <= target and target < value:
            hi = mid - 1
        else:
            lo = mid + 1
    else:
        if value < target and target <= right:
            lo = mid + 1
        else:
            hi = mid - 1
return -1
```

When the array has distinct values, each iteration shrinks the window by at
least half, giving `O(log n)` time and `O(1)` extra space. With duplicates,
the trimming branch can remove only two positions per round, so the worst case
degrades to `O(n)` comparisons; in exchange, the algorithm never needs a
separate pass to strip duplicate ambiguity.

## Code in Four Languages

The stdin contract: the first line holds `n` and the target separated by a
space; the second line holds `n` integers and is omitted when `n` is zero. The
array is guaranteed to be a rotation of a nondecreasing sequence. Output is an
index holding the target or `-1`, followed by a newline.

- **C++20** (`solution.cpp`): signed `std::int64_t` indices so `hi = -1` is
  representable for empty input; portable headers only.
- **C17** (`solution.c`): `int64_t` indices and values, explicit `malloc` and
  `free`, and `SCNd64`/`PRId64` conversion macros.
- **Python 3.12+** (`solution.py`): annotated functions with integer floor
  division for the midpoint.
- **Java** (`Solution.java`): a single public class with `int` bounds and
  `long` element values.

The decision core in C++20:

```cpp
if (left == value && value == right) {
    ++lo;
    --hi;
} else if (left <= value) {
    if (left <= target && target < value) {
        hi = mid - 1;
    } else {
        lo = mid + 1;
    }
} else {
    if (value < target && target <= right) {
        lo = mid + 1;
    } else {
        hi = mid - 1;
    }
}
```

C17:

```c
if (left == value && value == right) {
    ++lo;
    --hi;
} else if (left <= value) {
    if (left <= target && target < value) {
        hi = mid - 1;
    } else {
        lo = mid + 1;
    }
} else {
    if (value < target && target <= right) {
        lo = mid + 1;
    } else {
        hi = mid - 1;
    }
}
```

Python 3.12+:

```python
if left == value and value == right:
    lo += 1
    hi -= 1
elif left <= value:
    if left <= target and target < value:
        hi = mid - 1
    else:
        lo = mid + 1
else:
    if value < target and target <= right:
        lo = mid + 1
    else:
        hi = mid - 1
```

Java:

```java
if (left == value && value == right) {
    lo++;
    hi--;
} else if (left <= value) {
    if (left <= target && target < value) {
        hi = mid - 1;
    } else {
        lo = mid + 1;
    }
} else {
    if (value < target && target <= right) {
        lo = mid + 1;
    } else {
        hi = mid - 1;
    }
}
```

## Dry Run: Searching `[15, 19, 22, 3, 5, 8, 11]` for `5`

1. **Start.** `lo = 0`, `hi = 6`.
2. **First probe.** `mid = 0 + (6 - 0) / 2 = 3`, and `a[3] = 3`. It is not `5`.
   Compare `a[lo] = 15` with `a[mid] = 3`: since `15 > 3`, the right block
   `[3, 5, 8, 11]` from index `3` through `6` is sorted. The target `5` is
   greater than `3` and at most `a[hi] = 11`, so it must be in that right block;
   set `lo = 4`.
3. **Second probe.** `lo = 4`, `hi = 6`, so `mid = 4 + (6 - 4) / 2 = 5`, and
   `a[5] = 8`. It is not `5`. Now `a[lo] = 5` is at most `a[mid] = 8`, so the
   left block `[5, 8]` from index `4` through `5` is sorted. The target lies in
   `[5, 8)`, so set `hi = 4`.
4. **Third probe.** `lo = 4`, `hi = 4`, so `mid = 4 + (4 - 4) / 2 = 4`, and
   `a[4] = 5` equals the target. Return index `4`.

The loop only took three probes. Notice that on the second probe the condition
`target < value` used the strict inequality because `value` itself was already
checked for equality; including it would keep the midpoint in a window that
could stall or search the wrong block. The same care applies to `target <=
right` in the other branch.

## Proof: Sorted-Side Invariant and Completeness

:::proof title="Why one side is always sorted and the target is never lost"
Consider the current inclusive window `[lo, hi]` with `lo <= hi`, and let `mid`
satisfy `lo <= mid <= hi`. The array is a rotation of a nondecreasing sequence,
so it consists of at most one descending step. If `a[lo] <= a[mid]`, that step
cannot lie strictly between `lo` and `mid`, so `a[lo..mid]` is nondecreasing.
If `a[lo] > a[mid]`, the step must lie inside `[lo, mid]`, so it cannot lie in
`[mid, hi]` and `a[mid..hi]` is nondecreasing.

Suppose the target is present in `[lo, hi]`. If `a[mid] == target`, returning
`mid` is valid. Otherwise:

- If `a[lo] == a[mid] == a[hi]`, then `a[mid] != target`; any occurrence of
  the target inside the window lies strictly between `lo` and `hi`, because the
  boundary values differ from it. Removing both boundary indices preserves all
  possible matches.
- If `a[lo] <= a[mid]`, the sorted block `a[lo..mid]` contains values between
  `a[lo]` and `a[mid]`. If `a[lo] <= target < a[mid]`, only indices
  `lo..mid-1` can hold the target, so setting `hi = mid - 1` is safe.
  Otherwise `target < a[lo]` or `target > a[mid]` (equality with `a[mid]` was
  excluded), so the sorted block cannot contain the target and the answer, if
  present, must be in `mid+1..hi`.
- If `a[lo] > a[mid]`, the sorted block is `a[mid..hi]` with values from
  `a[mid]` to `a[hi]`. If `a[mid] < target <= a[hi]`, the target cannot be at
  `mid` and must be in `mid+1..hi`. Otherwise `target < a[mid]` or `target >
  a[hi]`, so it cannot lie in the sorted block and must be in `lo..mid-1`.

Every branch either returns the target or keeps all remaining occurrences
inside the updated window, and every branch strictly shrinks the window.
Therefore the loop terminates and returns `-1` only when no occurrence exists.
:::

## Edge Cases and Common Mistakes

:::callout title="Rotation and duplicate pitfalls"
- **Empty input.** `n = 0` must set `hi = -1` and skip the loop. Use a signed
  index type in C and C++ so `-1` is not wrapped to a huge unsigned value.
- **Duplicates at all three probes.** Checking only `a[lo] == a[mid]` or
  `a[mid] == a[hi]` is not enough; when all three match and the middle is not
  the target, trim both ends to make progress.
- **Wrong comparison direction.** After establishing that the left block is
  sorted, the membership test is `a[lo] <= target && target < a[mid]`. Using
  `<=` on both sides would handle a value already checked for equality and can
  route the search into the wrong half.
- **Midpoint overflow.** In C, C++, and Java use `lo + (hi - lo) / 2` rather
  than `(lo + hi) / 2`.
- **Assuming O(log n) with many duplicates.** Arrays filled with equals force
  the trimming branch repeatedly, making the worst case `O(n)`. State that
  bound honestly.
- **Not checking the found value.** Other variants return the lower-bound
  index instead of an exact match; if you adapt this algorithm, keep the final
  equality check clear about what you return.
- **Unrotated arrays.** A sorted array is a rotation with offset zero; make
  sure your tests include this case so the sorted-side branches are exercised
  on both directions.
:::

## Practice

Open the **Sheet** tab and filter by the `binary-search` and `rotated-arrays`
tags for rotation and boundary-search variants.

- Find the rotation offset (the index of the minimum element) with a related
  binary search, then use it to search the array with ordinary lower bound.
- Modify the duplicate rule to skip only the side that equals the midpoint and
  compare its worst-case behavior with the symmetric trim used here.
- Run the local runner against all eight cases in `tests.json`, including the
  all-equal miss and the duplicate pivot case.
- Add a test where the target is the smallest or largest element and explain
  which branch finds it.
- Write down the invariant for your own implementation before running it on a
  rotation whose cut lands exactly at the midpoint.
