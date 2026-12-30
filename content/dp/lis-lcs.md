---
title: LIS & LCS
volume: dp
slug: dp/lis-lcs
summary: Find longest increasing subsequences and common subsequences with state tables.
est_minutes: 18
advanced: false
---

## Why LIS and LCS Matter

Two classic questions about sequences look different on the surface but share
one idea: a subsequence keeps the original order while dropping some elements,
and we want the longest one satisfying a rule. The **longest increasing
subsequence** (LIS) keeps elements strictly rising in value. The **longest
common subsequence** (LCS) keeps elements that appear in the same order in two
separate sequences. Both arise constantly in interviews and in real code:
version diffing, DNA comparison, dependency ordering, and patience-style
scheduling all reduce to one of them.

The shared lesson is how to define a state that captures "length so far" and
"where we are". For LCS the state is a pair of prefixes, giving a grid of
values. For LIS the state is a single ending index, giving a one-dimensional
row, and there is also a faster patience-sorting variant that replaces the DP
table with binary search. This chapter uses LCS over integer sequences as the
running code example so the visualizer can show the full two-dimensional table;
the LIS recurrence is developed alongside it and revisited in the advanced
section.

## Visual: Filling the LCS Table

:::visualizer kind=grid_2d title="LCS table for two integer sequences"
:::

The visualizer plays the trace for `A = [3, 1, 4, 1, 5]` and
`B = [1, 4, 1, 5, 9]`. The grid is the `6 x 6` table `dp[0..5][0..5]`, with
row and column `0` reserved as zero-length prefix bases. Cell `(i, j)` holds
the LCS length of the first `i` elements of `A` and the first `j` elements of
`B`. The active cell is solid, previously computed cells carry the `vis` tag,
and the narration reports whether the current pair matched or not.

A match follows the diagonal neighbor and adds one; a mismatch takes the larger
of the upper and left neighbors. Watch the matching cells where the diagonal
step creates a new length: they are the cells the final `ok` path passes
through. The bottom-right corner holds `4`, and walking backward through
matches highlights the cells `(2,1)`, `(3,2)`, `(4,3)`, and `(5,4)`, which
correspond to the shared subsequence `[1, 4, 1, 5]`.

## Brute Force: Enumerate Subsequences

For LCS, one direct brute force generates every subsequence of the shorter
sequence, tests whether it is also a subsequence of the longer one, and keeps
the longest match. Another recursive formulation compares the current fronts:
if the two current elements equal, match them; otherwise branch on skipping the
next element from the first sequence or from the second.

```text
lcs(i, j):
    if i == len(A) or j == len(B): return 0
    if A[i] == B[j]: return 1 + lcs(i + 1, j + 1)
    return max(lcs(i + 1, j), lcs(i, j + 1))
```

The recursion is clean, but each mismatch branches twice. For two sequences of
length `n`, the number of calls grows exponentially and can revisit the same
`(i, j)` cell through many different skip orders. A subset enumeration has the
same exponential barrier: there are `2^n` subsequences to examine.

For LIS, the brute force is to pick every subsequence and check whether its
values are strictly increasing. That is also exponential, and checking each
subset adds another linear or `n log n` pass. A slightly better direct method
fixes each position as the start and searches all increasing continuations
recursively, still with exponential overlap.

## Bottleneck: Overlapping Prefix Pairs and Suffixes

For LCS, the number of distinct states is only `(n + 1) * (m + 1)`. Every
recursive call is identified by two prefix lengths `(i, j)`, and all branches
converge on the same future answer from `(i, j)`. Once we know the answer for
the suffix starting at `(i, j)`, no other call path needs to recompute it.
Caching one integer per cell removes the exponential duplication and gives a
table with a simple right/down dependency structure.

For LIS, the recursive brute force has the same problem at a smaller scale.
The best increasing subsequence starting at index `i` depends only on `i` and
the values after it, not on the specific prefix that led to `i`. Thus `n`
states suffice for the `O(n^2)` DP, and an even stronger observation lets us
drop the quadratic scan: the tails of increasing subsequences of each length
form a monotone array that binary search can update. That is the patience
sorting optimization covered later.

## Optimal: Two Clean Recurrences

Start with LCS over integer sequences `A[1..n]` and `B[1..m]`. Let `V[i][j]`
be the length of the longest common subsequence of the first `i` values of `A`
and the first `j` values of `B`. The transition table is:

| Case | Condition | `V[i][j]` |
| --- | --- | --- |
| Empty prefix | `i = 0` or `j = 0` | `0` |
| Match | `A[i] == B[j]` | `V[i - 1][j - 1] + 1` |
| Mismatch | `A[i] != B[j]` | `max(V[i - 1][j], V[i][j - 1])` |

Fill the table row by row with `i` from `1` to `n` and `j` from `1` to `m`.
Each entry depends only on its upper, left, and upper-left neighbors, which are
already known in row-major order. Time and memory are both `O(n * m)` in the
straightforward version. Because row `i` only reads row `i - 1` plus the
current row's left neighbor, two rows suffice: `prev[j]` is the upper value,
`cur[j - 1]` is the left value, and `prev[j - 1]` is the diagonal. The snippets
below use this two-row rolling buffer, so their memory is `O(m)`. The trace
still displays the full table because the grid visualizer makes the recurrence
easier to read.

For LIS on an array `nums[1..n]`, define `L[i]` as the length of the longest
strictly increasing subsequence that ends at index `i`. The recurrence is
`L[i] = 1 + max(L[j] for j < i and nums[j] < nums[i])`, or `1` when no earlier
smaller value exists, and the answer is the maximum `L[i]`. The `O(n^2)` table
is a useful stepping stone; with a tails array and binary search, the same
answer arrives in `O(n log n)` time and `O(n)` memory, as shown in the advanced
section.

Values in both sequences may be large 64-bit integers. Comparisons use exact
64-bit equality for LCS and strict `<` for LIS; only the lengths are small
integers. For LCS over integers, input tokenization treats each value as a
whole token, so negative values and values above 32-bit range work naturally.

## Code in Four Languages

The snippets solve LCS over two integer sequences. Input is `n m`, then `n`
integers of `A`, then `m` integers of `B`, all whitespace-separated. Output is
the LCS length followed by a newline. Empty sequences produce `0`.

- **C++20**: `std::vector<std::int64_t>` for the sequences and two
  `std::vector<std::int32_t>` rows, swapped each outer iteration.
- **C17**: `malloc` buffers with explicit cleanup on every error path, and
  `int32_t` rolling rows swapped through a temporary pointer.
- **Python 3.12+**: two integer lists, slicing the token stream for `A` and `B`.
- **Java**: `long[]` sequences and `int[]` rolling rows in a single
  `public class Solution`.

The table update is identical in each language. C++20:

```cpp
for (std::size_t i = 1; i <= n; ++i) {
    cur[0] = 0;
    for (std::size_t j = 1; j <= m; ++j) {
        if (a[i - 1] == b[j - 1]) {
            cur[j] = prev[j - 1] + 1;
        } else {
            cur[j] = prev[j] > cur[j - 1] ? prev[j] : cur[j - 1];
        }
    }
    prev.swap(cur);
}
```

C17:

```c
for (size_t i = 1; i <= n; ++i) {
    cur[0] = 0;
    for (size_t j = 1; j <= m; ++j) {
        if (a[i - 1] == b[j - 1]) {
            cur[j] = prev[j - 1] + 1;
        } else {
            cur[j] = prev[j] > cur[j - 1] ? prev[j] : cur[j - 1];
        }
    }
    int32_t *tmp = prev;
    prev = cur;
    cur = tmp;
}
```

Python 3.12+:

```python
for i in range(1, n + 1):
    cur[0] = 0
    ai = a[i - 1]
    for j in range(1, m + 1):
        if ai == b[j - 1]:
            cur[j] = prev[j - 1] + 1
        else:
            cur[j] = prev[j] if prev[j] >= cur[j - 1] else cur[j - 1]
    prev, cur = cur, prev
```

Java:

```java
for (int i = 1; i <= n; i++) {
    cur[0] = 0;
    for (int j = 1; j <= m; j++) {
        if (a[i - 1] == b[j - 1]) {
            cur[j] = prev[j - 1] + 1;
        } else {
            cur[j] = prev[j] > cur[j - 1] ? prev[j] : cur[j - 1];
        }
    }
    int[] tmp = prev;
    prev = cur;
    cur = tmp;
}
```

## Dry Run: LCS of `[3, 1, 4, 1, 5]` and `[1, 4, 1, 5, 9]`

Label rows by `A` prefixes and columns by `B` prefixes. The zero row and zero
column are all `0`.

1. **Prefix `A = [3]`.** Value `3` matches nothing in `B`, so the entire row
   stays `0`.
2. **Prefix `A = [3, 1]`.** At `B = [1]` a match yields `1`. The rest of the
   row copies `1` to the right. Row: `0, 1, 1, 1, 1, 1`.
3. **Prefix `A = [3, 1, 4]`.** At `B = [1]`, value `4` does not match `1`, so
   the cell copies the upper value `1`. At `B = [1, 4]`, value `4` matches
   the diagonal `dp[2][1] = 1`, giving `2`, and the rest of the row copies
   `2`. Row: `0, 1, 2, 2, 2, 2`.
4. **Prefix `A = [3, 1, 4, 1]`.** At `B = [1, 4]`, the value `1` does not
   match `4`, so the cell keeps the larger upper value `2`. At the third
   position of `B` (`1`), value `1` matches diagonal `dp[3][2] = 2`, giving
   `3`. Row: `0, 1, 2, 3, 3, 3`.
5. **Prefix `A = [3, 1, 4, 1, 5]`.** Value `5` matches at the fourth position
   of `B`, giving `dp[4][3] + 1 = 3 + 1 = 4`, and the last column copies it
   because `9` does not match `5`. Final row: `0, 1, 2, 3, 4, 4`.

The bottom-right value is `4`. Walking backward from `(5, 5)`: `A[5] = 5`
differs from `B[5] = 9`, the left neighbor `4` beats the upper neighbor `3`,
so move left to `(5,4)`; here `5 = 5`, record a match and move diagonally to
`(4,3)`. Repeating this logic yields matches at `(5,4)`, `(4,3)`, `(3,2)`, and
`(2,1)`, spelling `[1, 4, 1, 5]`. No longer common subsequence exists because
the table value proves the maximum length is `4`.

## Proof: LCS Recurrence by Induction on Prefixes

:::proof title="Induction on the sum of prefix lengths"
Claim: for every `i` in `0..n` and `j` in `0..m`, the table entry `V[i][j]`
equals the length of a longest common subsequence of the first `i` elements of
`A` and the first `j` elements of `B`.

Base case: if `i = 0` or `j = 0`, one of the sequences has no elements, so the
only common subsequence is empty and its length is `0`, matching the
initialized border.

Inductive step: assume the claim for all pairs with smaller `i + j`. Consider
the last elements `A[i]` and `B[j]`.

- If they are equal, take `V[i - 1][j - 1] + 1`. Any common subsequence of the
  two longer prefixes can be adjusted to end with the matched pair `(A[i],
  B[j])`: appending this equal value to a longest common subsequence of the
  two shorter prefixes gives a valid common subsequence of length
  `V[i - 1][j - 1] + 1`, and no common subsequence can exceed that bound
  because removing a final matched pair leaves one of the shorter prefixes.
- If they differ, no common subsequence can use both last elements as a
  matched pair. Any common subsequence therefore omits either `A[i]` or
  `B[j]`; in the first case it is a common subsequence of the first `i - 1`
  elements of `A` and all `j` elements of `B`, bounded by `V[i - 1][j]`, and
  in the second case bounded by `V[i][j - 1]`. Both bounds are achievable
  because a common subsequence of a shorter prefix is also a common
  subsequence of the longer prefix. Thus the maximum equals
  `max(V[i - 1][j], V[i][j - 1])`.

The rolling two-row implementation computes exactly these values in row-major
order: before row `i` begins, `prev[j]` holds `V[i - 1][j]`; within the row,
`cur[j - 1]` holds `V[i][j - 1]` and `prev[j - 1]` holds `V[i - 1][j - 1]`.
So the same induction establishes the code, and `V[n][m]` is the answer.
:::

## Edge Cases and Common Mistakes

:::callout title="LIS and LCS pitfalls"
- **Empty sequences.** If either length is zero, the LCS is `0`. Both the grid
  and the rolling row have at least one column for the empty prefix, so
  `prev` and `cur` must be sized `m + 1`, not `m`.
- **Strict versus non-decreasing for LIS.** "Increasing" here means strictly
  increasing, so equal neighbors are not allowed; use `nums[j] < nums[i]`.
  "Non-decreasing" is a different problem that allows `<=`.
- **LCS matches diagonal, not left or up.** On a match, taking `max(up, left)`
  can miss a longer chain; the recurrence is diagonal plus one whenever the
  two current values are equal.
- **Rolling row swap.** Make sure `cur[0] = 0` is reset each row and that the
  row is fully overwritten for `j = 1..m`. Swapping rather than copying keeps
  the `O(m)` memory bound.
- **Large values.** When matching i64 integers, compare them as 64-bit values
  or exact Python integers. Do not hash or truncate them to 32-bit.
- **Negative values in token input.** Reading whitespace-separated integers
  handles negatives; do not parse tokens as unsigned.
- **Tie in mismatch.** Either upper or left is valid when equal; choose one
  deterministic rule for reconstruction so a highlighted subsequence is
  reproducible.
- **Confusing LCS with longest common substring.** A substring must be
  contiguous. LCS allows gaps, so `[1, 4, 1, 5]` counts even though other
  values sit between its elements in the original sequences.
:::

:::advanced
## Patience Sorting for LIS and Rolling Memory for LCS

For LIS, the `O(n^2)` DP can be replaced with a monotone tails array. Maintain
`tails[k]`, the smallest possible final value of a strictly increasing
subsequence of length `k + 1` seen so far. `tails` is sorted non-decreasing.
For each value `x` in the input, binary-search the first position where
`tails[pos] >= x` and replace that entry with `x`; if no such position exists,
append `x`. The final length of `tails` is the LIS length. The replacement
keeps the smallest ending value for every attainable length, which leaves the
most room for future extensions. Time drops to `O(n log n)` with `O(n)` memory.

Two details make the binary search safe. Use lower-bound semantics (`>= x`)
for a strictly increasing subsequence; for a non-decreasing subsequence you
would search for `> x` instead. Duplicates then naturally do not lengthen the
strict version: the first equal tail is replaced by itself, so the length
stays unchanged. This method computes only the length of LIS, not the sequence
itself; if you need the actual indices, store parent pointers alongside the
tails array or fall back to the `O(n^2)` DP.

For LCS, the snippets already avoid the full `n * m` table with two rows.
You can also choose which sequence is the column dimension: swap `A` and `B`
so the shorter sequence sits on the columns, reducing memory from
`O(longer)` to `O(shorter)` with no change to the answer. If you need the
actual longest common subsequence rather than its length, keep the full table
or a per-cell direction byte (diagonal on match, up or left otherwise) and
walk backward from `(n, m)` to reconstruct one answer. Horizon-style
Hirschberg reconstruction achieves the same result in `O(min(n, m))` memory
and `O(n * m)` time by dividing and conquering on the rows.
:::

## Practice

Browse the **Sheet** tab under `dp/lis-lcs` for subsequence problems, then work
through these exercises.

- Implement LCS in all four languages from memory and run the local tests,
  including both-empty, one-empty, duplicate values, no common values, large
  64-bit values, and the trace sequences.
- Write the full `O(n * m)` table version of LCS, then add reconstruction that
  prints one longest common subsequence. Compare its length against the
  rolling-row output on every test case.
- Implement LIS with the `O(n^2)` recurrence and again with the `O(n log n)`
  tails-plus-binary-search method. Test them on arrays with duplicates,
  decreasing order, and strictly increasing order.
- Find the length of the longest common *substring* using a different DP state
  that resets to zero on mismatch, and explain to a friend why that table does
  not reconstruct a subsequence.
- Add a test with values near `10^12` and negative values to both LCS and LIS,
  verifying that comparisons stay exact in all four languages.
- Modify the LCS code to put the shorter sequence on the column axis and
  confirm that the result is unchanged while memory usage drops.
