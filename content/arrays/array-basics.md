---
title: Array Basics
volume: arrays
slug: arrays/array-basics
summary: Index, traverse, and mutate contiguous storage while keeping bounds and invariants clear.
est_minutes: 10
advanced: false
---

## Why Arrays Matter

An array is the simplest promise a computer makes: a fixed number of same-sized
slots placed next to each other, reachable by `base + index * item_size`. That
promise buys two things nothing else matches as cleanly: constant-time random
access and cache-friendly sequential scans. Every later structure in this
course — prefix sums, sliding windows, hash tables, even heaps — is built on
the same flat row of cells.

Because the cells are contiguous and numbered from zero, the real skill is not
memorizing syntax. It is keeping three mental checks sharp at every moment:

1. **Bounds.** The valid indices of an array of length `n` are `0` through
   `n - 1`. An index equal to `n` is already outside, and an empty array has no
   valid index at all.
2. **Invariants.** When a loop moves a cursor, state exactly which prefix is
   finished, which suffix is untouched, and what the boundary values mean.
3. **Aliasing.** Writing to `a[write]` can overwrite a value the scan has not
   read yet if `write` races ahead of `read`. Keeping `write <= read` is the
   safety argument.

This lesson uses a concrete mutation task: remove every occurrence of a target
value from an array while preserving the order of the remaining values, and do
it in place without allocating a second full array. It is a small problem that
forces you to separate reading from writing and to leave unused tail slots
looking harmless.

## Visual: Compaction in Motion

:::visualizer kind=array_1d title="In-place compaction"
:::

The trace compacts `[4, 1, 4, 2, 4, 3]` with target `4` in 11 steps. The upper
row is the live array and the pointer badges `i` (read cursor) and `w` (write
cursor) show where each index sits. An inspect step highlights the cell under
`i`; when that value survives, the next step highlights the destination slot
`w` and copies the value there. The final step marks the first `w` cells as the
finished compacted prefix.

Watch how `w` trails behind `i` after the first match. At `i = 0` the value 4
is skipped, so `w` stays at 0. At `i = 1` the value 1 is written into slot 0,
which shifts the kept values left. Because `w` never overtakes `i`, every write
lands either on the current cell or on a cell already inspected, so no future
input is destroyed.

## Brute Force: Copy Into a Fresh Array

The direct approach allocates a second array `out` and pushes every value that
is not the target:

```text
out = empty list
for i from 0 to n - 1:
    if a[i] != target:
        out.append(a[i])
copy out back into a
return length(out)
```

This is easy to trust and runs in `O(n)` time, but it asks for `O(n)` extra
space and a second pass to copy back. On a huge array or inside a tight memory
budget, that allocation is the whole cost. A second naive version deletes one
match at a time by shifting the suffix left; it uses no extra memory but takes
`O(n^2)` time when many elements match, because each deletion re-moves the same
tail.

## Bottleneck: Moving Data More Than Once

Both brute-force shapes pay for the same avoidable work. The fresh-array method
writes every kept value twice — once into `out`, once back into `a`. The
shift-per-deletion method moves kept values once per deleted match. The
underlying observation is simpler: a single left-to-right pass already sees
every value in order. If we know where the next kept value should land, we can
write it there once and never move it again.

The only subtlety is proving that writing early is safe. Since we only keep a
value when we have already read it, and the write position is always at or
before the read position, the write either replaces a skipped element or
rewrites the current element with itself.

## Optimal: Two Cursors, One Pass

Maintain two indices into the same array:

- `i` walks from `0` to `n - 1` and reads each original value exactly once.
- `w` starts at `0` and counts how many values have been kept. It is always
  `0 <= w <= i`.

For each `i`, if `a[i] != target`, store `a[i]` at `a[w]` and increment `w`.
When the loop ends, `a[0..w)` holds every kept value in original relative
order, and `w` is the new logical length. Cells `a[w..n)` still contain stale
data, which is why the contract returns `w` and callers treat only the prefix
as meaningful.

Time is `O(n)` because each element is inspected once and copied at most once.
Extra space is `O(1)` beyond the input array. Stability is free: kept values
are written in the exact order they were read, so equal values and relative
order are preserved automatically.

## Code in Four Languages

All four snippets share one stdin/stdout contract. The first token is `n`.
Next come `n` integers (none when `n = 0`), followed by the target integer.
Output is two lines: the count `w` of kept values, then the kept values
separated by single spaces (an empty second line when `w = 0`). Every language
reads tokens rather than lines, so blank formatting in the input never changes
the result.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` indexed with
  `std::size_t`, portable headers only.
- **C17** (`solution.c`): a `malloc`-allocated `int64_t` array with explicit
  `free` on every exit path and the `SCNd64`/`PRId64` format macros.
- **Python 3.12+** (`solution.py`): annotated list and integer cursors reading
  raw bytes for predictable whitespace tokenization.
- **Java** (`Solution.java` in OpenJDK 17–25+): a single `public class
  Solution` that tokenizes buffered input and keeps a `long[]`.

The compaction core is the same in each language:

C++20:

```cpp
std::size_t write = 0;
for (std::size_t i = 0; i < n; ++i) {
    if (a[i] != target) {
        a[write] = a[i];
        ++write;
    }
}
```

C17:

```c
size_t write = 0;
for (size_t i = 0; i < n; ++i) {
    if (a[i] != target) {
        a[write] = a[i];
        ++write;
    }
}
```

Python 3.12+:

```python
write = 0
for i in range(n):
    if values[i] != target:
        values[write] = values[i]
        write += 1
```

Java:

```java
int write = 0;
for (int i = 0; i < n; i++) {
    if (a[i] != target) {
        a[write] = a[i];
        write++;
    }
}
```

## Dry Run: Compact `[4, 1, 4, 2, 4, 3]` With Target `4`

Start with `i = 0`, `w = 0`.

1. `i = 0`: `a[0] = 4` matches the target. Skip it; `w` stays `0`.
2. `i = 1`: `a[1] = 1` differs. Write `a[0] = 1`; `w` becomes `1`. Array is
   `[1, 1, 4, 2, 4, 3]`; only the first slot is logical.
3. `i = 2`: `a[2] = 4` matches. Skip; `w` stays `1`.
4. `i = 3`: `a[3] = 2` differs. Write `a[1] = 2`; `w` becomes `2`.
5. `i = 4`: `a[4] = 4` matches. Skip; `w` stays `2`.
6. `i = 5`: `a[5] = 3` differs. Write `a[2] = 3`; `w` becomes `3`.

The loop ends with `w = 3` and the prefix `[1, 2, 3]`. Three values were
skipped, so the trace records six inspect steps, three copy steps, a start
step, and a final done step. Notice that the last three physical cells still
hold stale values; the contract relies on `w` to separate live data from
leftovers.

## Proof: Correctness of In-Place Compaction

:::proof title="Loop invariant over the read prefix"
Claim: before iteration `i` begins, `0 <= w <= i`, the prefix `a[0..w)`
contains exactly the values from the original `a[0..i)` that are not equal to
`target`, in their original relative order, and every value from the original
`a[0..i)` not in that prefix was equal to `target`.

Base case: `i = 0` and `w = 0`. The prefix is empty, and the set of values
already read is empty, so both claims hold vacuously. We also have `0 <= w <= i`.

Inductive step: assume the invariant before iteration `i`. The remaining read
cursor looks at the original value `a[i]` because all earlier writes landed at
indices strictly less than `w <= i`, so they never touched position `i` or
beyond.

- If `a[i] == target`, `w` does not change and the written prefix is untouched.
  The new read prefix includes this skipped target, and `w <= i < i + 1`.
- If `a[i] != target`, position `w` receives `a[i]` and `w` becomes `w + 1`.
  Because `w <= i`, this write does not disturb any unread cell. The new last
  element of the prefix is exactly the newest kept value, so relative order is
  preserved, and `w + 1 <= i + 1`.

After the final iteration `i = n`, the invariant says `a[0..w)` is precisely the
non-target subsequence of the original array in original order. Termination is
immediate because `i` increases by one per iteration and the loop runs exactly
`n` times. Every write uses an index `w <= i < n`, so it stays in bounds even
when `n = 0` executes no iterations at all.
:::

## Edge Cases and Common Mistakes

:::callout title="Array basics pitfalls"
- **Off-by-one bounds.** Valid indices are `0..n-1`. An empty array must skip
  the loop entirely instead of reading `a[0]`.
- **Wrong output length.** After compaction, the array's physical length is
  still `n`, but only the first `w` entries are valid. Printing all `n` leaks
  stale values, and updating `n = 0` for every match contradicts the in-place
  contract.
- **Letting write pass read.** If you increment `w` before assigning or write
  to `w + 1`, you can overwrite an unread element and corrupt the result.
- **Target parsing when `n = 0`.** In the token protocol the target is still
  present even when there are no array values. Read it after the zero-length
  loop instead of assuming a second input line exists.
- **Memory cleanup in C.** On every error return after `malloc`, free the
  buffer. Leaking on malformed input fails sanitizer runs and long-lived
  runners.
- **Signed versus unsigned arithmetic.** In C and C++ use `std::size_t` for
  indices and avoid subtracting from zero; in Java and Python plain `int` works
  because both are fixed-width or arbitrary-precision integers appropriate to
  the language.
- **Assuming sorted input.** The compaction preserves order but never compares
  two elements to each other, so sorted and unsorted inputs are handled by the
  same code.
:::

## Practice

Use the **Sheet** tab and filter by chapter `arrays/array-basics` or tags such
as `array`, `in-place`, and `two-pointer` for extra drills.

- Implement the compaction from memory in all four languages, then run the
  local runner on the seven cases in `tests.json`, including empty input and
  the all-matches boundary.
- Write a second in-place routine that moves all zeros to the end while
  preserving the order of nonzero values. Compare its invariant with the one
  proved above.
- Implement stable removal of duplicates from a sorted array and explain why
  the same read/write cursor proof still applies with one extra comparison.
- Practice indexing math on paper: reverse an array in place using a single
  loop over half the indices, then verify your bounds for both even and odd
  lengths.
- Trace the visualizer step by step on `[4, 1, 4, 2, 4, 3]` and predict the
  array contents after every copy step before revealing the next frame.
