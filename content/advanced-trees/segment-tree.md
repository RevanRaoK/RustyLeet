---
title: Segment Tree
volume: advanced-trees
slug: advanced-trees/segment-tree
summary: Build a tree of aggregates for range queries with point or lazy updates.
est_minutes: 22
advanced: true
---

## Why Segment Trees Exist

An array answers point updates in `O(1)` and range queries by scanning, which
costs `O(n)`. A prefix-sum array answers static range sums in `O(1)`, but a
single point update invalidates every later prefix entry, again costing `O(n)`
to repair. Segment trees find the balance for dynamic arrays: both updates and
range queries run in `O(log n)` time, and the same structure supports any
associative aggregate such as sum, minimum, maximum, or product.

The idea is to store partial answers for a hierarchy of intervals. The root
represents the whole array. Each internal node splits its interval at the
midpoint and stores the combination of its two child intervals; leaves store
single array elements. A range query descends only into nodes whose intervals
intersect the query, reusing stored values for nodes fully covered by the
query. A point update changes one leaf and then recomputes only the ancestors
of that leaf, which is one root-to-leaf path.

## Visual: Building, Querying, and Updating a Segment Tree

:::visualizer kind=tree_heap_trie title="Segment tree with sum and minimum"
:::

The trace builds the tree for `5 2 8 1 9 3`. Each node's label is its inclusive
array interval, and the displayed value is the interval sum; the variables and
narration also track the interval minimum. Leaves `[0,0]` through `[5,5]` hold
the individual values, and parents combine their children: for example
`[0,1]` has sum `7` and min `2`, while root `[0,5]` has sum `28` and min `1`.

The range sum query `[1,4]` visits only the nodes fully inside the range:
`[1,1]` contributes `2`, `[2,2]` contributes `8`, and `[3,4]` contributes
`1 + 9 = 10`, giving `20`. Each covered node is highlighted as it is accepted.
The range minimum query `[0,3]` uses whole intervals `[0,2]` (min `2`) and
leaf `[3,3]` (min `1`), answering `1` without scanning every element. Finally
updating index `2` to `0` walks from leaf `[2,2]` up through its ancestors,
recomputing sums and mins until the root reflects the change.

## Brute Force: Scan the Range Each Time

The direct approach walks every index from `l` through `r` and accumulates the
sum or tracks the minimum. A query costs `O(r - l + 1)`, which is `O(n)` in
the worst case, while a point update writes `a[i] = value` in `O(1)`. With
`q` queries and updates, the total is `O(q n)` if queries cover large ranges.

A second naive improvement is to recompute the whole prefix-sum array after
each update: each update costs `O(n)` and each query becomes `O(1)`. Neither
version handles alternating updates and range queries well; the adversary can
always pick the operation that is linear.

## Bottleneck: One Change Invalidates Many Overlapping Summaries

There are only `n` elements, yet `O(n^2)` intervals that could be queried. The
brute force recomputes overlapping interval aggregates from raw values instead
of reusing shared structure. Prefix sums compress all prefixes into one array,
but an update changes all prefixes that include the updated index.

The segment tree stores a sparse selection of `O(n)` intervals in a hierarchy:
every interval is either represented directly or split into two children. Any
query range can be decomposed into `O(log n)` tree nodes, and any point update
affects only the `O(log n)` nodes on its ancestor path. That is the structural
reason dynamic range queries reach logarithmic time.

## Optimal: Recursive Segment Tree With Sum and Min

A one-indexed array of size `4n` safely holds the tree for `n` leaves. Build
runs in `O(n)` because each node is created once. Query and update recurse from
the root and use the midpoint `l + (r - l) / 2` to avoid overflow.

```text
build(node, l, r):
    if l == r:
        sum[node] = min[node] = a[l]
        return
    mid = l + (r - l) / 2
    build(node*2, l, mid)
    build(node*2+1, mid+1, r)
    pull(node)

pull(node):
    sum[node] = sum[node*2] + sum[node*2+1]
    min[node] = min(min[node*2], min[node*2+1])

query_sum(node, l, r, ql, qr):
    if ql <= l and r <= qr: return sum[node]
    mid = l + (r - l) / 2
    result = 0
    if ql <= mid: result += query_sum(left, ...)
    if qr > mid: result += query_sum(right, ...)
    return result

query_min(node, l, r, ql, qr):
    if ql <= l and r <= qr: return min[node]
    mid = l + (r - l) / 2
    result = +infinity
    if ql <= mid: result = min(result, query_min(left, ...))
    if qr > mid: result = min(result, query_min(right, ...))
    return result

update(node, l, r, index, value):
    if l == r:
        sum[node] = min[node] = value
        return
    mid = l + (r - l) / 2
    if index <= mid: update(left, ...)
    else: update(right, ...)
    pull(node)
```

Each operation visits at most `O(log n)` fully covered nodes and boundary
paths, so query and update are `O(log n)` (technically `O(log n)` nodes for a
balanced binary tree over `n` leaves). Sums use 64-bit integers, and minimum
queries initialize an accumulator with `INT64_MAX` / `Long.MAX_VALUE` or
`None` in Python.

## Code in Four Languages

Input format:

1. First line: `n`, the array length.
2. Second line: `n` signed integers.
3. Third line: `q`, the number of operations.
4. Each of the next `q` lines is `S l r`, `M l r`, or `U i v`, where ranges
   are inclusive and 0-based. `S` prints the range sum, `M` prints the range
   minimum, and `U` sets position `i` to `v`.

- **C++20** (`solution.cpp`): a `SegmentTree` class over `std::vector` with
  `LLONG_MAX` as the minimum identity and `std::min`.
- **C17** (`solution.c`): `calloc`/`malloc` arrays of size `4*n+4`, recursive
  helpers, and complete cleanup before every exit.
- **Python 3.12+** (`solution.py`): annotated recursive methods with `None` as
  the query-minimum sentinel before combining.
- **Java** (`Solution.java`): one `public class Solution` with `long[]` arrays
  and `Long.MAX_VALUE` as the minimum identity.

The shared combine step in C++20 and C17:

```cpp
void pull(int node) {
    sum[static_cast<std::size_t>(node)] =
        sum[static_cast<std::size_t>(node * 2)] +
        sum[static_cast<std::size_t>(node * 2 + 1)];
    minimum[static_cast<std::size_t>(node)] =
        std::min(minimum[static_cast<std::size_t>(node * 2)],
                 minimum[static_cast<std::size_t>(node * 2 + 1)]);
}
```

```c
tree->sum[node] = tree->sum[node * 2] + tree->sum[node * 2 + 1];
tree->minimum[node] = tree->minimum[node * 2] < tree->minimum[node * 2 + 1]
                          ? tree->minimum[node * 2]
                          : tree->minimum[node * 2 + 1];
```

Python 3.12+:

```python
def _pull(self, node: int) -> None:
    self.sum[node] = self.sum[node * 2] + self.sum[node * 2 + 1]
    self.minimum[node] = min(self.minimum[node * 2], self.minimum[node * 2 + 1])
```

Java:

```java
private void pull(int node) {
    sum[node] = sum[node * 2] + sum[node * 2 + 1];
    minimum[node] = Math.min(minimum[node * 2], minimum[node * 2 + 1]);
}
```

## Dry Run: Array `5 2 8 1 9 3`

Build intervals with midpoint `(l + r) / 2`:

- Root `[0,5]`: sum `28`, min `1`.
- Left child `[0,2]`: split into `[0,1]` (leaves `5`, `2`, sum `7`, min `2`)
  and `[2,2]` (leaf `8`). So `[0,2]` has sum `15` and min `2`.
- Right child `[3,5]`: split into `[3,4]` (leaves `1`, `9`, sum `10`, min `1`)
  and `[5,5]` (leaf `3`). So `[3,5]` has sum `13` and min `1`.

Query `S 1 4` (inclusive):

1. Root `[0,5]` is not fully inside; recurse both sides because `1 <= mid=2`
   and `4 > 2`.
2. Left `[0,2]`: mid `1`. Left child `[0,1]` overlaps at `[1,1]`: descend to
   `[1,1]` which is fully covered, contribution `2`. Right child `[2,2]` is
   fully covered, contribution `8`. Left partial result `10`.
3. Right `[3,5]`: mid `4`. Left child `[3,4]` is fully covered, contribution
   `1 + 9 = 10`; right `[5,5]` has `5 > 4`, skipped.
4. Total `10 + 10 = 20`.

Query `M 0 3`: root `[0,5]` not covered. Left `[0,2]` is fully inside
`[0,3]`, min `2`. Right `[3,5]` overlaps at `3`: its left child `[3,4]`
descends to `[3,3]` min `1`; `[5,5]` skipped. Result `min(2, 1) = 1`.

Update `U 2 0`: leaf `[2,2]` changes from `8` to `0`. Ancestors recompute:
`[0,2]` becomes sum `7`, min `0` (since `(7,0)`); root `[0,5]` becomes sum
`20`, min `0`. A later `S 1 4` would return `2 + 0 + 10 = 12`.

## Proof: Segment Tree Answers Are Exact

:::proof title="Invariant on node intervals"
Claim: for every node covering interval `[l, r]`, `sum[node]` equals the sum
of `a[l..r]` and `min[node]` equals the minimum of `a[l..r]` after every build
and update operation. Every query combines exactly the covered portion of the
requested range.

Base case: a leaf node has `l == r` and is assigned `a[l]` directly, so both
values are exact for its single-element interval.

Build/update induction: an internal node splits `[l, r]` at `mid` into
`[l, mid]` and `[mid + 1, r]`, which are disjoint and together cover `[l, r]`.
By induction the children hold exact sums and mins for those halves, and
`pull` sets the parent to their sum and minimum. During an update only one
child changes; recomputing `pull` bottom-up restores the invariant on every
ancestor, while untouched subtrees remain correct.

Query correctness: a node whose interval lies fully inside `[ql, qr]`
contributes its stored value, which equals the aggregate over that whole
interval by the invariant. If a node only partially overlaps, the query
recurses only into children that actually intersect the range, because checking
`ql <= mid` and `qr > mid` skips disjoint halves. The query range therefore
partitions into disjoint fully covered nodes plus recursive boundary pieces;
summing or minimizing their values yields the aggregate over `[ql, qr]` with
no element counted twice and none missed. The query never touches nodes
outside the range, so the identity initializations (zero for sum, `+inf` for
min) never pollute the result when the query is nonempty.
:::

## Edge Cases and Common Mistakes

:::callout title="Segment tree pitfalls"
- **Inclusive versus half-open ranges.** This chapter uses inclusive `[l, r]`
  for both node intervals and queries. Mixing conventions by one index causes
  wrong answers or infinite recursion.
- **Midpoint overflow.** Use `l + (r - l) / 2` in C, C++, and Java; `(l + r)
  / 2` can overflow for large indices.
- **Wrong minimum identity.** Initialize partial minimum results with
  `INT64_MAX` / `Long.MAX_VALUE` or a careful `None` in Python, not with zero
  when values may be negative.
- **Sum overflow.** Store sums in signed 64-bit integers; a few billion-range
  values already exceed 32-bit range.
- **Array sizing.** A recursive segment tree with one-based child indices needs
  up to `4 * n + 4` slots; using `2 * n` can overwrite nodes when `n` is not a
  power of two.
- **Point update at a leaf.** Update must both write the leaf and recompute all
  ancestors; forgetting `pull` leaves stale internal aggregates.
- **Empty input array.** For `n == 0`, all four snippets ignore updates,
  return `0` for a range sum, and return the signed 64-bit maximum
  (`INT64_MAX`/`LLONG_MAX`/`Long.MAX_VALUE`/`2**63 - 1` in Python) as the
  no-minimum sentinel for a range minimum. Guard build so it is not called
  with `0, -1`.
:::

:::advanced
## Lazy Propagation and Iterative Variants

The tree above supports point updates and range queries. Many problems instead
need **range updates**: add a value to every element in `[l, r]`, or assign a
whole interval. Updating every leaf would cost `O(n)`, so segment trees add a
`lazy` tag per node. When a node is fully covered by an update, apply the change
to its stored aggregate and record the tag without descending. Only when a
later query or partial update needs the children do we push the tag down to
both children. Each operation still visits `O(log n)` nodes, so range add plus
range sum stays logarithmic.

Lazy tags work best when updates compose predictably. Addition tags combine by
adding; assignment tags overwrite pending additions; affine transforms need a
pair of multiplier and offset and careful order of composition. A common bug
is forgetting to push before recursing into a partially covered interval, which
makes children disagree with their parent.

For point updates only, an **iterative segment tree** with size rounded up to a
power of two stores nodes in a flat array of length `2 * size`. Leaves sit at
`size + i`, parents at `i / 2`, and updates walk `i >>= 1`. Iterative trees are
compact and fast but need extra care for non-commutative aggregates such as
matrix products, where left and right order matters.

A **disjoint sparse table** or sparse table can answer static range queries in
`O(1)` when updates are absent, and a **Fenwick tree** answers dynamic prefix
sums with much less code when the operation is addition and inverses exist.
Choose the simplest structure that supports the required operations within the
constraints: segment tree for arbitrary associative aggregates with updates,
lazy segment tree when ranges are updated, Fenwick for dynamic sums, and prefix
arrays or sparse tables when the array never changes.
:::

## Practice

Open the **Sheet** tab and filter by `advanced-trees/segment-tree` for range
query and update problems. Draw the interval tree before coding to check which
nodes a query covers.

- Implement range maximum and range gcd in the same tree structure and verify
  with brute force on random small arrays.
- Add lazy range addition with range sum queries, then test when updates and
  queries partially overlap.
- Build an iterative bottom-up segment tree for range sum and compare its speed
  and array size with the recursive version.
- Solve the problem of counting elements in a range that are greater than a
  threshold using a merge-sort tree variant.
- Verify all eight cases in `tests.json`, including empty and single-element arrays,
  negative values, duplicate values, and sums exceeding 32-bit range.
