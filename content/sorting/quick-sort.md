---
title: Quick Sort
volume: sorting
slug: sorting/quick-sort
summary: Partition around pivots and control worst-case behavior with careful pivot choice.
est_minutes: 18
advanced: false
---

## Why Quick Sort Is Worth Knowing

Quick sort sorts in place by choosing a pivot value, moving every smaller value
to its left and every larger value to its right, and then sorting those two
regions independently. Unlike merge sort, it spends its linear-time pass before
recursing rather than after, and it does not need a temporary array of size
`n`. That makes it attractive for memory-sensitive code and cache-friendly
in-place ordering.

The catch is that the pivot choice controls the recursion shape. A bad pivot
can produce a very unbalanced split and quadratic time. This chapter pairs a
median-of-three pivot with three-way partitioning: equal values are grouped in
one pass so duplicate-heavy inputs finish quickly, while the median choice
steers away from the classic sorted and reversed traps.

## Visual: Three-Way Partitioning in Motion

:::visualizer kind=array_1d title="Quick sort on [7, 2, 9, 4, 9, 1, 5]"
:::

The visualizer traces the full sort across 46 steps. The upper row is the
array, the pointer badges `l` and `r` mark the current subrange, and `lt`,
`i`, and `gt` track the three regions of the partition: values below the
pivot on the left, values equal to the pivot in the middle, and values above
the pivot on the right. The highlighted positions show the elements involved
in the current comparison or swap.

The first pivot is the median of `a[0] = 7`, `a[3] = 4`, and `a[6] = 5`, which
is `5`. During the partition pass, `i` scans forward, smaller values are
swapped back to `lt`, and larger values are swapped forward to `gt` without
advancing `i`. When the scan ends, the array is `[2, 1, 4, 5, 9, 9, 7]`, the
`5` sits alone at index `3`, and the recurse calls handle `[2, 1, 4]` and
`[9, 9, 7]`. Both subranges pick their own medians of three and finish, with
the repeated `9`s grouped together instead of causing extra recursive calls.

## Brute Force: Pivot With Fresh Lists

The most straightforward way to write the partitioning idea is to let the
first element be the pivot, split the rest into three fresh lists, recurse on
the smaller-than and greater-than lists, and concatenate them with the equal
list:

```text
sort(values):
    if len(values) <= 1:
        return values
    pivot = values[0]
    lower = []
    equal = []
    higher = []
    for x in values:
        if x < pivot:
            lower.append(x)
        elif x > pivot:
            higher.append(x)
        else:
            equal.append(x)
    return sort(lower) + equal + sort(higher)
```

This is easy to reason about and handles duplicates correctly because `equal`
is never recursed into. The cost is memory: every level allocates new lists
holding all the elements of that level, so `O(n)` extra space is live along a
balanced recursion path, but ordered input can produce `n` nested levels whose
unfreed lists hold `O(n^2)` values in total. The repeated copying also adds
constants that in-place partitioning avoids.

Worse, choosing the first element as the pivot is fragile. On already sorted
input, every pivot is the minimum, so `lower` is empty and `higher` has `n - 1`
elements. The recursion depth becomes `n`, the work is `O(n^2)`, and Python-like
languages can hit their recursion limit.

## Bottleneck: Bad Pivot Choice and Repeated Equal Work

Two independent problems appear in the naive version. The first is unbalanced
partitions: first-element or last-element pivots collapse on sorted, reversed,
or adversarial input. The second is equal keys: a two-way partition (`< pivot`
versus `>= pivot`) leaves all copies of the pivot on one side, so an array of
identical values keeps splitting off one empty side and sorting the rest,
turning a uniform input into quadratic work.

Fresh list allocation is a third cost that does not affect asymptotics but adds
significant copying and memory traffic. In-place partitioning solves it with
two indices that swap misplaced values as the scan proceeds, and a third region
for values equal to the pivot removes duplicates from further recursion.

Picking the median of the first, middle, and last values makes sorted,
reversed, and many near-sorted orders produce balanced splits. Note that it
does not guarantee `O(n log n)` on every adversarial input; randomized pivots
or a fallback to heap sort at deep recursion are standard production defenses.

## Optimal: Median-of-Three and In-Place Three-Way Partition

For a subrange `[lo, hi]` with `lo < hi`:

1. Compute `mid = lo + (hi - lo) / 2` with the overflow-safe midpoint.
2. Sort the three sampled values `a[lo]`, `a[mid]`, `a[hi]` and take the
   middle value as `pivot`. The sample values can be sorted in local variables
   without touching the array.
3. Set three pointers: `lt = lo`, `i = lo`, `gt = hi`, and loop while
   `i <= gt`:
   - If `a[i] < pivot`, swap `a[lt]` with `a[i]`, then advance both `lt` and
     `i`.
   - If `a[i] > pivot`, swap `a[i]` with `a[gt]` and decrement `gt` only;
     the value brought in from the right has not been examined yet.
   - Otherwise `a[i] == pivot`; simply advance `i`.
4. When the loop ends, `[lo, lt)` holds values below `pivot`, `[lt, gt]` holds
   values equal to `pivot`, and `(gt, hi]` holds values above `pivot`.
   Recursively sort `[lo, lt - 1]` and `[gt + 1, hi]` when those ranges are
   nonempty.

Partitioning touches each element once, taking `O(n)` time per level. With
balanced splits the recursion has `O(log n)` levels and total time `O(n log n)`
on average. The equal block is nonempty because the pivot value comes from the
array, so all-equal inputs collapse in one partition pass and cost `O(n)`.
Stack space is `O(log n)` on average and `O(n)` in the worst case; the array is
sorted in place with `O(1)` extra working storage per frame.

## Code in Four Languages

Input format matches the other sorting chapters: the first line is `n`, and
the second line holds `n` space-separated integers and is omitted when `n` is
zero. Output is the sorted sequence separated by single spaces, ending with a
newline; for `n = 0` the output is just the newline. All four implementations
use 64-bit values, the median-of-three pivot, and the three-way in-place
partition.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` plus
  `std::swap` from `<utility>`; portable headers only.
- **C17** (`solution.c`): `int64_t` buffers from `malloc` with a small
  `swap_int64` helper and explicit cleanup.
- **Python 3.12+** (`solution.py`): annotated lists with tuple swaps and
  integer floor division for the midpoint.
- **Java** (`Solution.java`): a single public class with `long[]` arrays and
  manual swaps using a temporary variable.

Median-of-three selection in C++20:

```cpp
std::int64_t x = a[static_cast<std::size_t>(lo)];
std::int64_t y = a[static_cast<std::size_t>(mid)];
std::int64_t z = a[static_cast<std::size_t>(hi)];
if (x > y) {
    std::swap(x, y);
}
if (y > z) {
    std::swap(y, z);
}
if (x > y) {
    std::swap(x, y);
}
std::int64_t pivot = y;
```

C17:

```c
int64_t x = a[lo];
int64_t y = a[mid];
int64_t z = a[hi];
if (x > y) {
    swap_int64(&x, &y);
}
if (y > z) {
    swap_int64(&y, &z);
}
if (x > y) {
    swap_int64(&x, &y);
}
int64_t pivot = y;
```

Python 3.12+:

```python
x = a[lo]
y = a[mid]
z = a[hi]
if x > y:
    x, y = y, x
if y > z:
    y, z = z, y
if x > y:
    x, y = y, x
pivot = y
```

Java:

```java
long x = a[lo];
long y = a[mid];
long z = a[hi];
if (x > y) {
    long temp = x;
    x = y;
    y = temp;
}
if (y > z) {
    long temp = y;
    y = z;
    z = temp;
}
if (x > y) {
    long temp = x;
    x = y;
    y = temp;
}
long pivot = y;
```

The three-way scan in C++20:

```cpp
while (i <= gt) {
    if (a[static_cast<std::size_t>(i)] < pivot) {
        std::swap(a[static_cast<std::size_t>(lt)], a[static_cast<std::size_t>(i)]);
        ++lt;
        ++i;
    } else if (a[static_cast<std::size_t>(i)] > pivot) {
        std::swap(a[static_cast<std::size_t>(gt)], a[static_cast<std::size_t>(i)]);
        --gt;
    } else {
        ++i;
    }
}
if (lo < lt) {
    quick_sort(a, lo, lt - 1);
}
if (gt < hi) {
    quick_sort(a, gt + 1, hi);
}
```

C17:

```c
while (i <= gt) {
    if (a[i] < pivot) {
        swap_int64(&a[lt], &a[i]);
        ++lt;
        ++i;
    } else if (a[i] > pivot) {
        swap_int64(&a[gt], &a[i]);
        --gt;
    } else {
        ++i;
    }
}
if (lo < lt) {
    quick_sort(a, lo, lt - 1);
}
if (gt < hi) {
    quick_sort(a, gt + 1, hi);
}
```

Python 3.12+:

```python
while i <= gt:
    if a[i] < pivot:
        a[lt], a[i] = a[i], a[lt]
        lt += 1
        i += 1
    elif a[i] > pivot:
        a[gt], a[i] = a[i], a[gt]
        gt -= 1
    else:
        i += 1
if lo < lt:
    quick_sort(a, lo, lt - 1)
if gt < hi:
    quick_sort(a, gt + 1, hi)
```

Java:

```java
while (i <= gt) {
    if (a[i] < pivot) {
        long temp = a[lt];
        a[lt] = a[i];
        a[i] = temp;
        lt++;
        i++;
    } else if (a[i] > pivot) {
        long temp = a[gt];
        a[gt] = a[i];
        a[i] = temp;
        gt--;
    } else {
        i++;
    }
}
if (lo < lt) {
    quickSort(a, lo, lt - 1);
}
if (gt < hi) {
    quickSort(a, gt + 1, hi);
}
```

## Dry Run: Partitioning `[7, 2, 9, 4, 9, 1, 5]`

The first call covers indices `0..6`. The midpoint is `0 + (6 - 0) / 2 = 3`.
The sampled values are `a[0] = 7`, `a[3] = 4`, and `a[6] = 5`; their median is
`5`, so `pivot = 5`. Start with `lt = 0`, `i = 0`, `gt = 6`.

1. `a[0] = 7 > 5`: swap indices `0` and `6` and decrement `gt` to `5`. Array:
   `[5, 2, 9, 4, 9, 1, 7]`. `i` stays at `0`.
2. `a[0] = 5 == 5`: advance `i` to `1`.
3. `a[1] = 2 < 5`: swap indices `lt = 0` and `i = 1`; advance `lt` to `1` and
   `i` to `2`. Array: `[2, 5, 9, 4, 9, 1, 7]`.
4. `a[2] = 9 > 5`: swap indices `2` and `gt = 5`; decrement `gt` to `4`.
   Array: `[2, 5, 1, 4, 9, 9, 7]`. `i` stays at `2`.
5. `a[2] = 1 < 5`: swap indices `1` and `2`; advance `lt` to `2` and `i` to
   `3`. Array: `[2, 1, 5, 4, 9, 9, 7]`.
6. `a[3] = 4 < 5`: swap indices `2` and `3`; advance `lt` to `3` and `i` to
   `4`. Array: `[2, 1, 4, 5, 9, 9, 7]`.
7. `a[4] = 9 > 5`: swap index `4` with itself (`gt = 4`), then decrement `gt`
   to `3`. The loop exits because `i = 4 > gt = 3`.

The lower region `[0, 2]` is `[2, 1, 4]`, the equal region `[3, 3]` is `[5]`,
and the upper region `[4, 6]` is `[9, 9, 7]`. On `[0, 2]` the median of
`2, 1, 4` is `2`; partition yields `[1]`, `2`, `[4]`, and the single-element
calls return immediately. On `[4, 6]` the median of `9, 9, 7` is `9`; partition
moves `7` left and groups both `9`s in the equal region. The final array is
`[1, 2, 4, 5, 7, 9, 9]`.

The executable trace records 46 steps with 13 comparisons and 9 swaps,
including swaps where the two indices coincide.

## Proof: Partition Invariant and Correct Sorting

:::proof title="Three-way partition and induction on subrange length"
Claim: after `partition(lo, hi)` returns `(lt, gt)`, the range satisfies
`a[j] < pivot` for `lo <= j < lt`, `a[j] == pivot` for `lt <= j <= gt`, and
`a[j] > pivot` for `gt < j <= hi`.

Maintain the invariants of the loop: `a[lo..lt-1] < pivot`,
`a[lt..i-1] == pivot`, `a[gt+1..hi] > pivot`, and the unexamined part is
`a[i..gt]`. Initially `lt = i = lo` and `gt = hi`, so the three settled regions
are empty and the whole range is unexamined.

- If `a[i] < pivot`, swapping `a[i]` with `a[lt]` moves a smaller value to the
  boundary of the lower region and brings an equal value (or the same element
  when `lt == i`) to position `i`; advancing both `lt` and `i` restores the
  invariant.
- If `a[i] > pivot`, swapping `a[i]` with `a[gt]` moves a larger value to the
  start of the upper region and brings an unexamined value into position `i`;
  decrementing `gt` restores the invariant without advancing `i`.
- If `a[i] == pivot`, advancing `i` enlarges the equal region by one.

Each iteration either increases `i` or decreases `gt`, so the loop terminates
with `i = gt + 1` and the invariant becomes the postcondition. The pivot is
one of the array values in `[lo, hi]`, so at least one element equals the
pivot and the equal region `[lt, gt]` is nonempty.

Now induct on the subrange length. Base case: `lo >= hi` returns immediately,
and zero or one element is already sorted. Inductive step: the recursive calls
sort `[lo, lt - 1]` and `[gt + 1, hi]`. By the partition postcondition, every
element left of `lt` is strictly smaller than `pivot`, every element between
`lt` and `gt` equals `pivot`, and every element right of `gt` is strictly
greater. Since both children have length at most `hi - lo` (strictly smaller
than the parent because the equal region is nonempty), the induction hypothesis
applies, and concatenating the three ordered regions leaves `a[lo..hi]` sorted.
:::

## Edge Cases and Common Mistakes

:::callout title="Quick sort traps that show up in reviews"
- **Forgetting the middle region.** With a two-way partition, an all-equal
  array recurses into `n - 1` elements every level, giving `O(n^2)` time. The
  three-way loop moves equals out of both recursive calls.
- **Advancing `i` after swapping from the right.** When `a[i] > pivot`, the
  value swapped in from `gt` has not been examined yet. Incrementing `i` there
  skips an element and can misplace it permanently.
- **Recursing on the pivot position.** Recursing on `[lo, lt]` or `[gt, hi]`
  instead of `[lo, lt - 1]` and `[gt + 1, hi]` leaves equal pivot elements
  inside the next call, adding redundant partition work and breaking the
  strict-shrink argument used in the proof. With the three-way loop an
  all-equal range has `lt == lo`, so `[lo, lt]` happens to hit the base case
  rather than loop forever, but the extra calls still waste work and two-way
  variants can degrade badly. Recurse only on the strictly smaller and
  strictly larger sides.
- **First-element pivot on ordered data.** Sorted and reverse-sorted inputs
  drive first- or last-element pivots to `O(n^2)` depth. Median-of-three avoids
  the common ordered cases, though adversarial inputs still require randomized
  pivots or an introspective fallback.
- **Midpoint overflow.** Use `lo + (hi - lo) / 2` in C, C++, and Java.
- **Empty and single inputs.** Guard `n > 1` before calling, and keep the
  `lo >= hi` base case so single-element subranges return immediately while
  the main loop still prints a newline for `n = 0`.
- **Swapping an index with itself.** `swap(a[k], a[k])` is legal in all four
  implementations, including C's helper; make sure no optimization attempts to
  skip the pointer write in a way that breaks aliasing assumptions.
:::

## Practice

Open the **Sheet** tab and filter by the `quick-sort` and `sorting` tags for
partitioning exercises and selection problems.

- Rewrite the partition to use two-way Hoare-style scanning with a pivot
  *index*, then compare its swap count with the three-way version on
  `tests.json` duplicates.
- Add randomized pivot selection and measure how the recursion depth varies on
  an already sorted array of ten thousand values.
- Find the `k`-th smallest element by recursing into only one side after the
  three-way partition instead of sorting both sides.
- Implement quick sort with an explicit stack and confirm it produces the same
  output on all eight test cases.
- Explain why all-equal input takes `O(n)` time here but `O(n^2)` in a two-way
  implementation.
