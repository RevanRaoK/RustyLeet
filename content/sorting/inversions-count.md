---
title: Inversions Count
volume: sorting
slug: sorting/inversions-count
summary: Count out-of-order pairs during merge sort in O(n log n) time.
est_minutes: 20
advanced: true
---

## Why Count Inversions

An inversion is a pair of indices `i < j` whose values are out of order:
`a[i] > a[j]`. The number of inversions measures how far a sequence is from
being sorted: an already sorted array has zero, a strictly reversed array of
length `n` has `n(n - 1)/2`, and two arrays that differ by one adjacent swap
have counts that differ by exactly one. That sensitivity makes inversion counts
useful for ranking preferences, measuring similarity between orderings, and
tracking how much work a sorting algorithm performs.

Counting inversions also exposes a deeper lesson about divide and conquer. The
brute-force definition mentions every pair, but merge sort already compares
elements from two sorted halves in a way that knows, at a glance, how many
cross pairs are inverted. With a single extra counter update, sorting and
count computation happen in the same `O(n log n)` pass.

## Visual: Counting Cross Inversions While Merging

:::visualizer kind=array_1d title="Inversions count on [4, 1, 3, 2]"
:::

The visualizer traces the algorithm across 37 steps on `[4, 1, 3, 2]`, whose
answer is `4`. The pointer badges `l`, `m`, `r`, `i`, `j`, and `k` mark the
interval and the two merge cursors, while the lower `aux` row shows the merged
buffer growing left to right. The comparison markers highlight the two front
elements being compared.

The recursion first sorts `[4, 1]` into `[1, 4]` and counts one inversion
between them, then sorts `[3, 2]` into `[2, 3]` and counts one more. During the
final merge, the right value `2` arrives while `4` waits in the left half, so
both that `2` and the later `3` each form an inversion with `4`. The counter
jumps from `2` to `3` and then to `4`. Equality never adds a count because the
merge takes from the left half when `a[i] <= a[j]`.

## Brute Force: Check Every Pair

The definition translates directly into two nested loops:

```text
count = 0
for i from 0 to n - 1:
    for j from i + 1 to n - 1:
        if a[i] > a[j]:
            count = count + 1
return count
```

Every pair is inspected exactly once, so the answer is certainly correct and
the strict `>` matches the definition (equal values are not inversions). The
problem is the running time: `O(n^2)` comparisons. An array of 100,000 elements
forces roughly five billion pair checks, which is far too slow in any
interview or production setting.

## Bottleneck: Pairwise Work Ignores Sorted Structure

The nested loop repeats comparisons that sorting would make redundant. If you
know that a block of elements is sorted, then for a value `x` arriving from
another block you can determine in one step how many elements of that block
are greater than `x`: all of them that lie to the right of the current
position, because sorted order puts smaller values first. Counting them one by
one throws away that structure.

Merge sort creates exactly this situation at every merge: both halves are
already sorted, and the merge walks them from left to right. When the next
output value comes from the right half, it is smaller than the current left
front, and therefore smaller than every remaining left element. The number of
new inversions is the length of that remaining left suffix. That single
subtraction replaces potentially `O(n)` individual pair checks.

So the goal is to piggyback a counter on the linear merge step, giving the
recurrence `T(n) = 2T(n/2) + O(n)` and total time `O(n log n)`. Because the
maximum count for `n` elements is `n(n - 1)/2`, use 64-bit counters in C, C++,
and Java; for inputs around 100,000 the answer already crosses 32-bit range.

## Optimal: Merge Sort With a Cross Counter

Keep the standard merge sort on half-open intervals `[l, r)` with the guarded
midpoint `m = l + (r - l) / 2`. Each call returns the number of inversions
whose indices both lie in `[l, r)`:

```text
sort_count(a, tmp, l, r):
    if r - l <= 1:
        return 0
    m = l + (r - l) / 2
    inversions = sort_count(a, tmp, l, m) + sort_count(a, tmp, m, r)
    i = l
    j = m
    k = l
    while i < m and j < r:
        if a[i] <= a[j]:
            tmp[k] = a[i]
            i = i + 1
        else:
            tmp[k] = a[j]
            inversions = inversions + (m - i)
            j = j + 1
        k = k + 1
    copy remaining left and right tails into tmp, then copy tmp[l..r) back to a
    return inversions
```

The merged array is sorted just like ordinary merge sort, but the `else` branch
does double duty: before advancing `j`, it adds `m - i`, the number of left
elements from `i` through `m - 1` that are still waiting. All of them are
greater than `a[j]` (otherwise the `<=` branch would have taken the left value
first), and all of them appear before index `j` in the original array because
the left half starts at `l`. Each such pair is a cross inversion.

Using `a[i] <= a[j]` on the left branch is deliberate. If equal values went to
the right branch, the counter would add `m - i` for elements that are equal,
not strictly greater, overcounting duplicates. Time is `O(n log n)` in all
cases, auxiliary space is `O(n)` for the shared buffer, and recursion depth is
`O(log n)`.

## Code in Four Languages

Stdin contract: the first line is `n`; the second line holds `n` space-separated
integers and is omitted when `n` is zero. Output is the inversion count as one
64-bit integer followed by a newline. Empty and single-element inputs print
`0`.

- **C++20** (`solution.cpp`): recursive helper returns `std::int64_t`, uses
  `std::size_t` interval indices, and shares one temporary vector.
- **C17** (`solution.c`): `int64_t` arrays and counter, `size_t` indices,
  `SCNd64`/`PRId64` conversion macros, and `free` on every exit path.
- **Python 3.12+** (`solution.py`): annotated `list[int]` arguments and an
  arbitrary-precision `int` counter.
- **Java** (`Solution.java`): a single public class using `long[]` arrays,
  `int` indices, and a `long` counter.

The merge-and-count core in C++20:

```cpp
while (i < m && j < r) {
    if (a[i] <= a[j]) {
        tmp[k] = a[i];
        ++i;
    } else {
        tmp[k] = a[j];
        inversions += static_cast<std::int64_t>(m - i);
        ++j;
    }
    ++k;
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
        inversions += (int64_t)(m - i);
        ++j;
    }
    ++k;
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
        inversions += m - i
        j += 1
    k += 1
```

Java:

```java
while (i < m && j < r) {
    if (a[i] <= a[j]) {
        tmp[k] = a[i];
        i++;
    } else {
        tmp[k] = a[j];
        inversions += (long) (m - i);
        j++;
    }
    k++;
}
```

## Dry Run: `[4, 1, 3, 2]`

1. **Split.** `[0, 4)` splits at `m = 2` into `[0, 2)` and `[2, 4)`. The left
   pair splits into single elements, as does the right pair.
2. **Merge `[4]` and `[1]`.** Compare `4 <= 1` false, so take right `1` into the
   buffer and add `m - i = 1 - 0 = 1` for the pair `(4, 1)`. The left tail `4`
   is appended; after copying back the interval is `[1, 4]` and the left half
   contributed `1` inversion.
3. **Merge `[3]` and `[2]`.** Compare `3 <= 2` false, take `2` and add
   `m - i = 3 - 2 = 1` for `(3, 2)`. Append `3`, copy back: `[2, 3]`, right
   half contributed `1` inversion.
4. **Merge `[1, 4]` and `[2, 3]`.** Start with subtotal `1 + 1 = 2`.
   - Compare `1 <= 2` true: take left `1`.
   - Compare `4 <= 2` false: take right `2` and add `m - i = 2 - 1 = 1` for
     `(4, 2)`; subtotal `3`.
   - Compare `4 <= 3` false: take right `3` and add `2 - 1 = 1` for `(4, 3)`;
     subtotal `4`.
   - Right half is exhausted; append the remaining left value `4`. Copy the
     buffer back: `[1, 2, 3, 4]`.
5. **Answer.** Four inversions total: `(4,1)`, `(4,3)`, `(4,2)`, and `(3,2)`.

For a fully reversed array of 100 elements, every pair is inverted, so the
answer is `100 * 99 / 2 = 4950`; that input is included in `tests.json` to
exercise the full recursion and the 64-bit counter.

## Proof: Every Inversion Counted Exactly Once

:::proof title="Induction on interval length with a cross-inversion lemma"
Lemma (cross inversions): during the merge of sorted halves `a[l..m)` and
`a[m..r)`, when the algorithm executes the right branch for `a[j]`, the number
of cross inversions whose right endpoint is `a[j]` equals `m - i`, where `i`
is the current left cursor.

Proof of lemma: the merge has already emitted the smallest elements not yet
consumed from either half. Prior to this step, the left cursor is at `i` and
every left element from `l` to `i - 1` has already been emitted before `a[j]`
in merged order, while `a[i..m)` remains. The branch condition says `a[i] >
a[j]`. Since the left half is sorted, `a[k] >= a[i] > a[j]` for every `k` in
`[i, m)`, so all `m - i` remaining left elements are greater than `a[j]` and
form inversions with it. Conversely, any left element already emitted was `<=`
some earlier right front, in particular it was `<=` every later right element
because the right half is sorted; hence it is at most `a[j]` and does not form
an inversion with `a[j]`. All `m - i` counted pairs are cross inversions
(index from left half before index from right half), and no other cross
inversion has `a[j]` as its right endpoint. When the left branch emits `a[i]`,
no remaining right value is smaller than it (otherwise the right branch would
have fired), so emitting a left value adds no inversions.

Theorem: for every call `sort_count(a, tmp, l, r)`, the call sorts `a[l..r)`
and returns exactly the number of inversions with both indices in `[l, r)`.

Base case: `r - l <= 1` returns `0`; an interval of zero or one element has no
pair and is already sorted.

Inductive step: let `m` split the interval into two strictly shorter halves.
By induction, the two recursive calls sort each half and return the exact
counts of inversions lying entirely inside `[l, m)` and inside `[m, r)`.
Every inversion in `[l, r)` falls into exactly one of three disjoint groups:
both endpoints in the left half, both in the right half, or one in each
(cross). The recursive sums count the first two groups. The merge lemma shows
the counter in the merge loop adds each cross inversion exactly once. The merge
also produces a sorted interval, because it always emits the smaller front
value and uses `<=` to keep equal values in stable order. Summing the two
recursive results and the cross additions therefore gives the exact total,
which is returned.
:::

## Edge Cases and Common Mistakes

:::callout title="Inversion counting mistakes"
- **Counting equal pairs.** Inversions require strict `a[i] > a[j]`. Use
  `a[i] <= a[j]` on the left-take branch so equal values never add `m - i`.
- **32-bit overflow.** The count can reach `n(n - 1)/2`. Use `int64_t` in C
  and C++, `long` in Java, and Python's arbitrary precision `int`.
- **Loop half-open bounds.** Right bound `r` is exclusive. The base case is
  `r - l <= 1`; the split uses the guarded midpoint `l + (r - l) / 2`.
- **Adding the wrong suffix count.** The number of waiting left elements is
  `m - i`, not `m - i + 1` and not `r - j`. The current left front `a[i]` is
  still included in the suffix, so it is `m - i`.
- **Forgetting to copy the buffer back.** The counter work is correct, but a
  later merge needs the sorted half in the original array. Copy `tmp[l..r)`
  back after every merge.
- **Reusing stale buffer positions.** Reset `k = l` at the start of each merge
  and reset the cursors `i = l`, `j = m`; otherwise values from earlier merges
  leak into the result.
- **Empty and single inputs.** Both must print `0` and a newline; skip the
  temporary buffer allocation when `n` is zero or one.
:::

:::advanced
## Counting Inversions With a Fenwick Tree

Merge sort is not the only `O(n log n)` route. A Fenwick tree (binary indexed
tree) can count inversions by scanning the array from right to left and asking,
for each value `x`, how many already-seen values are strictly smaller than `x`.
The sum of those prefix counts is the inversion total.

Values can be huge or negative, so first coordinate-compress them: sort a copy
of the array, remove duplicates, and replace each element by its 1-based rank
in that sorted order. Processing from right to left, the number of elements
larger than `x` that appear to its right is the number of inversions where `x`
is the left endpoint; equivalently, count how many processed values have rank
strictly less than `rank(x)` for inversions where the processing order is
reversed. At each step query the prefix sum up to `rank(x) - 1`, add it to the
64-bit answer, then increment the tree at `rank(x)`. Each query and update
costs `O(log n)` for a total of `O(n log n)` time and `O(n)` space.

Compared with the merge-sort method, the Fenwick version separates sorting and
counting into two phases, needs coordinate compression, and uses slightly more
code and memory. It wins when you already maintain a Fenwick tree for other
queries or need to answer inversion counts on streaming prefixes, where
updating the answer as each new element arrives is a single prefix query plus
one tree update. Keep the 64-bit answer type either way.
:::

## Practice

Open the **Sheet** tab and filter by the `inversions-count` and `sorting` tags
for order-statistic and merge-based counting exercises.

- Derive the inversion count of a reversed array of length `n` and verify the
  formula against the 100-element case in `tests.json` (`4950`).
- Modify the merge to count pairs with `a[i] >= a[j]` (non-strict) and explain
  how duplicates change the answer and the `<=` tie rule.
- Implement the Fenwick-tree variant described in the advanced section and
  compare its outputs with the merge-sort version on all test cases.
- Count inversions using bottom-up merge sort without recursion, keeping the
  same cross-inversion update.
- Use the inversion count to measure how many adjacent swaps are needed to
  sort an array, and explain why each swap changes the count by exactly one.
