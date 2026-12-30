---
title: Graph Representations
volume: graphs
slug: graphs/graph-representations
summary: Choose adjacency lists or matrices and model directed and undirected edges.
est_minutes: 12
advanced: false
---

## Why Graph Representations Matter

A graph is a set of vertices plus a set of edges connecting pairs of vertices. The
mathematical definition says nothing about how to store those edges in memory, yet
the storage choice shapes every traversal, shortest-path routine, and connectivity
test you write later. Picking the right representation is often the difference
between a solution that runs comfortably in a second and one that runs out of
memory before reading the input.

This chapter builds the two representations that appear in almost every graph
program: an adjacency list for each vertex and an adjacency matrix. You will learn
how directed versus undirected edges change what gets stored, how parallel edges and
self-loops behave, and how to turn a flat edge list into sorted adjacency lists in
linear time. The concrete snippet for this chapter reads an undirected graph and
prints its degree sequence and each vertex's sorted neighbor list. Those walls of
numbers are much easier to inspect than an unlabeled blob of integers, and they
reveal representation bugs quickly.

Two conventions matter throughout the chapter. First, vertices are numbered `0`
through `n - 1`. Second, an undirected edge `{u, v}` with `u != v` contributes one
entry to `u`'s list and one entry to `v`'s list; a self-loop `{u, u}` contributes
two entries to `u`'s list, so the degree of `u` counts the loop twice. Parallel
edges are kept as separate entries in adjacency lists. An adjacency matrix collapses
parallel edges into a single bit, which is one of the trade-offs you must remember.

## Visual: Building Sorted Adjacency Lists

:::visualizer kind=graph title="From edge list to adjacency lists"
:::

The visualizer builds the representation of a five-vertex, six-edge graph with
edges `(0, 1)`, `(0, 2)`, `(1, 2)`, `(1, 3)`, `(2, 4)`, and `(3, 4)` in 13 steps.
Each graph step carries the full node and edge snapshot, highlighted visited
vertices, active endpoints, and distance slots. For this representation lesson the
`distances` column is repurposed as the running degree counter of every vertex: it
starts at `[0, 0, 0, 0, 0]` and finishes at `[2, 3, 3, 2, 2]`. The active edge walks
the input edge list from top to bottom while the frontier marks the endpoints being
added.

After the six insertion steps, the five row steps sort each adjacency list and
finish one neighbor row at a time. Notice that every edge increments two counters,
which is why the final degrees sum to `12 = 2 * 6`, twice the edge count. The
finished rows are:

```text
0: 1 2
1: 0 2 3
2: 0 1 4
3: 1 4
4: 2 3
```

Sorting each row is not required for correctness of later traversals, but it makes
the output deterministic across languages and makes BFS or DFS neighbor order
predictable when you reach the next chapters.

## Brute Force: Query the Raw Edge List

With no preprocessing, you store only the list of `m` edges as pairs `(u, v)`. To
answer "which vertices are adjacent to `u`?", scan all `m` edges and collect those
incident to `u`.

```text
neighbors(edges, u):
    result = []
    for (a, b) in edges:
        if a == u:
            result.append(b)
        if b == u:
            result.append(a)
    return result
```

For an undirected edge `(u, v)` stored once, both branches fire when needed: if
`a == u` we see neighbor `v`, and if `b == u` we see neighbor `v`. For a self-loop
`(u, u)` both branches append `u`, matching the double-count convention. The exact
self-loop handling is already a trap, and worse, every neighbor query costs `O(m)` time. A BFS that asks
for the neighbors of each vertex therefore spends `O(nm)` time, which on a sparse
graph with `n = 100,000` and `m = 200,000` means ten billion comparisons. Repeatedly
scanning the edge list is simple, and for the single operation "print all edges" it
is fine, but it does not scale to repeated local queries.

At the other extreme, a dense `n x n` adjacency matrix stores a cell for every
ordered pair of vertices. Reading an edge is `O(1)`, but constructing it takes
`O(n^2)` memory. For the same sparse graph with `n = 100,000`, that matrix would
need ten billion entries, most of them zero.

## Bottleneck: Local Queries Need Local Storage

The bottleneck is the mismatch between the query we ask most often ("give me all
neighbors of `u`") and the layout of a flat edge list ("all edges together"). The
edge list groups data by edge, but traversals need data grouped by vertex. The
adjacency matrix groups by vertex too, but pays for every possible pair even when
few edges exist.

An adjacency list sits in the middle: one variable-length row per vertex containing
exactly its incident edge entries. The total storage is `O(n + m)` entries for a
directed graph and `O(n + 2m)` for an undirected graph, and iterating over a
vertex's neighbors takes time proportional to its degree rather than to `m`. The
cost is that checking whether a specific edge `(u, v)` exists scans `u`'s row in
`O(deg(u))` time, or `O(log deg(u))` if the row is kept sorted and binary-searched.
That trade is almost always good for sparse graphs and traversals.

Constructing the lists naively by `push_back` into a vector per vertex still
amortizes to `O(n + m)` time, and sorting rows adds `O(sum deg(v) log deg(v))`,
which is bounded by `O(m log m)` because parallel edges allow a degree of up to
`2m`. If rows do not need to be sorted, construction is linear.

## Optimal: Sorted Adjacency Lists

Read `n` and `m`, keep every edge in two flat arrays for one pass, count how many
entries each vertex needs, allocate exactly that many slots per row, fill the rows
by walking the edges a second time, then sort each row.

```text
degree = [0] * n
for each edge (u, v):
    store edge
    degree[u] += 1
    degree[v] += 1
adj = [array of length degree[i] for i in 0..n-1]
fill = [0] * n
for each edge (u, v):
    adj[u][fill[u]++] = v
    adj[v][fill[v]++] = u
for each row in adj:
    sort(row)
```

This two-pass build lets the C and Java snippets allocate rectangular or per-row
storage with exact sizes instead of repeatedly reallocating. It also works for
directed graphs with one small change: store only `u -> v` (increment `degree[u]`
and append `v` to `adj[u]`), not the reverse entry. For a self-loop `(u, u)`, both
insertion statements execute on the same row, producing two entries as required by
the degree convention. Parallel edges produce duplicate entries; sorting keeps them
adjacent, which is how the bitset-style adjacency matrix would lose information.

The adjacency matrix alternative is a flat `n x n` array of booleans or weights. It
shines when the graph is dense, when you need `O(1)` edge lookups or edge weight
updates, or when `n` is small enough that `n^2` fits easily. For sparse graphs, the
list representation wins on both memory and iteration speed. Later in the course,
weighted graphs store `(neighbor, weight)` pairs in each list entry, extending the
same idea without changing the outer structure.

## Code in Four Languages

All four snippets read `n m` followed by `m` pairs `u v` describing an undirected
graph with vertices `0..n-1`. Each prints one line of `n` space-separated degrees,
then `n` lines of the form `vertex: neighbor neighbor ...` with neighbors sorted
ascending. When a vertex has no neighbors the line is just `vertex:`. Self-loops
appear twice and parallel edges appear with multiplicity. Input `n = 1, m = 0`
prints `0` followed by `0:`.

- **C++20** (`solution.cpp`): `std::vector<std::vector<int>>` adjacency rows;
  edges are pushed directly and each row is sorted with `std::sort`. Empty input is
  handled before allocation.
- **C17** (`solution.c`): two flat `int` arrays store the input edges, `calloc`
  tracks degrees and fill cursors, and per-row buffers are sized exactly before
  `qsort` on each row. All allocations are freed on success and on error paths, and
  zero-sized rows remain `NULL` and are never passed to `qsort`.
- **Python 3.12+** (`solution.py`): `list[list[int]]` rows built from raw stdin
  bytes, each row sorted in place, and output accumulated as lines.
- **Java** (`Solution.java`): a single `public class Solution` with parallel edge
  arrays, degree counting, exactly sized `int[][] adj`, and `Arrays.sort` per row.

The core insertion step is the same in each language. C++20:

```cpp
for (std::size_t e = 0; e < m; ++e) {
    int u = 0;
    int v = 0;
    std::cin >> u >> v;
    adj[static_cast<std::size_t>(u)].push_back(v);
    adj[static_cast<std::size_t>(v)].push_back(u);
}
```

C17:

```c
for (size_t e = 0; e < m; ++e) {
    int u = from[e];
    int v = to[e];
    adj[(size_t)u][fill[(size_t)u]++] = v;
    adj[(size_t)v][fill[(size_t)v]++] = u;
}
```

Python 3.12+:

```python
for _ in range(m):
    u = int(data[pos])
    v = int(data[pos + 1])
    pos += 2
    adj[u].append(v)
    adj[v].append(u)
```

Java:

```java
for (int e = 0; e < m; e++) {
    int u = from[e];
    int v = to[e];
    adj[u][fill[u]++] = v;
    adj[v][fill[v]++] = u;
}
```

## Dry Run: Five Vertices and Six Edges

Use the visualizer graph: `n = 5`, `m = 6`, edges `(0, 1)`, `(0, 2)`, `(1, 2)`,
`(1, 3)`, `(2, 4)`, `(3, 4)`.

1. **Start.** All five adjacency rows are empty and degree counters are
   `[0, 0, 0, 0, 0]`.
2. **Edge `(0, 1)`.** Append `1` to row 0 and `0` to row 1; degrees become
   `[1, 1, 0, 0, 0]`.
3. **Edge `(0, 2)`.** Row 0 gets `2`, row 2 gets `0`; degrees
   `[2, 1, 1, 0, 0]`.
4. **Edge `(1, 2)`.** Row 1 gets `2`, row 2 gets `1`; degrees
   `[2, 2, 2, 0, 0]`.
5. **Edge `(1, 3)`.** Row 1 gets `3`, row 3 gets `1`; degrees
   `[2, 3, 2, 1, 0]`.
6. **Edge `(2, 4)`.** Row 2 gets `4`, row 4 gets `2`; degrees
   `[2, 3, 3, 1, 1]`.
7. **Edge `(3, 4)`.** Row 3 gets `4`, row 4 gets `3`; degrees
   `[2, 3, 3, 2, 2]`.
8. **Sort rows.** Row 0 is `[1, 2]`, row 1 is `[0, 2, 3]`, row 2 is `[0, 1, 4]`,
   row 3 is `[1, 4]`, and row 4 is `[2, 3]`.

The program prints:

```text
2 3 3 2 2
0: 1 2
1: 0 2 3
2: 0 1 4
3: 1 4
4: 2 3
```

Check the degree sum: `2 + 3 + 3 + 2 + 2 = 12`, which equals twice the six edges.
That identity holds for every undirected multigraph when self-loops count twice, and
it is a fast sanity check for representation bugs.

## Proof: Representation Preserves Incidence

:::proof title="Adjacency rows encode exactly the incident edge entries"
Claim: for every vertex `i`, the number of entries in `adj[i]` equals the degree of
`i` counting a self-loop twice, and the sorted row lists exactly the other endpoints
of incident edges with multiplicity.

For each input edge `(u, v)` with `u != v`, the insertion loop appends `v` to the
row of `u` and appends `u` to the row of `v`. Thus `u` receives exactly one entry
per edge incident to it, and likewise for `v`, and no unrelated pair is ever
touched. If `u == v`, both appends target row `u`: one adds `v = u`, the other adds
`u`, so two entries are added and the degree counter increments twice, matching the
handshake convention that a loop contributes two to the degree. Since the degree
counter is incremented by the same number of appends, `degree[i]` matches the row
length in every case, including parallel edges, which follow the same two-append
pattern and therefore appear with multiplicity.

The pre-scan pass allocates `degree[i]` slots for row `i`, and the fill pass writes
`degree[i]` entries because each edge contributes the same appends in both passes.
No slot is read before it is written and no write goes past the allocated length.
Sorting a row permutes its entries, so it preserves the multiset of neighbors and
the row length. Outputting rows in vertex order with sorted entries therefore
produces a canonical representation of the graph independent of input edge order.
:::

## Edge Cases and Common Mistakes

:::callout title="Representation errors that bite later"
- **Forgetting the reverse entry.** Adding only `u -> v` while calling the graph
  undirected makes edges look directed and degrees wrong. Decide the graph type
  first, then write one or two appends accordingly.
- **Self-loop double counting.** Under the standard undirected degree convention a
  loop `(u, u)` counts twice. Our snippets achieve this automatically by appending
  `v` and `u` even when they are equal; a matrix stores only a single bit and loses
  that distinction.
- **Parallel edges.** Lists keep duplicates, matrices collapse them. Sorting rows
  keeps duplicates next to each other and makes deterministic output easy; do not
  silently deduplicate unless the problem says the graph is simple.
- **Isolated vertices.** With `n` vertices and fewer than `n` connected components,
  some rows are empty. Print `i:` with no trailing space rather than skipping the
  line.
- **Matrix memory blowup.** Never allocate an `n x n` matrix without bounding `n`.
  A graph with `n = 100,000` needs ten billion cells; if the graph is sparse, that
  is the wrong tool.
- **Zero-based versus one-based input.** This chapter uses `0..n-1`. If a judge uses
  `1..n`, convert consistently when reading and keep the internal representation
  zero-based, or every neighbor lookup will be shifted by one.
- **Empty allocation in C.** Calling `malloc(0)` may return `NULL`; guard
  zero-degree rows so `qsort` is never called with a null pointer and zero elements.
- **Determinism.** If rows are not sorted, the printed output depends on input edge
  order and language-specific container behavior. Sorting rows gives every
  implementation identical bytes.
:::

## Practice

Use the **Sheet** tab and filter for graph representation, degree sequence, and
adjacency problems. These exercises reinforce the layout decisions from the lesson.

- Reimplement the snippet in all four languages and run every case in `tests.json`,
  including the self-loop case `1 1 / 0 0` and the parallel-edge case with repeated
  `0 1` edges.
- Extend the snippet to read a directed graph instead of an undirected one. Only
  append `v` to `adj[u]` and count out-degrees; then add a second output line for
  in-degrees and explain how self-loops affect both counters.
- Add an `O(1)`-lookup variant using an adjacency matrix for graphs with `n <= 1000`
  and compare its memory usage with the list version on a sparse graph with `m = n`.
- Write a function that converts a sorted adjacency-list undirected graph into an
  edge list with each edge printed once (`u < v`) and self-loops printed once.
  Verify that feeding the result back into the snippet reproduces the same rows.
- Benchmark iterating over all neighbors in list form versus scanning an `n x n`
  matrix for `n = 5,000, m = 10,000`, and state when each representation is the
  right choice in your own words.
