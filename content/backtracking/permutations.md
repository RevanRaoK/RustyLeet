---
title: Permutations
volume: backtracking
slug: backtracking/permutations
summary: Build all orderings by swapping or marking used elements.
est_minutes: 16
advanced: false
---

## Why Permutations Matter

A subset cares about membership; a permutation cares about order. Given `n`
distinct values, there are `n!` ways to arrange them, and many scheduling,
routing, assignment, and string-rearrangement problems ask you to inspect every
ordering or count how many satisfy a constraint. Backtracking is the natural
engine: build the answer left to right, choose one unused value for the next
slot, recurse, then undo the choice.

The contract for this chapter is simple and deterministic. Input gives `n`
followed by `n` integers. The program sorts and deduplicates the values, then
prints every distinct permutation in lexicographic order, one permutation per
line with space-separated values. For `n = 0` the single empty permutation is
printed as an empty line.

## Visual: Choosing Slots in the Permutation Tree

:::visualizer kind=recursion_tree title="Permutation recursion tree for [1, 2, 3]"
:::

The trace uses `[1, 2, 3]` and contains 34 steps. The recursion tree has 16
frames: one root at depth zero, three frames at depth one, six at depth two,
and six leaves at depth three. Each frame's label and arguments record its
partial arrangement and depth, while the per-step `variables` also record the
`used` flags as a compact bit string. The `active` field points to the frame
currently being
processed, and `call_stack` shows the path from the root to that frame.

An `enter` step appears for every non-leaf frame, and a `leaf` step appears
when the partial arrangement reaches length three. Each leaf emits one line:
`1 2 3`, `1 3 2`, `2 1 3`, `2 3 1`, `3 1 2`, `3 2 1`. On the way out, every
frame gets an `exit` step whose return value counts the leaves in its subtree,
so the root reports six. Notice that the ascending loop over sorted values and
the used flags together act like an odometer: the first leaf takes the
smallest values in order, and later branches differ at the rightmost possible
slot first.

## Brute Force: Try Every Value in Every Slot

The most naive generator picks any of the `n` values for position zero, any of
the `n` values for position one, and continues for `n` positions. That builds
`n^n` tuples, most of which reuse a value, and then rejects the invalid ones
and sorts the survivors to obtain lexicographic order. It is easy to describe
and terrible in practice: for five values it inspects 3,125 tuples to keep 120.

A slightly better brute force permutes by swapping elements in place and
recurses on the remaining suffix. That is a legitimate pattern, but the usual
swap order is not lexicographic unless you add careful ordering or sort the
results at the end. The sorting step costs `O(n! * n log n)` comparisons, and
copying each candidate arrangement costs another factor of `n`. The brute
force also mishandles duplicates unless it stores complete arrangements and
deduplicates them after the fact.

## Bottleneck: Duplicate Work and Repeated Array Copies

The main inefficiencies fall into three buckets. First, generating invalid
tuples or swapping a value into a slot it already occupies wastes branches that
can be ruled out before recursing. Second, creating a fresh array per call
turns every tree edge into an `O(n)` copy, so the total extra work becomes
`O(n * n!)` copies on top of printing. Third, drawing values with replacement
when the input contains duplicates produces identical output lines many times
over; filtering at the end is expensive memory-wise.

The fix is to choose one slot per depth, keep a shared `current` buffer, and
record which input positions are unavailable with a `used` array. Pushing,
recursing, and popping cost constant time per edge. Sorting and deduplicating
beforehand removes duplicate-value repeats, and iterating indices in increasing
order gives lexicographic output for free because values are sorted.

## Optimal: Shared Buffer Plus Used Flags

Sort and deduplicate the values into `v[0..m)`. Maintain a boolean or byte
array `used[m]` and a shared `current` array. The recursive function
`permute()` checks whether `current` already has `m` values. If so, it prints
the arrangement and returns. Otherwise it loops `i` from `0` to `m - 1`; when
`used[i]` is false it sets the flag, appends `v[i]`, recurses, and then clears
the flag and removes the appended value.

Every leaf is a permutation and every distinct permutation is reachable by
exactly one path: at depth `d`, the prefix determines which `d` positions are
used; the loop tries each remaining position exactly once. Since the values
are sorted and the loop runs in ascending index order, the first differing slot
between any two permutations determines their lexicographic comparison, and
the recursion visits the smaller value first.

The search tree has `n!` leaves. The total number of nodes is
`1 + n + n(n-1) + ... + n!`, which is `O(n!)` for `n >= 2`, so the traversal
cost excluding output is `O(n!)` and the output itself is `O(n * n!)`. Extra
space is `O(n)` for `used`, `current`, and the recursion stack. When input
duplicates are kept rather than removed, the standard optimization is to sort
first and, inside the loop at each depth, skip a value when it equals the
previous value and that previous position is not currently used; the snippet
instead compacts the input up front, which is simpler and equally deterministic
for its printed-output contract.

## Code in Four Languages

The stdin protocol is the same for all four snippets: read `n` and `n`
integers, sort and deduplicate values, emit every permutation in lexicographic
order, one line per permutation. Empty input length produces one blank line.
All implementations use 64-bit values and only standard library facilities.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` plus
  `std::vector<char>` for used flags; no non-portable headers.
- **C17** (`solution.c`): `qsort`, an in-place unique pass, and `calloc` for
  flags so the empty case stays clean.
- **Python 3.12+** (`solution.py`): annotated `list[int]` and `list[bool]`,
  reading tokens as bytes and sorting a set of integers.
- **Java** (OpenJDK 17–25+): `Arrays.sort`, `Arrays.copyOf`, and `boolean[]`
  flags in a single `public class Solution`.

The branching loop is identical in shape across the languages:

C++20:

```cpp
if (current.size() == values.size()) {
    emit_permutation(current);
    return;
}
for (std::size_t i = 0; i < values.size(); ++i) {
    if (used[i]) {
        continue;
    }
    used[i] = 1;
    current.push_back(values[i]);
    permute(values, used, current);
    current.pop_back();
    used[i] = 0;
}
```

C17:

```c
if (len == count) {
    emit_permutation(current, len);
    return;
}
for (size_t i = 0; i < count; ++i) {
    if (used[i]) {
        continue;
    }
    used[i] = true;
    current[len] = values[i];
    permute(values, count, used, current, len + 1);
    used[i] = false;
}
```

Python 3.12+:

```python
if len(current) == len(values):
    emit_permutation(current)
    return
for index, value in enumerate(values):
    if used[index]:
        continue
    used[index] = True
    current.append(value)
    permute(values, used, current)
    current.pop()
    used[index] = False
```

Java:

```java
if (length == values.length) {
    emitPermutation(current, length);
    return;
}
for (int i = 0; i < values.length; i++) {
    if (used[i]) {
        continue;
    }
    used[i] = true;
    current[length] = values[i];
    permute(values, used, current, length + 1);
    used[i] = false;
}
```

## Dry Run: Permuting [1, 2, 3]

Start with `used = [false, false, false]` and `current = []`.

1. At the root, index `0` is first, so `used[0]` becomes true and `1` is
   appended. Depth one tries index `1` before index `2`, yielding prefix
   `[1, 2]`, which then has only index `2` available and prints `1 2 3`.
2. The leaf restores `used[2]` and returns to depth two, where the loop moves
   to index `2`: it sets `used[2]`, appends `3`, and depth three now has only
   index `1` free, printing `1 3 2`.
3. After both prefixes under `1` finish, the root loop advances to index `1`
   and explores `[2, ...]`, printing `2 1 3` and then `2 3 1`.
4. Finally the root chooses index `2`, which yields `3 1 2` and `3 2 1`.

The six emitted lines are:

```text
1 2 3
1 3 2
2 1 3
2 3 1
3 1 2
3 2 1
```

In the trace, the root is `f0`; its three depth-one children in pre-order are
`f1` (prefix `[1]`), `f6` (prefix `[2]`), and `f11` (prefix `[3]`). The `f0`
exit step reports six leaves, while `f1`, `f6`, and `f11` each report two.
Every depth-two frame reports one, and the six leaf frames (`f3`, `f5`, `f8`,
`f10`, `f13`, and `f15`) each report one on their exit step. Cache-like pruning
never appears because every leaf is unique.

## Proof: One Path per Ordering and Lexicographic Output

:::proof title="Invariant on depth and used flags"
Claim: at the moment `permute()` is entered at depth `d`, `current` holds `d`
values drawn from distinct indices, `used[i]` is true exactly for those `d`
indices, and the call emits every completion of this prefix using the remaining
`m - d` values exactly once, in lexicographic order.

Base case: at depth `m`, no indices remain. The call prints `current` once and
returns, which is the single completion of a full-length prefix.

Inductive step: for `d < m`, the loop visits every index `i` with
`used[i] == false` exactly once. Setting `used[i]`, appending `values[i]`, and
recursing produces a child whose prefix has `d + 1` distinct indices and whose
used flags mark exactly that prefix. By induction, each child emits all
completions of that prefix once in lexicographic order. Since every completion
of the parent prefix chooses one unique first unused index `i`, every
completion belongs to exactly one child. Because `values` is sorted and the
loop visits indices in ascending order, distinct values at the first position
where two permutations differ are emitted in ascending order; therefore
concatenating the children in loop order is lexicographic. The pop and flag
reset restore the parent state exactly for the next iteration. Termination is
immediate because depth increases by one per call and is bounded by `m`.

Deduplicating the sorted input ensures values at distinct indices are distinct,
so no two emitted lines coincide. If the input had duplicate values and were
not compacted, two index permutations producing the same value sequence would
both be printed, which is why the preprocessing step matters for the stated
output contract.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls that break permutation generation"
- **Forgetting to clear the used flag.** If `used[i]` stays true after
  returning, later branches lose that value and the output shrinks. Restore it
  after the recursive call, exactly where you pop the buffer.
- **Using `current.append` without matching pop.** Python's list is shared; a
  missing pop leaves stale values and corrupts every subsequent leaf.
- **Not handling zero values.** With `n = 0`, the base case is immediately
  true at the root, so exactly one empty line must be printed. Do not return
  early before that emission in a way that suppresses the newline.
- **Duplicates left in input.** Without sorting and compaction (or an explicit
  skip rule), `2 1 2` prints duplicate permutations. Deduplicating up front
  makes the problem well-defined and keeps the output lexicographic.
- **Assuming swap recursion is lexicographic.** Standard swap-based
  backtracking produces a valid permutation family but a different order.
  Either use a `used` flag with sorted values as in this chapter, or sort the
  final list.
- **Referencing a copied path at a leaf.** Emitting the shared buffer directly
  is fine only if the print happens before any pop; storing references for
  later printing would show a mutated list.
- **Integer width and factorial growth.** Use 64-bit inputs, and remember that
  ten values already produce 3,628,800 lines; test with small sizes unless you
  are specifically measuring output volume.
- **C flag array initialization.** Use `calloc` or an explicit loop so flags
  start false, and pair every allocation with a matching free on error paths.
:::

## Practice

Use the **Sheet** tab and filter by `backtracking/permutations` for practice
variants. The exercises below build directly on this chapter's trace.

- Modify the code to skip duplicate values without compacting the input: sort
  first, and at each depth skip an index when its value equals the previous
  index's value and that previous index is unused.
- Generate permutations of a string and return only those that have no adjacent
  equal characters; prune a branch as soon as the last two selected values are
  equal.
- Implement `k`-permutations: choose exactly `k` positions instead of all `n`,
  stopping the recursion at depth `k`.
- Compare the used-flag approach with swap-based backtracking on `[1, 2, 3]`.
  Explain why the output order differs even though both produce six lines.
- Count the nodes visited for `n = 4` and `n = 5` and verify that the ratio of
  total nodes to leaves approaches `e` as `n` grows.
- Run the seven local runner cases, including the empty input, duplicate input,
  and negative-value cases.
