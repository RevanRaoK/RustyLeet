---
title: Subsets & Combinations
volume: backtracking
slug: backtracking/subsets-combinations
summary: Generate subset and combination families by deciding include-or-skip per index.
est_minutes: 18
advanced: false
---

## Why Subsets and Combinations Matter

Many search problems are really questions about choices: which items to take,
which to leave, and in what order to explore those choices. A subset picks any
group of positions from a collection, while a combination picks a fixed-size
group. Once you can enumerate these families in a predictable order, you have a
template for knapsack-style branching, partitioned searches, constraint
satisfaction, and duplicate-removal variants.

The key design decision is not the recursion syntax; it is the order rule. If
the input values are sorted and the recursion only extends the current bundle
with larger indices, the output arrives in lexicographic order without a final
sorting pass. That deterministic order makes testing simple and lets the
visualizer show every decision as a tree edge.

This lesson's stdin contract is: the first token is `n`, followed by `n`
integers. The program sorts the values and removes duplicates, then prints every
distinct subset in lexicographic order, one subset per line with single spaces
between values. The empty subset is printed as an empty line. When `n` is zero
the output is just the newline for that empty subset.

## Visual: The Subset Decision Tree

:::visualizer kind=recursion_tree title="Subset recursion tree for [1, 2, 3]"
:::

The visualizer plays a trace for sorted values `[1, 2, 3]` over 18 steps. The
tree has eight nodes because each node represents one emitted subset: the root
is the empty subset, its children add one value, and each child only considers
indices to the right of the value that created it. An `enter` step marks a node
active and appends it to the call stack; the matching `exit` step marks that
node returned and reports how many subsets its subtree produced. The first
five nodes cover `[]`, `[1]`, `[1, 2]`, `[1, 2, 3]`, and `[1, 3]`; then the
search unwinds to start the `[2]` branch.

Watch the subtle point that the root emits the empty subset before any loop
begins. Many beginners instead recurse until every index is decided and emit
only at the leaves. That leaf-only tree has `2^n` leaves but also `2^n - 1`
internal nodes of branching work; emitting at each node produces the same
family with a cleaner correspondence between node and output.

## Brute Force: Check Every Bitmask

The most direct model for subsets is a binary mask. For a collection of `m`
distinct values there are `2^m` bit patterns; bit `i` set means include value
`i`. Iterating masks from `0` to `2^m - 1` visits every subset exactly once and
uses only `O(m)` work per mask to collect the selected values.

The catch is ordering. Mask order is not lexicographic order over the sequences
of chosen values. For `[1, 2, 3]`, mask `0` gives `[]`, mask `1` gives `[1]`,
mask `2` gives `[2]`, mask `3` gives `[1, 2]`, and so on, so the output jumps
between sizes unpredictably. Sorting the collected subsets afterwards fixes the
format but adds comparison and list allocation costs. A recursive include-or-skip
tree has the same `2^(m+1) - 1` total nodes if it emits only at depth `m`, which
also duplicates traversal overhead compared with emitting when a prefix is
formed.

## Bottleneck: Rebuilding and Copying at Every Branch

The expensive parts of naive enumeration are not the `2^m` outputs themselves;
output size is already exponential, so `Ω(m * 2^m)` characters must be written.
The waste appears in temporary state. If every recursive call creates a fresh
copy of the current subset, each edge of the decision tree pays `O(m)` for the
copy, and a balanced search can drift toward `O(m * 2^m)` extra copying before
output is even considered. Building a list at the leaf from a boolean decision
array has the same issue: each leaf rescans all `m` decisions.

Two more traps compound the problem. First, unsorted or duplicated input
produces repeated subsets and an order that depends on the original input
arrangement. Second, for fixed-size combinations, exploring every subset and
filtering by size throws away most of the tree. The remedy is to keep one
mutable bundle, sort and deduplicate the values once, and let the loop bound
`start` encode which indices are still eligible. Each node emits its current
bundle directly, and each recursive call changes only one element of state.

## Optimal: Emit at Every Node and Extend With Larger Indices

Sort and deduplicate the values into `v[0..m)`. Keep a mutable `current` list
and a recursive call `enumerate(start, current)`. The call first prints
`current`, then loops `i` from `start` to `m - 1`: push `v[i]`, recurse with
`i + 1`, and pop. Passing `i + 1` rather than `start + 1` is what keeps each
subset nondecreasing by index and prevents reordering the same values.

Why does this produce lexicographic order? For sorted values, every prefix is
emitted before its extensions, and the children of a prefix are explored in
increasing next-value order. That is exactly lexicographic order where a
shorter sequence precedes any sequence that begins with it. Every subset is
emitted at the node that built it, so there are `2^m` enter steps and `2^m`
exit steps regardless of subset size. The output cost is `Θ(m * 2^m)` in the
worst case because each emitted line can contain up to `m` numbers; recursion
uses `O(m)` stack space and the shared bundle uses `O(m)` extra slots.

The same skeleton answers the fixed-size combination question. Pass a budget
`remaining` and emit only when `remaining == 0`; stop early when
`values.size() - i < remaining` because there are not enough values left to
fill the bundle. The chapter snippet keeps the unrestricted version so the
trace stays compact.

## Code in Four Languages

All four implementations follow the same contract: read `n` and `n` integers,
sort and deduplicate them, then print every subset in lexicographic order.
Empty subsets print as an empty line. The recursion uses shared buffers so each
branch performs constant work outside of printing, and all integer values are
64-bit.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>`, `std::sort`, and
  `std::unique` with portable headers only.
- **C17** (`solution.c`): `qsort` with an overflow-free comparator, in-place
  deduplication, and explicit `malloc`/`free` pairing for empty input.
- **Python 3.12+** (`solution.py`): sorted set creation for unique values and
  annotated recursive lists.
- **Java** (openJDK 17–25+): `Arrays.sort`, in-place compaction, and a
  `long[]` buffer shared across recursive calls.

The recursive core looks like this in each language:

C++20:

```cpp
static void enumerate(const std::vector<std::int64_t>& values, std::size_t start,
                      std::vector<std::int64_t>& current) {
    emit_subset(current);
    for (std::size_t i = start; i < values.size(); ++i) {
        current.push_back(values[i]);
        enumerate(values, i + 1, current);
        current.pop_back();
    }
}
```

C17:

```c
static void enumerate(const int64_t *values, size_t count, size_t start,
                      int64_t *current, size_t len) {
    emit_subset(current, len);
    for (size_t i = start; i < count; ++i) {
        current[len] = values[i];
        enumerate(values, count, i + 1, current, len + 1);
    }
}
```

Python 3.12+:

```python
def enumerate_subsets(values: list[int], start: int, current: list[int]) -> None:
    emit_subset(current)
    for index in range(start, len(values)):
        current.append(values[index])
        enumerate_subsets(values, index + 1, current)
        current.pop()
```

Java:

```java
private static void enumerate(long[] values, int start, long[] current, int length) {
    emitSubset(current, length);
    for (int i = start; i < values.length; i++) {
        current[length] = values[i];
        enumerate(values, i + 1, current, length + 1);
    }
}
```

## Dry Run: Values [1, 2, 3]

Start with `values = [1, 2, 3]` and an empty `current`.

1. `enumerate(start=0, current=[])` prints the empty line. It then pushes `1`
   and calls `enumerate(start=1, current=[1])`.
2. That call prints `1`. It pushes `2` and calls with `current=[1, 2]`, which
   prints `1 2`, then pushes `3` and prints `1 2 3`. When that call returns, the
   `3` is popped and the loop at `[1, 2]` finds no indices after `3`, so it
   returns to `[1]`.
3. The loop in `[1]` next picks `3`, printing `1 3`. Then `[1]` returns and its
   `1` is popped.
4. Back at the root, the next index is `2`. The call with `[2]` prints `2`, then
   extends to `[2, 3]` and prints `2 3`. Finally the root tries `3` and prints
   `3`.

The complete eight-line output for the three-value input is:

```text

1
1 2
1 2 3
1 3
2
2 3
3
```

The trace records 8 enter steps and 8 exit steps around a start and done pair,
for 18 steps total. The subtree rooted at `[1]` reports four emitted subsets:
`[1]`, `[1, 2]`, `[1, 2, 3]`, and `[1, 3]`. The subtree rooted at `[2]` reports
two, the `[3]` subtree reports one, and the root reports all eight.

## Proof: Every Subset Exactly Once in Lexicographic Order

:::proof title="Induction on the eligible suffix"
Claim: for sorted distinct `values` and any `start` with `0 <= start <= m`,
`enumerate(start, current)` emits every sequence formed by appending an
increasing-index subset of `values[start..m)` to `current`, each exactly once,
in lexicographic order, and leaves `current` unchanged on return.

Base case: `start == m`. There are no eligible indices, so the function emits
`current` once and the loop does not run. The sequence family consists only of
`current` itself, which is correct, and `current` is unchanged.

Inductive step: `start < m`. The call first emits `current`, which is the
empty extension and lexicographically precedes every nonempty extension. It
then iterates `i` from `start` to `m - 1`. After pushing `values[i]`, the call
`enumerate(i + 1, current)` emits by induction all extensions of
`current + [values[i]]` using indices greater than `i`, in lexicographic order.
Because `values` is sorted, every extension beginning with `values[start]`
precedes every extension beginning with `values[start + 1]`, and within a
fixed first choice the induction hypothesis orders the remainder. The pop
after each call restores `current` exactly. Every increasing-index sequence
either is `current` or has a unique first index `i` and a unique remainder
handled by iteration `i`, so no subset is missed or repeated.

Sorting and deduplication before the call make the input distinct and
nondecreasing, so the induction applies and the printed lines are unique and
lexicographically ordered. Termination holds because each recursive call has a
strictly larger `start`, bounded above by `m`. Each line is written in linear
time in the subset size.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls that break subset enumeration"
- **Forgetting to pop.** Leaving pushed values in the shared buffer corrupts
  every later branch. Every push must have a matching pop after recursion.
- **Passing `start + 1` instead of `i + 1`.** That reuses indices to the left
  of the chosen value and produces out-of-order or duplicated subsets. The
  next eligible index depends on the loop index `i`.
- **Not sorting or deduplicating.** With repeated values, the same subset line
  appears multiple times and lexicographic order depends on input arrangement.
- **Misplacing the empty subset.** The empty subset appears as an actual blank
  line. Do not skip printing it or print a placeholder word.
- **Emitting only at leaves.** A decision-tree leaf-only generator explores
  extra internal nodes and makes the order harder to relate to prefixes.
  Emitting at every node matches the subset family directly.
- **Wrong `n = 0` behavior.** Reading zero elements must still run the root
  call so the blank line for the empty subset is printed.
- **Buffer sizing in C.** Allocate `current` for `count` elements, and allow
  the zero-count case without passing a null pointer to `qsort`. The guarded
  `if (n > 0)` keeps both `malloc` and `qsort` well-defined.
- **Treating output cost as negligible.** Exponential families grow fast; even
  for ten values there are 1,024 lines, and each line needs newline flushing
  only once at the end for good throughput.
:::

## Practice

Open the **Sheet** tab and filter by the `backtracking` volume or the chapter
`backtracking/subsets-combinations` for related problems. Before looking at
hints, reproduce the skeleton and say out loud why the recursive call uses
`i + 1`.

- Modify the snippet to emit only subsets of size `k`, keeping lexicographic
  order. Add a pruning check when fewer than `k - current.size()` values remain.
- Write the bitmask version and sort its result lexicographically, then compare
  its output with the recursive version on random three- and four-value inputs.
- Add a target sum and count subsets whose values add to the target without
  changing the traversal order.
- With duplicate input values, compare two policies: deduplicate first, and
  keep positions while skipping equal values at the same recursion depth.
- Test empty input, a single value, all-equal values, negative values, and an
  unsorted input with the local runner cases in `tests.json`.
