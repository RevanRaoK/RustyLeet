---
title: Union-Find
volume: graphs
slug: graphs/union-find
summary: Maintain disjoint sets with path compression and union by rank or size.
est_minutes: 18
advanced: false
---

## Why Union-Find Matters

Suppose edges arrive one at a time and after each one you need to know whether its
two endpoints are already connected. Recomputing connectivity with BFS after every
edge would cost `O(n + m)` per query and turn a simple task quadratic. Union-Find
(also called Disjoint Set Union, or DSU) answers connectivity and merges sets in
almost constant amortized time by remembering only a parent pointer per element.

The structure maintains a partition of `{0, ..., n - 1}` into disjoint sets. Each
set is represented by a rooted tree stored inside a single array `parent`, where
`parent[x] = x` means `x` is a root. Two operations cover every use case:

- `find(x)` walks parent pointers to the root of `x`'s set and returns it.
- `unite(a, b)` finds both roots; if they differ, it links one tree under the other,
  merging the two sets, and decrements the component count.

Union-Find is the engine behind Kruskal's minimum spanning tree algorithm, cycle
detection for incremental undirected graphs, connected-component counting, and
offline dynamic connectivity. It cannot split a set once merged, so it fits
monotonic union workloads rather than arbitrary deletions.

This chapter fixes two deterministic choices so all four languages print identical
roots. First, unions use **union by size**: the smaller tree is attached under the
larger root. On a tie, the smaller vertex id stays as the parent root. Second,
`find` uses **iterative path compression**: after locating the root, every vertex on
the path is rewritten to point directly at the root. The output prints the number
of components and the compressed root of every vertex in index order.

## Visual: Linking Roots and Compressing Paths

:::visualizer kind=graph title="Disjoint-set merges on six vertices"
:::

The visualizer runs 18 steps on six vertices with edges `(0, 1)`, `(2, 3)`,
`(1, 3)`, `(4, 5)`, and `(3, 4)` in that order. The graph's `distances` column is
repurposed as the parent array, so you can read the forest directly: initially
`[0, 1, 2, 3, 4, 5]`, meaning every vertex is its own root. The `frontier` lists the
current roots in ascending order, and the `visited` list marks non-root vertices
whose parent pointer has changed.

For each edge the trace shows two decisions. First a `find` step resolves both
endpoints to roots, displaying the compressed parent snapshot. Then a `union` step
either attaches the smaller root under the larger (or smaller id on a size tie) or
reports a redundant edge when both roots already match. After the first four edges
the forest has components `{0, 1, 2, 3}` with root 0 and `{4, 5}` with root 4. The
final edge `(3, 4)` finds root 0 for 3 and root 4 for 4, attaches root 4 under root
0 because size 4 beats size 2, and leaves one component. The last six steps call
`find` on every vertex, flattening the path `5 -> 4 -> 0` so every parent points to
0 and the roots line becomes `0 0 0 0 0 0`.

Notice that vertex `3` originally pointed at `2`; when `find(3)` discovered root 0,
path compression rewrote `3` to point directly at 0. That flattening is what keeps
future finds shallow even as more unions happen.

## Brute Force: Label Every Set From Scratch

The direct representation stores a `component_id` for each vertex. To check whether
two vertices are connected, compare their ids in `O(1)`. To merge the sets of `a`
and `b`, scan all `n` vertices and relabel every vertex whose id matches one side
to the other side.

```text
on union(a, b):
    if component[a] == component[b]:
        return
    old = component[b]
    new = component[a]
    for v in 0 .. n-1:
        if component[v] == old:
            component[v] = new
    components -= 1
```

This is correct and simple. Each `union` costs `O(n)`, so `m` unions cost `O(nm)`
time, which is quadratic on sparse graphs where `m = O(n)`. A slightly better
brute force stores an explicit adjacency list and runs BFS to test connectivity on
each edge, also costing `O(n + m)` per query. Neither approach exploits the fact
that unions only accumulate: once two groups are merged, they never separate again.

## Bottleneck: Chains of Parent Pointers

The first improvement over relabeling is to maintain a parent forest where each
union links one root to another. Linking roots is `O(1)` once roots are known, and
`find` costs the height of the tree. If unions always attach one root to the other
without ordering, an adversarial sequence can build a chain of length `n`: union
`0-1` making parent[0] = 1, then `1-2` making parent[1] = 2, and so on. A later
`find(0)` must walk `n - 1` pointers. Repeating such finds gives `O(n^2)` total work
again.

There are two independent ways to defeat deep trees:

1. **Keep trees shallow when linking.** Union by size or rank always attaches the
   smaller/shallower tree under the larger/deeper root. Every time a vertex's
   depth increases, the size of its set at least doubles, so no vertex can have depth
   greater than `floor(log2 n)`. A find then costs at most `O(log n)`.
2. **Flatten paths during finds.** Path compression rewrites every node visited on
   the path to point directly at the root. Repeated finds on the same region get
   close to `O(1)`.

Combining both gives an amortized near-constant bound. Even union by size alone is
usually enough for practical inputs, but the two tricks together are simple to
implement and underpin the theoretical inverse-Ackermann guarantee discussed in the
advanced section.

## Optimal: Union by Size With Iterative Path Compression

Initialize `parent[i] = i` and `size[i] = 1` for every vertex, with `components =
n`. `find(x)` performs two passes without recursion: the first walks to the root,
and the second walks from `x` again, pointing every visited vertex at that root.
`unite(a, b)` finds `ra = find(a)` and `rb = find(b)`. If they match, the edge is
redundant and nothing changes. Otherwise ensure `ra` is the larger set (breaking
size ties by keeping the smaller id as parent), set `parent[rb] = ra`, add
`size[rb]` into `size[ra]`, and decrement `components`.

```text
find(x):
    root = x
    while parent[root] != root:
        root = parent[root]
    while parent[x] != x:
        next = parent[x]
        parent[x] = root
        x = next
    return root

unite(a, b):
    ra = find(a)
    rb = find(b)
    if ra == rb: return
    if size[ra] < size[rb] or (size[ra] == size[rb] and ra > rb):
        swap(ra, rb)
    parent[rb] = ra
    size[ra] += size[rb]
    components -= 1
```

The two-pass iterative `find` avoids recursion depth problems on deep temporary
trees in C, C++, and Java, and is easy to reason about. Total space is `O(n)` for
parent and size arrays. For `m` unions the amortized running time is `O((n + m)
α(n))` with both optimizations, where `α` is the inverse Ackermann function and is
at most 4 for any practical input size. The final output calls `find` on every vertex
so the printed roots reflect full path compression and are deterministic.

## Code in Four Languages

All four snippets read `n m` followed by `m` pairs `u v` describing undirected edges
(possibly parallel or self-loops). They print two lines: `components: C` where `C`
is the number of connected components after all edges, and `roots: r0 r1 ...` where
`ri` is the root of vertex `i` after compressing every vertex. Input `n = 1, m = 0`
prints `components: 1` and `roots: 0`.

- **C++20** (`solution.cpp`): a `DisjointSet` class holding `std::vector<std::size_t>`
  parent and size arrays plus a component counter, with iterative `find`, `unite`,
  and `components` accessor.
- **C17** (`solution.c`): free functions `find_root` and `unite` operating on
  `malloc`ed `size_t` arrays, with the component counter passed by pointer. All
  allocations are checked and freed.
- **Python 3.12+** (`solution.py`): a typed `DisjointSet` class with list storage and
  iterative `find`/`unite`, reading raw stdin tokens.
- **Java** (`Solution.java`): a single `public class Solution` with static parent and
  size arrays and static `find`/`unite` helpers.

The union-by-size tie rule appears in every language. C++20:

```cpp
if (size_[ra] < size_[rb] || (size_[ra] == size_[rb] && ra > rb)) {
    std::swap(ra, rb);
}
parent_[rb] = ra;
size_[ra] += size_[rb];
components_ -= 1;
```

C17:

```c
if (size[ra] < size[rb] || (size[ra] == size[rb] && ra > rb)) {
    size_t tmp = ra;
    ra = rb;
    rb = tmp;
}
parent[rb] = ra;
size[ra] += size[rb];
*components -= 1;
```

Python 3.12+:

```python
if self.size[ra] < self.size[rb] or (self.size[ra] == self.size[rb] and ra > rb):
    ra, rb = rb, ra
self.parent[rb] = ra
self.size[ra] += self.size[rb]
self.components -= 1
```

Java:

```java
if (size[ra] < size[rb] || (size[ra] == size[rb] && ra > rb)) {
    int tmp = ra;
    ra = rb;
    rb = tmp;
}
parent[rb] = ra;
size[ra] += size[rb];
components--;
```

## Dry Run: Five Edges on Six Vertices

Use the visualizer input: `n = 6`, edges `(0, 1)`, `(2, 3)`, `(1, 3)`,
`(4, 5)`, `(3, 4)`.

1. **Initialize.** `parent = [0, 1, 2, 3, 4, 5]`, `size = [1, 1, 1, 1, 1, 1]`,
   `components = 6`.
2. **Edge `(0, 1)`.** `find(0) = 0`, `find(1) = 1`. Sizes tie at 1, smaller id 0
   stays parent: `parent[1] = 0`, `size[0] = 2`, `components = 5`.
3. **Edge `(2, 3)`.** Roots 2 and 3, tie at size 1, smaller id 2 stays parent:
   `parent[3] = 2`, `size[2] = 2`, `components = 4`.
4. **Edge `(1, 3)`.** `find(1)` walks `1 -> 0`, returning 0. `find(3)` walks
   `3 -> 2`, returning 2. Both sets have size 2; tie keeps smaller root 0, so
   `parent[2] = 0`, `size[0] = 4`, `components = 3`.
5. **Edge `(4, 5)`.** Roots 4 and 5, tie at size 1, smaller id 4 stays:
   `parent[5] = 4`, `size[4] = 2`, `components = 2`.
6. **Edge `(3, 4)`.** `find(3)` walks `3 -> 2 -> 0` and compresses `3` and `2` to
   point at 0. `find(4) = 4`. Size of 0's set is 4, greater than 2, so attach 4
   under 0: `parent[4] = 0`, `size[0] = 6`, `components = 1`.
7. **Final compression.** Calling `find` on every vertex compresses `5 -> 4 -> 0`
   so `parent[5] = 0`, giving final parents `[0, 0, 0, 0, 0, 0]`.

The program prints:

```text
components: 1
roots: 0 0 0 0 0 0
```

A later step in the trace shows the parent array changing from `[0, 0, 0, 0, 0, 4]`
to `[0, 0, 0, 0, 0, 0]` during the final find sweep, even though no union happened
in those steps. Path compression mutates state, which is why outputting roots after
`find` is part of the algorithm's observable behavior.

## Proof: Invariants of the Parent Forest

:::proof title="Parent pointers always form a forest whose trees are exactly the sets"
Claim 1 (forest invariant): at every point, `parent` defines a collection of rooted
trees, where a root `r` satisfies `parent[r] = r`, and the sets represented by
different roots are disjoint.

Initially every vertex is a singleton root, so the forest has `n` one-vertex trees.
`find` only rewrites parent pointers to point to an existing root and never changes
which root a vertex eventually reaches. `unite` finds roots `ra != rb`, sets
`parent[rb] = ra`, and therefore merges two distinct trees into one rooted at `ra`.
Because `ra` and `rb` were roots of disjoint trees, no cycle is created: all nodes
of `rb`'s tree now reach `ra`, which still points to itself. Other trees are
untouched, so the forest property and disjointness are preserved.

Claim 2 (`find` returns the set representative): the first loop of `find(x)`
follows parent pointers until reaching a root, which exists because the graph is a
finite forest; the second loop rewrites every node on the original path to point
directly at that root. Thus `find(x)` is idempotent and returns the same root before
and after compression. Path compression cannot merge sets or change the root of
any tree, so the partition is unchanged.

Claim 3 (component count): `components` starts at `n`, equal to the number of
singleton trees. `unite` decrements it exactly when merging two distinct roots into
one tree, which reduces the number of trees by exactly one. Redundant edges where
`ra == rb` do not decrement. By induction on the number of processed edges,
`components` always equals the number of roots and equals the number of connected
components of the graph formed by processed edges plus vertex set `0..n-1` (self-
loops and parallel edges add connectivity only if endpoints were distinct sets,
which the `ra == rb` check handles). Outputting `find(i)` for every vertex therefore
prints a consistent representative for each component.

Claim 4 (determinism): the union-by-size condition and the tie rule `ra > rb`
select the same root in all four implementations when given the same edge sequence,
and iterative two-pass compression rewrites the same paths in each implementation.
Hence all four produce identical roots lines.
:::

:::advanced
## Path Compression and Union by Rank Analysis

This section explains why the two optimizations matter and how the running-time
bounds change when you use one, the other, or both.

**Union by rank or size alone.** Assign each root a rank initially 0, or use tree
size as the snippet does. When linking two roots, attach the smaller-rank (or
smaller-size) root under the larger. A tree of size `s` has height at most
`floor(log2 s)`: linking only ever attaches a tree under a root with size at least
as large, so whenever a vertex's depth increases by 1, the size of its containing
set at least doubles. Since the set size never exceeds `n`, every vertex depth is
at most `floor(log2 n)`. A `find` therefore costs `O(log n)` worst-case, and `m`
union operations take `O((n + m) log n)` time with `O(n)` space. Rank differs from
size only in bookkeeping: rank approximates height and avoids maintaining exact
sizes, while size is exact and lets you report set sizes as a bonus. Both give the
same asymptotic bound.

**Path compression alone.** Suppose we skip the size rule and always attach one root
under the other, relying on compression alone. A single `find` can still cost
`O(n)` the first time it traverses a freshly built chain, and a sequence of `m`
operations has an amortized bound of `O((m + n) log n)` (with simple path
compression, often stated as `O(m log n)` amortized per sequence). Intuitively,
compression cannot undo a long chain that has just been built, so an adversary can
interleave long finds with chain-extending unions. Compression alone is good in
practice on random orders but lacks the strong worst-case guarantee of union by
rank.

**Both together.** With union by rank (or size) and full path compression, the
amortized cost per operation is `O(α(n))`, where `α(n)` is the inverse Ackermann
function. For every realistic value of `n` up to astronomical sizes, `α(n) <= 4`;
in practical terms operations are constant-time amortized, and a sequence of `m`
operations runs in `O((n + m) α(n))` time and `O(n)` space. The proof is
Tarjan's potential-function analysis on the ranks of parent pointers: path
compression shortcuts edges, and union by rank bounds how often a parent edge can
be traversed before its subtree rank grows. The `α(n)` factor grows so slowly that
it is indistinguishable from constant in practice, yet it is not strictly `O(1)`;
the inverse Ackermann lower bound shows no pure pointer-based disjoint-set
structure can do better in the cell-probe model.

**Implementation choices.** Two-pass iterative compression (used in the snippets)
costs one extra traversal of the same path compared with recursive compression, but
keeps the stack `O(1)` and avoids call overhead. Path halving is a one-pass variant
that rewrites `parent[x] = parent[parent[x]]` while walking; it stops on a root and
leaves a nearly flat tree, with the same asymptotic bound. Avoid compressing only
when `x` is not already a root's child; the second pass naturally leaves shallow
nodes unchanged when `parent[x] == x` or `parent[x] == root`.

:::

## Edge Cases and Common Mistakes

:::callout title="Union-Find pitfalls"
- **Forgetting path compression in `find`.** Without compression, even union by
  size gives `O(log n)` per find; with naive linking, trees can become linear
  chains and time out on inputs with 100,000 chained unions. Use the two-pass
  rewrite in every `find`.
- **Recursive `find` depth.** A recursive `find` is concise but can overflow the
  call stack on a deep temporary tree in C, C++, or Java. The iterative version in
  this chapter avoids that risk.
- **Updating size on the wrong root.** Add `size[rb]` into `size[ra]` after
  swapping so `ra` is the winning root. Updating `size[rb]` or forgetting the swap
  corrupts future union decisions.
- **Forgetting the redundant-edge check.** When `ra == rb`, return without changing
  parent, size, or `components`. Self-loops always hit this branch because
  `find(u) == find(u)`; parallel edges hit it after the first copy merges the sets.
- **Tie-break nondeterminism.** Equal-size sets could pick either root as parent.
  All four snippets choose the smaller root id on ties, so the roots line matches
  byte for byte across languages. Any deterministic tie rule works as long as all
  implementations agree.
- **Compression changes output.** Printing `parent[i]` directly without calling
  `find(i)` shows intermediate pointers; printing `find(i)` gives the canonical
  root. The snippets finalize with `find` for every vertex.
- **Zero vertices or zero edges.** With `n = 0, m = 0` the roots line is empty; with
  `n = 1, m = 0` the output is `components: 1` and `roots: 0`. Guard allocations for
  `n = 0` in C so `malloc(0)` results are never dereferenced.
- **Size overflow on huge n.** `int` size counters are enough up to two billion
  vertices, but C++ uses `std::size_t` and Python uses unbounded integers; if you
  port to 32-bit targets, check the width before storing sums of sizes.
:::

## Practice

Use the **Sheet** tab and filter for disjoint set, connected components, and
cycle-detection problems. These exercises reuse the `DisjointSet` abstraction.

- Reimplement the structure in all four languages and verify all eight cases in
  `tests.json`, especially the size-tie-break case `1 2`, `0 3`, `1 0`, `4 5` and
  the self-loop/parallel case.
- Add a `same(a, b)` query method and use it to detect whether an undirected graph
  is a forest: process edges in input order, and count an edge as creating a cycle
  whenever its endpoints already share a root. Test with a triangle and with two
  parallel edges.
- Implement Union-Find with union by rank instead of union by size and compare the
  trees built on the trace input. Explain why the resulting `roots` lines can differ
  even though the number of components is identical.
- Replace path compression with path halving and verify that a long chain of unions
  followed by finds runs in nearly linear time. Measure the number of parent hops
  before and after flattening on a random 100,000-edge graph.
- Look ahead to `graphs/dijkstra-mst` and implement Kruskal's MST using this DSU to
  skip edges whose endpoints are already connected. Confirm that at most `n - 1`
  unions are needed to build a spanning tree.
