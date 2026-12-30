---
title: Recurrences
volume: complexity
slug: complexity/recurrences
summary: Set up and solve divide-and-conquer recurrences with the master theorem and recursion trees.
est_minutes: 16
advanced: false
---

## Why Recurrences Describe Divide and Conquer

A loop that runs `n` times is easy to count, but a recursive algorithm that
calls itself on smaller inputs hides its cost inside the call structure. Merge
sort splits an array in half, sorts both halves, and merges them. Binary search
halves a range and does a constant comparison. Strassen's matrix method trades
one multiplication for seven smaller ones. To predict any of them, we write an
equation that expresses the cost on size `n` in terms of the cost on smaller
sizes.

That equation is a recurrence. For merge sort, the time is
`T(n) = 2 * T(n / 2) + n`: two calls of half the size plus a linear merge pass.
The base case `T(1) = 0` stops the expansion. Solving a recurrence means
finding a simple closed form, usually in Big-O or Theta notation, that matches
the equation on all valid inputs.

Recurrences are the bridge between a recursive program and its complexity. If
you can write the recurrence and read its growth, you can compare approaches
before implementing them and spot when a divide-and-conquer split is actually
wasting work.

## Visual: A Recursion Tree for n = 7

:::visualizer kind=recursion_tree title="Call tree for T(n) = T(floor n/2) + T(ceil n/2) + n"
:::

The visualizer traces the recurrence on `n = 7`. Each frame shows one call
`T(k)` with its arguments and eventual return value. Active calls are on the
call stack, and returned frames keep their answers so you can check the
combination arithmetic at every internal node.

The root `T(7)` splits into `T(3)` and `T(4)` and adds 7 units of work at its
own level. `T(3)` splits into `T(1)` and `T(2)`, while `T(4)` splits into two
copies of `T(2)`. Each `T(2)` splits into two base calls of size 1. The three
internal nodes `T(2)` each return `0 + 0 + 2 = 2`; then `T(3) = 0 + 2 + 3 =
5` and `T(4) = 2 + 2 + 4 = 8`; finally `T(7) = 5 + 8 + 7 = 20`. Notice how
the per-level total stays close to `n`: `7` at the root, `3 + 4 = 7` at the
next level, and `1 + 2 + 2 + 2 = 7` at the next. The tree has only about
`log2 n` levels, so the total sits near `n log2 n`.

## Brute Force: Unroll by Substitution

The most direct way to solve a recurrence is repeated substitution. Take
`T(n) = 2 * T(n / 2) + n` and assume `n` is a power of two. Replace the
recursive term with its own definition:

```text
T(n) = 2 * T(n/2) + n
     = 2 * (2 * T(n/4) + n/2) + n
     = 4 * T(n/4) + n + n
     = 4 * T(n/4) + 2n
```

After `k` substitutions the pattern is `2^k * T(n / 2^k) + k * n`. When
`2^k` reaches `n`, so `k = log2 n`, the recursive term becomes `n * T(1)` and
the accumulated non-recursive work is `n * log2 n`, giving `Theta(n log2 n)`.
This
works, but doing it for every recurrence is error-prone, especially when the
split is uneven or the combine step is superlinear. The recursion tree turns
the same algebra into a picture that is harder to get wrong.

## Bottleneck: Guessing the Wrong Dominant Level

Two mistakes are common when expanding recurrences. The first is looking at the
biggest single call instead of the sum across a level. A recurrence like
`T(n) = 2 * T(n / 2) + n^2` has a root that costs `n^2` and two children that
cost `n^2 / 2` together; the root already exceeds the entire remaining tree, so
the answer is `Theta(n^2)`, not `Theta(n^2 log n)`. The level totals form a
geometric series decreasing downward.

The second mistake is assuming a split must be balanced. Even when `n` is not a
power of two, our examples split `n` into `floor(n / 2)` and `ceil(n / 2)`.
The recursion tree depth is still `Theta(log n)` because every child is at most
`ceil(n / 2)`. Dropping a single element in a different way, such as splitting
into `n - 1` and `1`, changes the depth to `Theta(n)` and can turn a linearithmic
algorithm into a quadratic one. Always check how the sizes of the recursive
calls add up relative to `n`.

## Optimal: Recursion Trees and the Master Theorem

Draw the recursion tree: root has cost `f(n)`, and its children are the
recursive calls with their sizes. Sum the work level by level and then across
levels. For balanced splits `T(n) = a * T(n / b) + f(n)` with `a >= 1` and
`b > 1`, the tree has depth `log_b n`, and level `i` holds `a^i` nodes whose
sizes are `n / b^i`. Let `f` be one of the standard forms and compare `n^{log_b
a}` with `f(n)`. The master theorem packages this comparison into three cases:

- If `f(n) = O(n^{log_b a} / log^{1+eps} n)`, the leaves dominate and
  `T(n) = Theta(n^{log_b a})`.
- If `f(n) = Theta(n^{log_b a})`, every level has the same total and
  `T(n) = Theta(n^{log_b a} * log n)`.
- If `f(n) = Omega(n^{log_b a + eps})` and the regularity condition holds,
  the root dominates and `T(n) = Theta(f(n))`.

For merge sort `a = 2`, `b = 2`, `f(n) = n`, so `log_b a = 1` and `f(n)` is
`Theta(n^1)`, giving the middle case: `Theta(n log n)`.

The snippet for this lesson evaluates a concrete recurrence matching merge
sort for arbitrary nonnegative `n`:

```text
T(0) = 0,  T(1) = 0
T(n) = T(floor(n / 2)) + T(ceil(n / 2)) + n   for n > 1
```

Its stdin is one nonnegative integer `n` (negative input is clamped to 0). It
prints `T(n)` followed by a newline. Note that this is a genuine recursive
computation, so its own running time is proportional to `T(n)`, which is
`O(n log n)` and comfortably fast for the small and medium test values.

## Code in Four Languages

All four snippets read one integer `n`, clamp negative values to zero, compute
`T(n)` recursively, and print the result on one line. The split uses `left =
n / 2` and `right = n - left`, so odd inputs are split as evenly as possible
without overflow.

- **C++20** (`solution.cpp`): `static std::int64_t solve(std::int64_t n)`.
- **C17** (`solution.c`): `int64_t` with `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): type-annotated recursive `solve`.
- **Java** (`Solution.java`): a single `public class Solution` with `long`.

C++20:

```cpp
static std::int64_t solve(std::int64_t n) {
    if (n <= 1) {
        return 0;
    }
    std::int64_t left = n / 2;
    std::int64_t right = n - left;
    return solve(left) + solve(right) + n;
}
```

C17:

```c
static int64_t solve(int64_t n) {
    if (n <= 1) {
        return 0;
    }
    int64_t left = n / 2;
    int64_t right = n - left;
    return solve(left) + solve(right) + n;
}
```

Python 3.12+:

```python
def solve(n: int) -> int:
    if n <= 1:
        return 0
    left = n // 2
    right = n - left
    return solve(left) + solve(right) + n
```

Java:

```java
private static long solve(long n) {
    if (n <= 1) {
        return 0;
    }
    long left = n / 2;
    long right = n - left;
    return solve(left) + solve(right) + n;
}
```

## Dry Run: Evaluating T(7) by Hand

1. **Split the root.** `T(7)` calls `T(3)` and `T(4)` and owes 7 units of
   combine work.
2. **Left branch.** `T(3)` calls `T(1)` and `T(2)`. `T(1)` returns 0. `T(2)`
   calls `T(1)` and `T(1)`, both returning 0, so `T(2) = 0 + 0 + 2 = 2`.
   Therefore `T(3) = 0 + 2 + 3 = 5`.
3. **Right branch.** `T(4)` calls `T(2)` and `T(2)`. Each returns 2, so
   `T(4) = 2 + 2 + 4 = 8`.
4. **Root result.** `T(7) = 5 + 8 + 7 = 20`.

Check the same recurrence on `n = 8`: both children are `T(4)`, so `T(8) = 8
+ 8 + 8 = 24`. For `n = 16`, `T(16) = 24 + 24 + 16 = 64`, exactly `16 * log2
16`. The uneven case `n = 100` gives `672`, which is slightly below `100 * 7
= 700`, matching the upper bound proved next.

## Proof: Upper Bound of T(n) by Induction

:::proof title="T(n) <= n * ceil(log2 n)"
Claim: For every integer `n >= 1`, the recurrence `T(n) = T(floor(n/2)) +
T(ceil(n/2)) + n` with `T(1) = 0` satisfies `T(n) <= n * ceil(log2 n)`.

Base case: `n = 1` gives `T(1) = 0 <= 1 * 0 = 0`. For `n = 2`, `T(2) = 0 + 0
+ 2 = 2 <= 2 * 1 = 2`.

Inductive step: assume the claim for all sizes smaller than `n > 2`, and let
`k = ceil(log2 n)`. Then `2^{k-1} < n <= 2^k`. Let `left = floor(n / 2)` and
`right = ceil(n / 2)`. Both are strictly smaller than `n` and at least 1. For
`left`, we have `left <= n / 2 <= 2^{k-1}`, so `ceil(log2 left) <= k - 1`.
For `right`, if `n` is even then `right = n / 2 <= 2^{k-1}`; if `n` is odd
then `right = (n + 1) / 2 <= (2^k + 1) / 2 = 2^{k-1} + 0.5`, and since `right`
is an integer and `2^{k-1}` is an integer, `right <= 2^{k-1}`. Thus
`ceil(log2 right) <= k - 1` in both cases.

Applying the induction hypothesis to both children:

```text
T(n) <= left * (k - 1) + right * (k - 1) + n
     = (left + right) * (k - 1) + n
     = n * (k - 1) + n
     = n * k
```

Since `left + right = n` and `k = ceil(log2 n)`, the induction closes and `T(n)
= O(n log n)`. The base case check for `n = 0` also holds because `T(0) = 0`.
A matching lower bound for balanced splits gives `T(n) = Theta(n log n)` on
sizes that are powers of two.
:::

## Edge Cases and Common Mistakes

:::callout title="Recurrence mistakes to avoid"
- **Ignoring the base case.** The recurrence `T(n) = 2T(n/2) + n` only makes
  sense together with a base such as `T(1) = 0`. Without it, expansion never
  stops.
- **Assuming `n` is always a power of two.** Production inputs are arbitrary.
  Splitting into `n / 2` and `n - n / 2` keeps the depth logarithmic for every
  `n`; verify that both child sizes stay bounded by `ceil(n / 2)`.
- **Forgetting the combine term.** The `+ n` at each level is what turns a
  tree of `n` leaves into `n log n`. Setting `f(n) = 0` would give `Theta(n)`.
- **Applying the master theorem outside its conditions.** It covers `T(n) =
  a T(n/b) + f(n)` with constant `a >= 1`, `b > 1`, and a polynomial-style
  combine function. Recurrences like `T(n) = T(n - 1) + n` need expansion or a
  different method.
- **Comparing bases carelessly.** A recurrence on halves gives `log2 n`
  levels; Big-O absorbs the base change, but concrete dry-run counts depend on
  the actual split.
- **Clamping negative inputs inconsistently.** Decide once that negatives map
  to 0 and do it before entering the recursion so all four languages agree.
:::

## Practice

Open the **Sheet** tab and filter by the chapter `complexity/recurrences` or
by tags related to divide and conquer and recursion to find problems where you
must derive a recurrence before coding. Write the recursive equation and a
one-line level sum before you implement.

- Run the chapter's `tests.json` cases through the local runner and verify
  `n = 100` returns `672`.
- Derive the closed form for `T(n) = 2T(n/2) + n^2` using a recursion tree and
  confirm it is `Theta(n^2)`.
- Draw the recursion tree for `n = 8` and label every node's return value.
- Prove by induction that a recurrence splitting `n` into `n - 1` and `1` with
  a constant combine cost is `Theta(n)` but with a linear combine cost is
  `Theta(n^2)`.
- Check the three master theorem cases against `T(n) = 4T(n/2) + n`, `4T(n/2)
  + n^2`, and `4T(n/2) + n^3`.
