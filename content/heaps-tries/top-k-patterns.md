---
title: Top-K Patterns
volume: heaps-tries
slug: heaps-tries/top-k-patterns
summary: Use bounded heaps to keep the k smallest or largest items streaming.
est_minutes: 18
advanced: false
---

## Why Top-K Needs a Bounded Heap

Finding the largest element is one scan. Finding the k largest elements with a
full sort costs `O(n log n)` time and stores every item, which is wasteful
when `k` is small or when the data arrives as a stream and cannot be revisited.
The top-k pattern keeps only `k` candidates at any moment and discards the
rest as soon as they cannot make the final cut.

The counter-intuitive part is which heap to use. To keep the `k` largest
values, maintain a **min-heap** of size `k`. Its root is the smallest value
currently kept, so it acts as the admission threshold: a new value larger than
the root evicts the root and takes its place. If the new value is not larger,
it cannot belong to the top `k`, and we skip it in constant time. To keep the
`k` smallest values, flip the comparison and maintain a max-heap of size `k`.

## Visual: Streaming Seven Values Into Three Slots

:::visualizer kind=tree_heap_trie title="Bounded min-heap for k largest"
:::

The trace processes the stream `7, 2, 9, 4, 1, 11, 5` with `k = 3`. The heap
grows to three elements after `7, 2, 9`, with `2` at the root. When `4`
arrives it beats the root `2`, replaces it, and checks its children `7` and
`9`; since `4` is no larger than both, sift-down stops immediately and the
heap is `[4, 7, 9]`. Value `1` is not larger than the root `4`, so the skip
step leaves the heap untouched. Value `11` beats the root `4`, replaces it,
and swaps down with the smaller child `7` to give `[7, 11, 9]`. Finally `5`
is not larger than the root `7`, so it is discarded.

The heap array at the end holds `{7, 11, 9}`. Sorting those three values in
descending order gives the answer `11 9 7`. Notice that the heap itself does
not keep the survivors sorted; it only guarantees the smallest kept value is
at the root, which is exactly the threshold needed for admission.

## Brute Force: Sort Everything and Slice

The obvious solution collects all `n` values, sorts them in descending order,
and takes the first `k` (clamped to `n`). Sorting costs `O(n log n)` time and
`O(n)` space, or `O(k)` extra if you use a partial sort. For small inputs this
is hard to beat in constant factors and is often the right first version.

It becomes a bottleneck when `k` is much smaller than `n`, when `n` is too
large to fit comfortably in memory, or when items arrive one at a time through
a stream. Sorting also does more work than necessary: it orders all `n - k`
rejected items relative to one another even though nobody asked for their
ranks.

## Bottleneck: Ordering Rejected Items

The full sort wastes effort ranking values that will never appear in the
answer. A selection algorithm such as Quickselect can find the k-th order
statistic in expected `O(n)` time, then partition to isolate the top `k`, but
it needs the whole array in memory and mutates it; it is not streaming.

A bounded min-heap keeps the working set at size `k`. Every new item is
compared once against the root. Rejected items cost `O(1)`; accepted items
cost `O(log k)` to replace the root and sift down. Across `n` items the total
is `O(n log k)` time and `O(k)` space, which is excellent for streaming and for
large `n` with modest `k`.

## Optimal: Min-Heap of Size K for Largest Values

```text
heap = empty min-heap
for value in stream:
    if heap.size < k:
        push value into heap          # sift up
    else if k > 0 and value > heap[0]:
        heap[0] = value
        sift down from index 0
answer = sort heap in descending order
```

Ties are handled cleanly: the condition is strictly `value > heap[0]`, so if a
new value equals the threshold, keeping the existing one is fine because the
multiset of top-k values is identical either way. Duplicates already in the
stream are counted separately, so `[5, 5, 1]` with `k = 2` returns `5 5`.

The final sort of at most `k` values costs `O(k log k)`, which is dominated by
`O(n log k)` for large `n`. If the output only needs to be unordered, skip the
sort. Another variant pops the heap repeatedly to emit ascending order; that
costs `O(k log k)` too and frees each slot as it goes.

## Code in Four Languages

Input is two header tokens `n` and `k` followed by `n` integer tokens. If `k`
is negative it is treated as zero, and if `k > n` it is clamped to `n`. Output
is one line containing the `k` largest values in non-increasing order,
separated by single spaces. When `k` is zero or `n` is zero, the output is a
single newline. All values and sums use signed 64-bit integers.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` working heap with a
  local `sift_down` helper and `std::sort` with `std::greater`.
- **C17** (`solution.c`): a `malloc`-sized heap of at most `k` entries and
  `qsort` with a descending comparator.
- **Python 3.12+** (`solution.py`): an annotated list heap and `list.sort`.
- **Java** (`Solution.java`): one `public class Solution` with a `long[]` heap
  of exact size `k` and `Arrays.sort` over the occupied prefix.

Every language compares a new value against `heap[0]` and replaces only the
root when it is strictly larger:

C++20:

```cpp
if (heap.size() < k) {
    heap.push_back(value);
    // sift up from the new last index
} else if (k > 0 && value > heap[0]) {
    heap[0] = value;
    sift_down(heap, 0);
}
```

C17:

```c
if (size < k) {
    heap[size] = value;
    // sift up from pos = size; size++
} else if (k > 0 && value > heap[0]) {
    heap[0] = value;
    sift_down(heap, size, 0);
}
```

Python 3.12+:

```python
if len(heap) < k:
    heap.append(value)
    # sift up from the last index
elif k > 0 and value > heap[0]:
    heap[0] = value
    sift_down(heap, 0)
```

Java:

```java
if (size < k) {
    heap[size] = value;
    // sift up from pos = size; size++
} else if (k > 0 && value > heap[0]) {
    heap[0] = value;
    siftDown(heap, size, 0);
}
```

## Dry Run: Stream `7, 2, 9, 4, 1, 11, 5` With `k = 3`

1. `7`: heap has room; array `[7]`.
2. `2`: append, parent `7 > 2`, swap; array `[2, 7]`.
3. `9`: append, parent `2 <= 9`; array `[2, 7, 9]`.
4. `4`: heap full and `4 > 2`, replace root -> `[4, 7, 9]`; children `7` and
   `9`, smaller is `7`, and `4 <= 7`, so no swap is needed; array stays
   `[4, 7, 9]`.
5. `1`: `1 <= 4`, discard; array stays `[4, 7, 9]`.
6. `11`: `11 > 4`, replace root -> `[11, 7, 9]`; smaller child is `7`, swap
   -> `[7, 11, 9]`; index `1` has no children, stop.
7. `5`: `5 <= 7`, discard; array stays `[7, 11, 9]`.
8. Sort survivors descending: `11 9 7`. The rejected values `1` and `5`, and
   the evicted values `2` and `4`, cannot be in the top three.

## Proof: The Heap Holds a Top-K Multiset

:::proof title="Induction over stream elements"
Claim: after processing any prefix of the stream, the bounded min-heap holds
exactly the `min(k, processed)` largest values of that prefix as a multiset,
and the root is the smallest value currently held.

Base case: before any item the heap is empty, which matches the top zero
values of an empty prefix.

Inductive step: suppose the claim holds after a prefix `P`, and let the next
value be `x`.

- If the heap has fewer than `k` items, every item of `P` must be kept, and
  appending `x` with sift-up keeps all of them while restoring the heap
  property. The heap now contains all `|P| + 1` values, which are the top
  values of the new prefix.
- If the heap is full and `x <= heap[0]`, the root is the smallest value in
  the heap `H`, and `H` already contains `k` values from `P`, each at least
  `x`. Any selection of `k` largest values from `P + x` can therefore keep
  `H` (if `x` equals the root, replacing one root copy with `x` yields the
  same multiset); leaving the heap unchanged preserves a valid top-`k`
  multiset.
- If the heap is full and `x > heap[0]`, choose one occurrence of the root
  value as the element that drops out. Every other held value is at least the
  root, and every value of `P` not in `H` is at most the root because `H`
  contains the `k` largest values of `P`. Since `x` is strictly larger than
  the root, replacing that one root occurrence with `x` yields `k` values
  that are at least every excluded value, so it is a valid top-`k` multiset
  of `P + x`. Replacing the root with `x` and sifting down restores the
  min-heap property on that multiset.

Each sift-down swap exchanges a parent with its smaller child, preserving the
heap property on all untouched edges and moving any violation downward, so it
terminates at a leaf or a valid position. After the entire stream, the heap
holds the global top-k multiset; sorting it in descending order prints the
answer in non-increasing order. Duplicates are counted with multiplicity:
when `x` equals the root, keeping the existing copy or replacing it with an
equal copy yields the same multiset of values.
:::

## Edge Cases and Common Mistakes

:::callout title="Top-k pitfalls"
- **Wrong heap polarity.** Keeping the k largest values needs a min-heap at
  the root so the smallest kept candidate is the threshold. A max-heap would
  hide the weakest survivor.
- **`k = 0` or empty input.** Clamp `k` to zero and print an empty line; never
  access `heap[0]` when `k == 0`.
- **`k > n`.** Clamp `k` to `n` so every value is kept and the output is the
  full stream sorted descending.
- **Duplicates.** Count equal values individually; do not deduplicate unless
  the problem explicitly asks for distinct values.
- **Forgetting the final order.** The heap array is not sorted; sort the
  survivors descending or pop them in ascending order and reverse.
- **Integer width.** Priorities can be negative or large; use signed 64-bit
  keys throughout and print with `PRId64` in C.
- **Streaming memory.** Keep only `k` entries; reading the entire input into a
  list is unnecessary for the heap algorithm even if this chapter's stdin
  protocol provides all values up front. Rewrite the loop to consume one
  token at a time when embedding in a streaming pipeline.
:::

## Practice

Open the **Sheet** tab and filter by `heaps-tries/top-k-patterns` for selection
and streaming order-statistic tasks. Decide before coding whether the heap
should be min or max.

- Return the k smallest values with a max-heap of size `k`.
- Find the k-th largest value with a min-heap of size `k`; the heap root after
  the scan is the answer without a final sort.
- Keep the k most frequent values by scanning a frequency map and heaping
  `(count, value)` pairs with tie-breaking rules.
- Maintain the median of a stream with a max-heap for the lower half and a
  min-heap for the upper half, balancing sizes after each insertion.
- Compare this bounded heap against sorting on a large stream and explain when
  each wins in practice.
- Run the eight cases in `tests.json`, including zero `k`, empty input,
  duplicates, negatives, and `k > n`, across all four languages.
