---
title: Mock Interview Drills
volume: revision
slug: revision/mock-interview-drills
summary: Practice timed problem solving with narration, edge checks, and verification.
est_minutes: 20
advanced: false
---

## Why Mock Interview Drills Matter

Knowing patterns is only half of interview performance. The other half is
executing a repeatable routine while someone watches: restate the problem,
clarify the input contract, walk a small example, name a brute force, improve
it with an explicit invariant, code carefully, and verify with edge cases.
Narration is not decoration; it lets the interviewer follow your reasoning and
gives you a chance to catch boundary mistakes before compiling.

This chapter drills that routine on a classic in-place array task. Input is
`n` followed by `n` integers in nondecreasing order (possibly empty). Remove
duplicates using the two-pointer slow/fast pattern and print the unique values
in order on one line, space separated, ending with a newline. For empty input,
print a single newline. In the usual interview variant the function returns the
new prefix length and the caller reads only that prefix; the snippet prints the
values directly so the stdin/stdout contract is observable.

## Visual: Slow Writes While Fast Scans

:::visualizer kind=array_1d title="Removing duplicates from [1, 1, 2, 2, 3, 4, 4]"
:::

The visualizer plays the trace for `[1, 1, 2, 2, 3, 4, 4]` in 14 steps. The
array row shows the working storage, `slow` marks the end of the unique prefix
and `fast` marks the scan position, `sorted` records the unique prefix length
`slow + 1`, the dashed compare pair links the two compared indices, and the
active highlight sits on the index being processed. The final step also shows
the clean unique prefix in the auxiliary row.

Start with `slow = 0` and `fast = 1`. At each step compare `a[fast]` with
`a[slow]`. If they are equal, `fast` moves on and `slow` stays. If they differ,
increment `slow` and copy `a[fast]` into `a[slow]`. On this input, the copy
steps write 2 at index 1, 3 at index 2, and 4 at index 3. After the last scan,
the logical prefix is `a[0..3] = [1, 2, 3, 4]`, while the tail still holds stale
values from earlier writes; only the prefix length tells the caller where valid
data ends.

## Brute Force: Build a Fresh Output Collection

The simplest reliable approach copies values into a new container while
skipping duplicates. In Python that is a set followed by sorting, or a loop
that appends when the value differs from the previous value; in a typed
language you allocate an output array or vector and track a write counter. It
is easy to defend and works even if you forget that the input is sorted.

The downsides are memory and extra passes. A hash set solution uses `O(n)`
extra memory and, if order matters, needs care because hash iteration order is
not sorted. Sorting the deduplicated set costs `O(n log n)`, throwing away the
sorted precondition. Even a linear copy into a new array uses `O(n)` extra
space and requires the caller to decide ownership. None of these is fatal in a
small interview, but stating why the input is sorted lets you propose a better
in-place option.

## Bottleneck: Extra Memory and Unnecessary Writes

With the input already sorted, equal values sit next to each other. A new
value never equals an older unique value without also equaling the last unique
value, so comparing against `a[slow]` is sufficient; no hash table is needed.
The bottleneck in naive in-place attempts is usually writing too much or losing
the boundary between processed and unprocessed regions. For example, writing
`a[fast] = a[slow]` instead of copying the new value to the prefix end, or
returning `n` instead of `slow + 1`, corrupts the output or prints stale tail
entries.

The two-pointer discipline fixes both issues: `slow` only increases when a new
distinct value is found, and the write goes to `slow + 1` after incrementing,
which never overtakes `fast` because `slow <= fast` initially and both advance
by at most one per new value. Every array element is read once by the scan, and
each unique value is written once. Time is `O(n)` and extra working space is
`O(1)` beyond the input.

## Optimal: Two Pointers in One Pass

Handle `n == 0` before touching the array and print an empty line. Otherwise
set `slow = 0`. Loop `fast` from `1` to `n - 1`. When
`values[fast] != values[slow]`, increment `slow` and assign
`values[slow] = values[fast]`. Ignore equal values. After the loop, the unique
values are `values[0..slow]` inclusive, giving `slow + 1` distinct elements in
their original sorted order.

In an interview function returning an integer length, return `slow + 1` and
leave the tail unspecified, exactly as the in-place contract allows. The
snippet's `main` prints `values[0]` through `values[slow]` with single spaces
and a final newline. The loop reads each element once and never writes past
`fast`, so in-place safety is maintained even with overlapping source and
destination positions.

## Code in Four Languages

All four implementations follow the same stdin/stdout contract: read `n` and
`n` sorted integers, remove duplicates in place, and print the unique values on
one line. Empty input prints one newline.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` with
  `std::size_t` indices and portable standard headers only.
- **C17** (`solution.c`): `malloc` only when `n > 0`, `size_t` pointers, and
  `PRId64`/`SCNd64` formatting with cleanup on all paths.
- **Python 3.12+** (`solution.py`): annotated list helper returning the sliced
  unique prefix; the slice models the logical length.
- **Java** (OpenJDK 17–25+): `long[]` input, in-place compaction in `main`, and
  a `StringBuilder` for output.

The two-pointer scan in each language:

C++20:

```cpp
std::size_t slow = 0;
for (std::size_t fast = 1; fast < n; ++fast) {
    if (values[fast] != values[slow]) {
        ++slow;
        values[slow] = values[fast];
    }
}
```

C17:

```c
size_t slow = 0;
for (size_t fast = 1; fast < n; ++fast) {
    if (values[fast] != values[slow]) {
        ++slow;
        values[slow] = values[fast];
    }
}
```

Python 3.12+:

```python
slow = 0
for fast in range(1, len(values)):
    if values[fast] != values[slow]:
        slow += 1
        values[slow] = values[fast]
return values[:slow + 1]
```

Java:

```java
int slow = 0;
for (int fast = 1; fast < n; fast++) {
    if (values[fast] != values[slow]) {
        slow++;
        values[slow] = values[fast];
    }
}
```

## Dry Run: [1, 1, 2, 2, 3, 4, 4]

Start: array `[1, 1, 2, 2, 3, 4, 4]`, `slow = 0`, `fast = 1`.

| `fast` | Compare | Action | `slow` after | Valid prefix |
| --- | --- | --- | --- | --- |
| 1 | `a[1]=1` vs `a[0]=1` | equal, skip | 0 | `[1]` |
| 2 | `a[2]=2` vs `a[0]=1` | differ, write index 1 | 1 | `[1, 2]` |
| 3 | `a[3]=2` vs `a[1]=2` | equal, skip | 1 | `[1, 2]` |
| 4 | `a[4]=3` vs `a[1]=2` | differ, write index 2 | 2 | `[1, 2, 3]` |
| 5 | `a[5]=4` vs `a[2]=3` | differ, write index 3 | 3 | `[1, 2, 3, 4]` |
| 6 | `a[6]=4` vs `a[3]=4` | equal, skip | 3 | `[1, 2, 3, 4]` |

After the loop, the physical array is `[1, 2, 3, 4, 3, 4, 4]`. The first four
positions are valid distinct values; positions 4 through 6 are stale remnants
of earlier writes and must not be printed. The trace records 14 steps: a start
step, two steps per `fast` position (compare plus skip or copy), and a done
step. The printed output is `1 2 3 4`.

## Proof: Loop Invariant and Correctness

:::proof title="Invariant on the unique prefix"
Claim: before each iteration with scan index `fast`, the entries
`a[0..slow]` are exactly the distinct values among `a[0..fast-1]` in sorted
order, `slow <= fast - 1`, and entries `a[fast..n-1]` are unchanged from the
original input.

Base case: `fast = 1` and `slow = 0`. The original array is sorted and `fast`
is at least one, so `a[0..0]` is vacuously the distinct values of the one
element `a[0]`, and the suffix from index 1 onward is untouched.

Inductive step: suppose the invariant holds before processing `fast`. By the
induction hypothesis, `a[slow]` is the largest value in the distinct prefix.
Since the original input is sorted and all writes copy values from later
positions into earlier ones, the current `a[fast]` is at least `a[slow]`.
- If `a[fast] == a[slow]`, then `a[fast]` already appears in the distinct
  prefix as its largest value; because the input is sorted, it equals no new
  value, so skipping it leaves `a[0..slow]` as the distinct values of
  `a[0..fast]`. The suffix `a[fast+1..n-1]` remains untouched.
- If `a[fast] != a[slow]`, sortedness gives `a[fast] > a[slow]`. No element of
  the current distinct prefix equals `a[fast]`, and incrementing `slow` then
  writing `a[slow] = a[fast]` appends it after all smaller distinct values.
  Since `slow + 1 <= fast`, the write stays inside the already-processed
  region and does not clobber the unread suffix starting at `fast + 1`.

In both cases the invariant holds for the next scan index. After the loop ends
with `fast = n`, `a[0..slow]` contains every distinct value of the original
array exactly once in sorted order, and `slow + 1` is the number of distinct
values. Printing indices `0..slow` therefore emits the correct sequence.
Termination is immediate because `fast` increases by one per iteration from 1
to `n - 1`; time is `O(n)` reads and at most `O(n)` writes, with `O(1)` extra
working space.
:::

## Edge Cases and Common Mistakes

:::callout title="What the interviewer expects you to check"
- **Empty array.** `n = 0` must not access `values[0]`; print a newline and
  return. In a length-returning function, return 0.
- **Single element.** The loop body does not run, `slow = 0`, and the sole
  value is printed once.
- **All equal.** Every comparison skips, `slow` stays 0, and the output has one
  value, not `n` copies.
- **All distinct.** Every comparison triggers a copy where `slow` catches up
  to `fast`; the array stays in place and all values print.
- **Negative values.** Comparisons are value-based and work for signed 64-bit
  input; do not use a value like `-1` as a sentinel inside this loop.
- **Assuming unsorted input works.** The comparison `a[fast] != a[slow]` relies
  on sortedness. On `[1, 2, 1]`, the final 1 differs from 2 and would be copied
  as a duplicate. Sort first or use a hash set if sortedness is not guaranteed.
- **Returning the wrong length.** The count is `slow + 1`, not `slow` and not
  `n`. Off-by-one here is the most common whiteboard mistake.
- **Printing the stale tail.** Only indices 0 through `slow` are valid after
  compaction; printing the whole array leaks duplicates or old values.
- **Mutating input when the follow-up forbids it.** Confirm whether in-place
  modification is allowed before coding.
:::

:::advanced
## Follow-Up Constraints

Interviewers rarely stop at the base problem. Practice narrating how the
solution changes when a constraint moves:

- **Keep at most `k` copies of each value in place.** Maintain a run counter
  alongside `slow`: when `a[fast]` equals the previous value, increment the run
  length; otherwise reset it to 1. Write `a[fast]` only while the run length is
  at most `k`, advancing `slow` each time. Time stays `O(n)` and extra space
  `O(1)`; the new length is `slow + 1`.
- **Input is not sorted.** The two-pointer comparison is no longer valid. Build
  an `O(n)` hash set (or ordered set if sorted output is required) and accept
  `O(n)` extra memory; if the stream is streaming and order must be preserved,
  a linked hash set or a hash set plus output buffer keeps first occurrence.
- **Input cannot be modified.** Return a new compacted array or write into a
  caller-supplied buffer. The write pointer still moves through the input in
  one pass, but extra space is now `O(u)` where `u` is the number of unique
  values (or `O(n)` in the worst case).
- **Want the count of distinct values with repeated queries after updates.**
  The in-place prefix is no longer enough; maintain an order-statistics
  structure or a Fenwick tree over compressed values so insertions and
  distinct-count queries stay sublinear.
- **Input does not fit in memory.** Sort externally and perform a streaming
  deduplication pass with `O(1)` state relative to the file size, comparing each
  record to the last emitted value.
- **Values are not comparable with `<`.** With custom objects or tuples, define
  equality and ordering explicitly; the proof's sorted argument still holds as
  long as the relation is a total preorder, and you should say so out loud.

A strong mock-interview answer states the original invariant, names the exact
assumption the follow-up invalidates, and gives the updated time and space
before writing code.
:::

## Practice

Run timed 25-minute drills using the **Sheet** tab and filter by `revision`
volume or `revision/mock-interview-drills`. Speak each step aloud even when
practicing alone.

- Solve this chapter's problem from scratch in 10 minutes, including edge cases
  and a hand trace on `[1, 1, 2, 2, 3, 4, 4]`.
- Implement the "at most `k` duplicates in place" follow-up for `k = 2` and
  test against a simple output-builder reference on random sorted arrays.
- Pair the sorted-array unique problem with "remove element" and "move zeroes":
  all three use a slow write pointer and a fast scan pointer but move different
  values. Compare their invariants.
- Practice explaining the same solution using the comparator model in the
  advanced section, then answer one random follow-up without editing code first.
- Simulate the full interview loop on two additional sheet problems: clarify
  input bounds, give brute force, optimize, code in one language, then test
  with empty, single, duplicate, and adversarial cases.
