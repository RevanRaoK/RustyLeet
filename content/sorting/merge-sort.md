---
title: Merge Sort
volume: sorting
slug: sorting/merge-sort
summary: Recursively sort halves and merge them in linear time for stable ordering.
est_minutes: 18
advanced: false
---

## Why Merge Sort Exists

Insertion sort is wonderful on tiny or nearly ordered inputs, but its nested
shifts collapse on large, scrambled data. Merge sort takes a different stance:
make the problem smaller until sorting is trivial, then combine the small
answers with a single linear pass. The result is a comparison sort whose worst
case is still `O(n log n)`, whose order is stable, and whose access pattern is
friendly to sequential memory and external storage.

The idea rests on one observation: if two lists are already sorted, you can
produce one sorted list from them without ever looking backward. Walk both
lists from the front, repeatedly take the smaller front value, and copy the
unused tail when one side runs out. Merge sort simply repeats that observation
down a recursion tree.

Use merge sort when you need predictable worst-case time, stability for equal
keys, or sequential I/O. Skip it when `O(n)` auxiliary memory is too expensive
or when the input is already almost sorted and an adaptive algorithm can finish
faster. Later in this lesson you will see how bottom-up merging removes the
recursion and how TimSort combines merge sort with adaptivity.

## Visual: Merge Sort in Motion

:::visualizer kind=array_1d title="Merge Sort in motion"
:::

The visualizer plays the trace for `[38, 27, 43, 3, 9, 82, 10]` across 68
steps. The upper row is the working array. A dashed pair marks the two values
being compared, the solid highlight marks the value being moved, and the
pointer badges `l`, `m`, `r`, `i`, `j`, and `k` show the current interval and
merge cursors. The lower row, labelled `aux`, is the merged buffer growing from
left to right. Near the end every value is copied back from `aux` into the
array, and the final step marks the whole array as sorted.

Watch how the recursion drills left first. The array is split into `[38, 27,
43]` and `[3, 9, 82, 10]`; each half is split again until every piece has one
value. Merging starts at the smallest pieces, so by the time the two large
halves meet, each side is already sorted. Step through slowly around the final
merge to see the left and right cursors advance independently while `k` fills
the buffer exactly once per element.

## Brute Force: Insertion Into a Sorted Prefix

The simplest reliable approach is insertion sort. Treat the first element as a
sorted prefix. For each next element, walk left through the prefix, shift every
larger element one slot right, and drop the new element into the gap. After
`i` iterations the first `i` positions are sorted.

```text
for i from 1 to n - 1:
    key = a[i]
    j = i - 1
    while j >= 0 and a[j] > key:
        a[j + 1] = a[j]
        j = j - 1
    a[j + 1] = key
```

This is stable because equal elements are never shifted past each other. On an
already sorted array it performs one comparison per element, which is hard to
beat. On a reversed array, however, every new element crosses the entire
prefix. For 1,024 reversed values that is roughly half a million shifts; a
merge sort on the same input stays near ten thousand comparisons. Selection
sort and bubble sort sit in the same quadratic family without insertion sort's
useful best case.

## Bottleneck: Repeated Work Across the Whole Prefix

Why does insertion sort waste so much effort? Each insertion re-examines and
moves values that were already arranged relative to one another. Information
gathered while placing one element is discarded before the next element is
placed. The same quadratic pattern appears in any approach that compares every
pair or rescans a sorted region from scratch.

Divide and conquer alone does not fix this. Splitting an array in half and
merging by scanning from the start for each output position still costs
`O(n^2)` for an unbalanced merge. The missing ingredient is an `O(n)` merge:
one forward pass over the two sorted halves using two indices. Because each
half is sorted, comparing their current fronts is enough to decide the next
output value, and no element is ever revisited.

There is also a fundamental limit. In the comparison model, `n!` possible
orders must be separated by yes/no comparisons, so any comparison sort needs at
least `Ω(n log n)` comparisons in the worst case. Merge sort's job is to hit
that bound cleanly rather than chase an impossible linear comparison sort.

## Optimal: Split, Solve, Merge

Merge sort follows the recurrence `T(n) = 2T(n/2) + Θ(n)`. The two recursive
calls handle half-sized inputs; the merge pass touches each element once.
Expanding the recurrence gives `Θ(n)` work at each of `log2 n` levels, for
`Θ(n log n)` total time in the best, average, and worst case. The temporary
buffer takes `O(n)` space, and recursion uses `O(log n)` stack frames.

The skeleton is short:

```text
merge_sort(a, l, r):
    if r - l <= 1: return
    m = l + (r - l) / 2
    merge_sort(a, l, m)
    merge_sort(a, m, r)
    merge(a, l, m, r)
```

Intervals are half-open: `[l, m)` and `[m, r)`. The guarded midpoint
`l + (r - l) / 2` avoids overflow that `(l + r) / 2` can cause in fixed-width
integer languages. During merging, compare `a[i] <= a[j]` and take the left
value on ties; using `<` instead would let a right-half equal value jump ahead
of its left-half twin and break stability. Only after one half is exhausted do
we append the remaining values; the tail is already sorted, so it can be copied
directly.

## Code in Four Languages

All four snippets follow one stdin/stdout contract. The first line is `n`; the
second line holds `n` space-separated integers and is omitted when `n` is zero.
Output is one line of sorted integers separated by single spaces, ending with a
newline. For `n = 0` the output is just the newline. Every implementation uses
64-bit integers, the same guarded midpoint, the same `<=` tie rule, and a
single reusable temporary buffer.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` with `std::size_t`
  indices; portable standard headers only.
- **C17** (`solution.c`): `int64_t` arrays with `malloc`, `SCNd64`/`PRId64`
  formatting, and explicit cleanup on every exit path.
- **Python 3.12+** (`solution.py`): annotated lists and integer indices,
  reading raw stdin bytes for predictable tokenization.
- **Java** (`Solution.java` in OpenJDK 17–25+): a single `public class
  Solution` using buffered character input and `long[]` arrays.

The merge core is the same shape in each language:

C++20:

```cpp
while (i < m && j < r) {
    if (a[i] <= a[j]) {
        tmp[k] = a[i];
        ++i;
    } else {
        tmp[k] = a[j];
        ++j;
    }
    ++k;
}
while (i < m) {
    tmp[k] = a[i];
    ++i;
    ++k;
}
while (j < r) {
    tmp[k] = a[j];
    ++j;
    ++k;
}
for (std::size_t t = l; t < r; ++t) {
    a[t] = tmp[t];
}
```

C17:

```c
while (i < m && j < r) {
    if (a[i] <= a[j]) {
        tmp[k] = a[i];
        ++i;
    } else {
        tmp[k] = a[j];
        ++j;
    }
    ++k;
}
while (i < m) {
    tmp[k] = a[i];
    ++i;
    ++k;
}
while (j < r) {
    tmp[k] = a[j];
    ++j;
    ++k;
}
for (size_t t = l; t < r; ++t) {
    a[t] = tmp[t];
}
```

Python 3.12+:

```python
while i < m and j < r:
    if values[i] <= values[j]:
        tmp[k] = values[i]
        i += 1
    else:
        tmp[k] = values[j]
        j += 1
    k += 1
while i < m:
    tmp[k] = values[i]
    i += 1
    k += 1
while j < r:
    tmp[k] = values[j]
    j += 1
    k += 1
for t in range(l, r):
    values[t] = tmp[t]
```

Java:

```java
while (i < m && j < r) {
    if (a[i] <= a[j]) {
        tmp[k] = a[i];
        i++;
    } else {
        tmp[k] = a[j];
        j++;
    }
    k++;
}
while (i < m) {
    tmp[k] = a[i];
    i++;
    k++;
}
while (j < r) {
    tmp[k] = a[j];
    j++;
    k++;
}
for (int t = l; t < r; t++) {
    a[t] = tmp[t];
}
```

## Dry Run: Sorting Seven Values

Trace `[38, 27, 43, 3, 9, 82, 10]` by hand.

1. **Split.** `[0, 7)` splits at `m = 3` into `[38, 27, 43]` and
   `[3, 9, 82, 10]`. The left half splits at `m = 1` into `[38]` and
   `[27, 43]`; the right half splits at `m = 5` into `[3, 9]` and `[82, 10]`.
   Single elements need no work.
2. **Merge `[27]` and `[43]`.** Compare `27 <= 43`, take `27`; the left side
   is empty, so append `43`. Result: `[27, 43]`.
3. **Merge `[38]` and `[27, 43]`.** Compare `38 <= 27` is false, take `27`.
   Next compare `38 <= 43` is true, take `38`. Left side is empty, append
   `43`. Result: `[27, 38, 43]`.
4. **Merge `[3]` and `[9]`.** Compare `3 <= 9`, take `3`, append `9`. Result:
   `[3, 9]`.
5. **Merge `[82]` and `[10]`.** Compare `82 <= 10` is false, take `10`,
   append `82`. Result: `[10, 82]`.
6. **Merge `[3, 9]` and `[10, 82]`.** Compare `3 <= 10`, take `3`; compare
   `9 <= 10`, take `9`; left side is empty, append `10`, then `82`. Result:
   `[3, 9, 10, 82]`.
7. **Final merge `[27, 38, 43]` and `[3, 9, 10, 82]`.** The comparisons are
   `27 <= 3` false, `27 <= 9` false, `27 <= 10` false, `27 <= 82` true,
   `38 <= 82` true, `43 <= 82` true. The selected values are `3, 9, 10, 27,
   38, 43`; the right remainder `82` is appended. Result:
   `[3, 9, 10, 27, 38, 43, 82]`.

Across the whole run the trace records 13 comparisons and 20 buffered
positions copied back into the array. Notice that no comparison ever revisits
an element to relocate it later: once a value leaves a merge, it joins the
sorted output of that merge.

## Proof: Correctness and Stability

:::proof title="Induction on interval length"
Claim: for every call `merge_sort(a, l, r)` with `0 <= l <= r <= n`, the call
leaves `a[l..r]` nondecreasing and preserves the original relative order of
equal elements, while leaving positions outside `[l, r)` untouched.

Base case: `r - l <= 1`. An empty interval or a single element is already
nondecreasing, contains no out-of-order pair, and the function returns without
writing anything. Outside positions are untouched.

Inductive step: let `r - l > 1`, so each half `[l, m)` and `[m, r)` is strictly
shorter than `[l, r)`. By the induction hypothesis, the two recursive calls
sort their halves and keep equal elements in their original relative order.
Now consider the merge loop. Its invariant is that `tmp[l..k)` contains the
smallest `k - l` values of the combined interval in nondecreasing order, and
`a[i]` and `a[j]` are the smallest values not yet merged from the left and
right halves respectively. Because both halves are sorted, the smaller of
`a[i]` and `a[j]` is the smallest remaining value overall; the comparison
places exactly that value at `tmp[k]` and advances the matching cursor, so the
invariant holds for `k + 1`. When one half empties, every remaining value of
the other half is at least the last value written, so appending the tail in
order keeps the prefix nondecreasing. Copying `tmp[l..r)` back therefore makes
`a[l..r]` sorted and overwrites only that interval.

For stability, suppose two equal values appear in the input, one earlier in
the left half and one later in the right half. Their recursive halves preserve
that order by the induction hypothesis. When they reach the merge fronts
together, `a[i] <= a[j]` is true, so the left value is emitted first. Equal
values within one half never share a merge until a later level, and the same
rule protects them there. Thus equal keys retain their original order.

Termination is immediate: every recursive call has length at most half of its
caller's interval, and each merge loop advances `i` or `j` on every iteration.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls that break merge sort"
- **Midpoint overflow.** `l + r` can overflow in fixed-width integers when the
  array is huge. Use `l + (r - l) / 2` in C, C++, and Java.
- **Unstable comparison.** Writing `a[i] < a[j]` instead of `a[i] <= a[j]`
  sends ties to the right half first, reversing equal elements. Keep `<=` so
  the left side wins ties.
- **Half-open confusion.** Treat the interval as `[l, r)` with exclusive `r`.
  The base case `r - l <= 1` handles empty slices from zero-length input as
  well as single elements.
- **Forgetting the copy-back.** Merging into a temporary buffer is invisible
  until the merged range is written back to the original array.
- **Clearing the buffer per merge.** If the merge iterates over the whole
  buffer instead of only `[l, r)`, stale values from earlier merges leak into
  the result. Reset `k` to `l` before each merge.
- **Allocating per recursive call.** A fresh temporary array at each node
  raises allocation overhead and can hurt cache behavior. Allocate one buffer
  of size `n` and reuse it.
- **Empty and single-element input.** The stdin protocol still expects a
  newline for `n = 0` and one value for `n = 1`; do not skip printing just
  because nothing was moved.
:::

:::advanced
## Bottom-Up Merge Sort and TimSort

The top-down version is elegant, but recursion is not essential. Bottom-up
merge sort starts with `width = 1` and merges adjacent runs of that width:
`[0, 1)` with `[1, 2)`, `[2, 3)` with `[3, 4)`, and so on. After each pass,
`width` doubles until it reaches `n`. Widths follow the same doubling pattern
as the recursion levels, so the time remains `O(n log n)` and the buffer is
still reused once. The gain is no recursion stack at all, plus simple loop
control that can be easier to reason about when `n` grows large.

One practical detail for bottom-up merging is the final run. If `m = l + width`
is already at or past `r`, there is nothing to merge. Otherwise the second
run may end before `l + 2 * width`; clamp `r` to `min(r, n)` and keep the same
merge routine. Stability still depends on the `<=` tie rule.

TimSort is the real-world refinement used by Python and Java. Instead of
splitting into fixed halves, it scans the input for natural ascending or
strictly descending runs, reverses descending runs while preserving stability,
and uses insertion sort and binary insertion sort to extend short runs to a
minimum size. It then merges runs through a size-balanced stack, using galloping
mode when one run is much longer than the other so data with long ordered
stretches finishes faster. The lesson to carry forward is that merge sort's
linear merge is a building block: recursion, iteration, and run detection are
strategies for choosing which sorted pieces to combine next.
:::

## Practice

Open the **Sheet** tab and filter by the `merge-sort` tag or the chapter
`sorting/merge-sort` for problems that exercise splitting, merging, and sorting
variants. Work through them after you can reproduce the algorithm without
looking at the snippets.

- Implement merge sort from memory in all four languages, then compare your
  line-by-line trace on `[38, 27, 43, 3, 9, 82, 10]` with the visualizer.
- Test the local runner with the seven cases in `tests.json`, including the
  blank line for empty input and the 100-value pseudo-random case.
- Write a function that merges two already sorted arrays without allocating a
  new output array, then adapt it to merge from right to left when only the end
  of a larger array has free space.
- Count inversions during the merge step: when a right value is smaller than
  `a[i]`, every remaining element in the left half forms an inversion with it.
  This turns merge sort into an `O(n log n)` inversion counter.
- Explain out loud why `<=` is necessary for stability and why the guarded
  midpoint matters; both are common interview and code-review checks.
- Try bottom-up merge sort on an array whose length is not a power of two and
  verify that every partial run is handled exactly once.
