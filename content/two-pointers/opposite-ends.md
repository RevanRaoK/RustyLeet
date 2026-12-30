---
title: Opposite Ends
volume: two-pointers
slug: two-pointers/opposite-ends
summary: Converge two indices from both boundaries to prune a search space safely.
est_minutes: 14
advanced: false
---

## Why Converge From Opposite Ends

Many problems ask about a pair of positions in a **sorted** array: two values
that add to a target, the container holding the most water, or the palindrome
test that compares mirror characters. A naive search checks every pair in
`O(n^2)`. Two pointers starting at the two ends turn that into a single `O(n)`
walk whenever the sorted order gives us a way to discard whole groups of
candidates after one comparison.

The idea is a conversation between the smallest remaining value and the
largest remaining value. After comparing their sum with the target, one of the
two pointers can always move inward without losing any possible answer. The
array shrinks by one position per step, so at most `n` steps occur, and no
auxiliary array is needed. The same shrinking boundary pattern later powers
binary-search-style narrowing, partition steps, and palindrome checks.

## Visual: Converging Pointers on a Sorted Array

:::visualizer kind=array_1d title="Finding a pair that sums to 9"
:::

The trace searches `[-8, -3, 2, 4, 7, 11, 15]` for a pair summing to `9`. The
pointer badges `l` and `r` mark the two ends of the current candidate window.
Each compare step highlights both candidate cells and shows the sum; the
following move step advances `l` when the sum is too small or pulls `r`
backward when the sum is too large. Watch the candidate interval shrink:

- `l = 0`, `r = 6`: `-8 + 15 = 7 < 9`, so `l` advances.
- `l = 1`, `r = 6`: `-3 + 15 = 12 > 9`, so `r` retreats.
- `l = 1`, `r = 5`: `-3 + 11 = 8 < 9`, so `l` advances.
- `l = 2`, `r = 5`: `2 + 11 = 13 > 9`, so `r` retreats.
- `l = 2`, `r = 4`: `2 + 7 = 9`, and the found step returns indices `(2, 4)`.

Eleven steps cover the entire search. Every moved pointer eliminated a whole
row or column of candidate pairs that could never have matched.

## Brute Force: Check Every Pair

The direct approach uses two nested loops and treats each pair of distinct
indices as a candidate:

```text
for i from 0 to n - 1:
    for j from i + 1 to n - 1:
        if a[i] + a[j] == target:
            return (i, j)
return no pair
```

It runs in `O(n^2)` time and `O(1)` space, needs no sorted input, and is easy
to trust on tiny arrays. The waste is visible immediately: each `a[i]` is
re-added to every later element even though sorted order tells us which
direction to look. For `n = 100,000` the nested loops perform around five
billion comparisons.

## Bottleneck: Re-Testing Pairs That Sorted Order Rules Out

Suppose the current ends are `l` and `r` and `a[l] + a[r] < target`. Because
the array is sorted, every index `j` with `l < j <= r` satisfies
`a[j] <= a[r]`. Therefore

```text
a[l] + a[j] <= a[l] + a[r] < target
```

so the fixed value `a[l]` cannot form a valid pair with any index remaining in
the window. We can discard index `l` entirely and increment `l`. The symmetric
argument applies when the sum exceeds the target: every index `k` with
`l <= k < r` has `a[k] >= a[l]`, so `a[k] + a[r] > target`, and we can
decrement `r`.

This monotonicity is the entire bottleneck fix. Without sorted order the two
inequalities fail and no pointer can be safely discarded. With it, each step
deletes one index permanently, and both pointers together move at most `n`
times.

## Optimal: Two Crossing Pointers, Linear Time

Place `l = 0` and `r = n - 1`. While `l < r` — strict, because a pair needs
two distinct indices — compute `sum = a[l] + a[r]`:

- If `sum == target`, return `(l, r)`.
- If `sum < target`, increment `l`.
- If `sum > target`, decrement `r`.

Total time is `O(n)` because every iteration advances `l` or retreats `r`,
and they never cross. Space is `O(1)`. When the loop ends because `l >= r`,
all candidate pairs have been eliminated and no answer exists. Because each
index participates in at most one comparison pair and the procedure returns
the first pair it reaches, the result is deterministic.

The same choreography adapts to related tasks: checking whether a string is a
palindrome moves both pointers inward and compares characters; finding two
indices whose difference equals a target can move `l` and `r` together from
one side; computing the largest container between vertical lines moves the
shorter wall inward. The shared discipline is always to justify each pointer
move with an inequality or monotonic property.

## Code in Four Languages

The stdin protocol is: `n`, then `n` space-separated sorted integers (none
when `n = 0`), then the target integer. Output is either two 0-based indices
separated by a space, or `-1` when no pair of distinct indices matches. The
implementations store the right pointer as a half-open boundary `r` so unsigned
languages never step below zero; the active right index is `r - 1` and the loop
runs while `l + 1 < r`.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` and `std::size_t`
  boundaries, portable headers only.
- **C17** (`solution.c`): `malloc`-allocated `int64_t` array with cleanup on
  every exit path and `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): annotated list with plain integers.
- **Java** (`Solution.java`): single `public class Solution` with `long[]`
  and `int` pointers.

The pointer loop:

C++20:

```cpp
std::size_t l = 0;
std::size_t r = n;
while (l + 1 < r) {
    std::size_t right = r - 1;
    std::int64_t sum = a[l] + a[right];
    if (sum == target) {
        std::cout << l << ' ' << right << '\n';
        return 0;
    }
    if (sum < target) {
        ++l;
    } else {
        --r;
    }
}
std::cout << -1 << '\n';
```

C17:

```c
size_t l = 0;
size_t r = n;
while (l + 1 < r) {
    size_t right = r - 1;
    int64_t sum = a[l] + a[right];
    if (sum == target) {
        printf("%zu %zu\n", l, right);
        free(a);
        return 0;
    }
    if (sum < target) {
        ++l;
    } else {
        --r;
    }
}
```

Python 3.12+:

```python
l = 0
r = n
while l + 1 < r:
    right = r - 1
    total = values[l] + values[right]
    if total == target:
        sys.stdout.write(f"{l} {right}\n")
        return
    if total < target:
        l += 1
    else:
        r -= 1
sys.stdout.write("-1\n")
```

Java:

```java
int l = 0;
int r = n;
while (l + 1 < r) {
    int right = r - 1;
    long sum = a[l] + a[right];
    if (sum == target) {
        System.out.println(l + " " + right);
        return;
    }
    if (sum < target) {
        l++;
    } else {
        r--;
    }
}
System.out.println(-1);
```

## Dry Run: Target 9 on Seven Values

Array: `[-8, -3, 2, 4, 7, 11, 15]`, target `9`.

1. `l = 0`, `r = 6`: `-8 + 15 = 7 < 9` → `l = 1`.
2. `l = 1`, `r = 6`: `-3 + 15 = 12 > 9` → `r = 5`.
3. `l = 1`, `r = 5`: `-3 + 11 = 8 < 9` → `l = 2`.
4. `l = 2`, `r = 5`: `2 + 11 = 13 > 9` → `r = 4`.
5. `l = 2`, `r = 4`: `2 + 7 = 9` → return `(2, 4)`.

Notice that after step 2, `15` is discarded forever: even the smallest
remaining value `-3` was too big when paired with `15`, and everything else is
larger than `-3`. The same reasoning applies to each `l` advance. The trace
contains 11 steps: start, five comparisons, four moves, and the found step.

## Proof: Invariant and Completeness

:::proof title="Discarding candidates without losing answers"
Claim: at the start of every iteration with pointers `l` and `r`, every pair of
indices `(i, j)` with `i < l` or `j > r` (and `i < j`) has been proved not to
sum to `target`. Consequently, if a valid pair exists, some unseen pair with
`l <= i < j <= r` is valid.

Base case: `l = 0` and `r = n - 1`. No index satisfies `i < 0` or `j > n - 1`,
so the discarded set is empty and the claim holds trivially.

Inductive step: assume the claim for `(l, r)` and consider `sum = a[l] + a[r]`.

- If `sum == target`, the algorithm returns `(l, r)`, which is valid because
  `l < r` inside the loop.
- If `sum < target`, for any `j` with `l < j <= r`, sortedness gives
  `a[j] <= a[r]`, so `a[l] + a[j] <= sum < target`. Hence no valid pair uses
  index `l` together with any index in `[l + 1, r]`. Pairs with indices outside
  `[l, r]` were already excluded, so incrementing `l` preserves the claim.
- If `sum > target`, for any `i` with `l <= i < r`, sortedness gives
  `a[i] >= a[l]`, so `a[i] + a[r] >= sum > target`. No valid pair uses index
  `r` with any index in `[l, r - 1]`, so decrementing `r` preserves the claim.

Each iteration shortens the interval `[l, r]` by one, so the loop terminates
after at most `n - 1` iterations. If it exits with `l + 1 >= r`, at most one
index remains, no distinct pair is left, and the claim guarantees no pair was
missed, so printing `-1` is correct. Comparisons use indices that always
satisfy `0 <= l < r - 1 < n`, preventing out-of-bounds access for `n >= 2`;
for `n <= 1` the loop body never runs.
:::

## Edge Cases and Common Mistakes

:::callout title="Opposite-ends pitfalls"
- **Using `l <= r` instead of `l < r`.** Allowing the pointers to meet lets
  the same index pair with itself, violating the distinct-index rule. For
  `[5]` with target `10`, `l <= r` would falsely report `(0, 0)`.
- **Skipping the sorted requirement.** The pruning proof depends on sorted
  order. Either sort first in `O(n log n)` or use a different structure such
  as a hash map.
- **Unsigned underflow.** In C and C++ with `std::size_t`, decrementing `r`
  below zero wraps to a huge value. Either keep `r` as an exclusive boundary
  and read `r - 1`, as the snippets do, or use a signed index type.
- **Returning indices after sorting.** If you sort a copy of an unsorted array
  and need original positions, carry `(value, original_index)` pairs; otherwise
  the returned indices refer to the sorted copy.
- **Multiple valid pairs.** The prompt must specify which pair to return. This
  contract returns the first pair reached by the convergent scan, which is
  deterministic and usually has the widest span.
- **Overflow when adding.** Two values near the top of a 32-bit range overflow
  when summed as `int`. Store values in 64-bit integers before adding.
- **Empty and single-element input.** With `n = 0`, the target is still the
  next token; with `n = 1`, no pair of distinct indices exists, so both cases
  print `-1`.
:::

## Practice

Open the **Sheet** tab and filter by chapter `two-pointers/opposite-ends` or
tags such as `two-pointers` and `sorted-array`.

- Implement pair-sum on a sorted array in all four languages and confirm the
  seven cases in `tests.json`, including duplicates and negative targets.
- Extend the routine to count *all* pairs summing to the target. When a match
  is found, count duplicate runs at both ends before moving both pointers.
- Solve the three-sum problem by fixing one index and running this convergent
  scan on the suffix, taking care with duplicate triples.
- Check whether a string is a palindrome using the same two pointers moving in
  lockstep, skipping non-alphanumeric characters.
- Compute the maximum area between two vertical bars with the convergent scan:
  always move the pointer at the shorter bar, and prove why that move is safe.
