---
title: Dijkstra & MST
volume: graphs
slug: graphs/dijkstra-mst
summary: Find shortest paths with a priority queue and spanning trees with cut-safe edges.
est_minutes: 22
advanced: false
---

## Why Weighted Graphs Need Two Tools

Up to now every edge cost the same, so BFS found shortest paths by counting hops.
Real graphs carry weights: travel times, cable lengths, transaction fees, or latency
between servers. Two fundamental questions appear immediately:

1. **Single-source shortest paths.** Starting from a source vertex, what is the
   minimum total weight of a path to every vertex? For **non-negative edge weights**
   Dijkstra's algorithm answers this by always finalizing the closest unfinalized
   vertex first.
2. **Minimum spanning tree (MST).** In a connected undirected graph, keep a subset
   of edges that connects all vertices with minimum possible total weight and no
   cycles. Kruskal's algorithm sorts edges by weight and adds one whenever it joins
   two previously separate components.

Both algorithms rely on the same safety principle: a cheapest edge crossing a cut is
safe to commit to. This chapter's snippet reads an undirected weighted graph and one
source vertex, runs Dijkstra with a lazy binary heap from that source, and runs
Kruskal with Union-Find to compute the MST cost. It prints shortest distances
(`-1` for unreachable vertices) and either the MST total or `disconnected` when the
graph cannot be spanned.

**Weight domain:** Dijkstra in this chapter requires **non-negative edge weights
(`weight >= 0`)**. Negative edges break the settled-once invariant; use Bellman-Ford
or Johnson's algorithm for graphs with negative weights. Kruskal's MST works with
negative weights too, because it only needs ordering, but the shared input contract
for this chapter documents non-negative weights so both algorithms share one valid
domain. Zero-weight edges are allowed and are exercised by the tests.

## Visual: Dijkstra With a Lazy Min-Heap

:::visualizer kind=graph title="Settling nearest vertices and discarding stale heap entries"
:::

The visualizer runs Dijkstra on a five-vertex graph with source `0` and weighted
edges `(0, 1, 4)`, `(0, 2, 1)`, `(2, 1, 2)`, `(1, 3, 5)`, `(2, 3, 8)`, and
`(3, 4, 3)` across 21 steps. The `distances` column shows current tentative
distances (unknown entries are blank/None). `visited` collects settled vertices,
`frontier` shows discovered vertices that are not yet settled, and the active node
and edge highlight the current extraction or relaxation.

The first settled vertex is `0` at distance `0`. Relaxing `0-1` sets tentative `4`
for vertex `1`, and relaxing `0-2` sets tentative `1` for vertex `2`. The heap
pops `(1, 2)` next, which finds a cheaper route to `1`: `2 + 1 = 3 < 4`, so vertex
`1`'s tentative distance drops to `3` and a new entry `(3, 1)` is pushed. The old
entry `(4, 1)` stays in the heap and is discarded later when popped — the trace
explicitly shows two `stale` steps, one for `(4, 1)` and one for `(9, 3)`.
Vertex `3` is reached at distance `8` via `1`, and vertex `4` at distance `11` via
`3`. Final distances are `0 3 1 8 11`.

On the same graph, sorting edges by weight produces this order: weight 1 edge
`0-2`, weight 2 edge `2-1`, weight 3 edge `3-4`, weight 4 edge `0-1`, weight 5
edge `1-3`, and weight 8 edge `2-3`. Kruskal accepts `0-2`, `2-1`, `3-4`, and then
`1-3` weight `5`, skipping `0-1` weight `4` because it closes a cycle inside
`{0, 1, 2}` and skipping `2-3` weight `8` because its endpoints are already
connected. The MST cost is `1 + 2 + 3 + 5 = 11`.

## Brute Force: Repeated Relaxation and Spanning Tree Enumeration

For shortest paths, one simple correct method is Bellman-Ford-style relaxation:
repeat `n - 1` passes over every edge and update `dist[v] = min(dist[v], dist[u] +
w)` for both directions of each undirected edge. After at most `n - 1` passes
every shortest simple path has been discovered, because any simple path has at
most `n - 1` edges.

```text
dist[source] = 0, others = infinity
repeat n - 1 times:
    changed = false
    for each undirected edge (u, v, w):
        if dist[u] + w < dist[v]: dist[v] = dist[u] + w; changed = true
        if dist[v] + w < dist[u]: dist[u] = dist[v] + w; changed = true
    if not changed: break
```

This handles negative weights (unless negative cycles exist) and is easy to verify,
but costs `O(nm)` time in the worst case. On a sparse graph with `n = 100,000` and
`m = 200,000`, that is twenty billion relaxation checks.

For the MST, enumerate all subsets of edges of size `n - 1`, check whether each
subset connects all vertices without cycles, and keep the minimum total weight.
There are `C(m, n - 1)` subsets, exponential in the worst case even for modest
graphs. A backtracking search that builds spanning trees vertex by vertex is also
exponential. Neither brute force uses the cut structure that makes MST greedy.

## Bottleneck: Rescanning Edges That Cannot Improve Anything

Bellman-Ford's waste is that each pass revisits every edge, including edges deep
inside already-settled regions. When weights are non-negative, the closest
unsettled vertex has a final shortest distance: any alternative path to it would
have to leave the settled region through an edge of non-negative weight, which
cannot make the path shorter than the smallest tentative distance already known.
Once a vertex is finalized, its outgoing edges only need to be relaxed once. A
priority queue gives us the next closest unsettled vertex without scanning all
vertices or all edges repeatedly.

For Kruskal, the bottleneck in subset enumeration is guessing which edges belong
together. The **cut property** removes the guessing: take any partition of the
vertices into two nonempty sides; a minimum-weight edge crossing that partition
belongs to some MST. Processing edges in globally sorted weight order and adding an
edge whenever it connects two different components is applying the cut property to
the cut between the two components the edge would join. Union-Find tests "different
components?" and merges them in near-constant amortized time, so the only real cost
left is sorting the edges.

## Optimal: Dijkstra With a Lazy Heap and Kruskal With Union-Find

**Dijkstra.** Keep a `dist` array initialized to infinity, set `dist[source] = 0`,
and push `(0, source)` into a min-heap of `(distance, vertex)` pairs. Repeatedly pop
the smallest pair `(d, u)`. If `d != dist[u]` the entry is stale because a shorter
path was found later; skip it. Otherwise settle `u` and for every edge `(u, v, w)`
check whether `d + w < dist[v]`; if so update `dist[v]` and push `(dist[v], v)`.
With a binary heap and lazy duplicate entries, at most one push happens per
successful relaxation and each outgoing edge is scanned once when its source is
settled. There are `O(m)` heap operations on a heap of size `O(m)`, so the running
time is `O(m log m)` (which simplifies to `O((n + m) log n)` when `m = O(n)`), with
`O(n + m)` memory including the heap. Unreached vertices stay at infinity and print
`-1`.

**Kruskal.** Sort all `m` edges by `(weight, normalized endpoints)` ascending. Scan
from smallest weight to largest, keeping a Union-Find over the `n` vertices. If an
edge's endpoints are in different sets, union them, add the edge's weight to
`mst_cost`, and increment the number of accepted edges. Stop early once `n - 1`
edges are accepted. If fewer than `n - 1` edges were accepted after scanning all
edges, the graph is disconnected and no spanning tree exists. For `n = 1` the empty
set of edges is a spanning tree of cost `0`. Sorting takes `O(m log m)` time and
Union-Find contributes near `O(m α(n))`, so total time is `O(m log m)` with `O(n +
m)` memory. Self-loops are always rejected because both endpoints share a root;
parallel edges are harmless because the cheaper one is considered first and the
second becomes redundant.

## Code in Four Languages

All four snippets read `n m source` followed by `m` triples `u v w` describing an
undirected weighted graph with vertices `0..n-1` and non-negative integer weights
`w`. They print two lines: `dist:` followed by `n` shortest distances from `source`
(with `-1` for unreachable), then `mst: <cost>` or `mst: disconnected`.

- **C++20** (`solution.cpp`): adjacency rows of `std::pair<int, std::int64_t>`,
  `std::priority_queue` over `(distance, vertex)` with `std::greater`, a `DisjointSet`
  helper, and `std::int64_t` weight sums with `INF = max / 4`.
- **C17** (`solution.c`): a two-pass `AdjEdge` adjacency representation, an
  array-backed binary min-heap comparing `(distance, vertex)` pairs, `qsort` for
  edges and rows, `int64_t` distances with `INF = INT64_MAX / 4`, and full cleanup
  on every exit path.
- **Python 3.12+** (`solution.py`): adjacency lists of `(neighbor, weight)` tuples,
  `heapq` with lazy entries, sorted edge tuples, and a typed `DisjointSet` class
  with iterative path compression.
- **Java** (`Solution.java`): a single `public class Solution` with `int[][]`
  neighbor arrays plus `long[][]` weight arrays, a `PriorityQueue<long[]>` ordered
  by distance then vertex, and static Union-Find helpers.

The Dijkstra relaxation core matches across languages. C++20:

```cpp
while (!pq.empty()) {
    State top = pq.top();
    pq.pop();
    std::int64_t d = top.first;
    int u = top.second;
    if (d != dist[static_cast<std::size_t>(u)]) {
        continue;
    }
    for (const auto& entry : adj[static_cast<std::size_t>(u)]) {
        int v = entry.first;
        std::int64_t w = entry.second;
        std::int64_t nd = d + w;
        if (nd < dist[static_cast<std::size_t>(v)]) {
            dist[static_cast<std::size_t>(v)] = nd;
            pq.push({nd, v});
        }
    }
}
```

C17:

```c
while (heap_size > 0) {
    int64_t d = 0;
    int u = 0;
    heap_pop(hdist, hnode, &heap_size, &d, &u);
    if (d != dist[u]) {
        continue;
    }
    for (int k = 0; k < deg[u]; ++k) {
        int v = adj[u][k].to;
        int64_t w = adj[u][k].weight;
        int64_t nd = d + w;
        if (nd < dist[v]) {
            dist[v] = nd;
            heap_push(hdist, hnode, &heap_size, nd, v);
        }
    }
}
```

Python 3.12+:

```python
while heap:
    d, u = heapq.heappop(heap)
    if d != dist[u]:
        continue
    for v, w in adj[u]:
        nd = d + w
        if nd < dist[v]:
            dist[v] = nd
            heapq.heappush(heap, (nd, v))
```

Java:

```java
while (!heap.isEmpty()) {
    long[] top = heap.poll();
    long d = top[0];
    int u = (int) top[1];
    if (d != dist[u]) {
        continue;
    }
    for (int k = 0; k < adjTo[u].length; k++) {
        int v = adjTo[u][k];
        long nd = d + adjW[u][k];
        if (nd < dist[v]) {
            dist[v] = nd;
            heap.add(new long[] {nd, v});
        }
    }
}
```

## Dry Run: Five Vertices, Six Weighted Edges

Use the visualizer graph: source `0`, edges `(0, 1, 4)`, `(0, 2, 1)`,
`(2, 1, 2)`, `(1, 3, 5)`, `(2, 3, 8)`, `(3, 4, 3)`.

**Dijkstra from 0.**

1. Initialize `dist = [0, inf, inf, inf, inf]`, heap `[(0, 0)]`.
2. Pop `(0, 0)`, settle `0`. Relax `0-1`: `dist[1] = 4`, push `(4, 1)`. Relax
   `0-2`: `dist[2] = 1`, push `(1, 2)`. Heap: `[(1, 2), (4, 1)]`.
3. Pop `(1, 2)`, settle `2`. Edge `2-0` gives `1 + 1 = 2`, not better than
   `dist[0] = 0`. Edge `2-1` gives `1 + 2 = 3 < 4`, so `dist[1] = 3`, push
   `(3, 1)`. Edge `2-3` gives `1 + 8 = 9`, so `dist[3] = 9`, push `(9, 3)`.
   Heap: `[(3, 1), (4, 1), (9, 3)]`.
4. Pop `(3, 1)`, settle `1`. Edge `1-0` gives `7` (worse), `1-2` gives `5`
   (worse), `1-3` gives `3 + 5 = 8 < 9`, so `dist[3] = 8`, push `(8, 3)`. Heap:
   `[(4, 1), (8, 3), (9, 3)]`.
5. Pop `(4, 1)`: `4 != dist[1] = 3`, stale entry skipped. Heap:
   `[(8, 3), (9, 3)]`.
6. Pop `(8, 3)`, settle `3`. Edge `3-1` gives `13` (worse), `3-2` gives `16`
   (worse), `3-4` gives `8 + 3 = 11`, so `dist[4] = 11`, push `(11, 4)`.
7. Pop `(9, 3)`: `9 != dist[3] = 8`, stale entry skipped.
8. Pop `(11, 4)`, settle `4`. Edge `4-3` gives `14` (worse). Heap empty.

Final distances `dist:` line is `0 3 1 8 11`.

**Kruskal MST.**

1. Sort edges: weight 1 `0-2`, weight 2 `2-1`, weight 3 `3-4`, weight 4 `0-1`,
   weight 5 `1-3`, weight 8 `2-3`.
2. Accept `0-2` (cost 1), accept `2-1` (cost 3), accept `3-4` (cost 6).
3. `0-1` weight 4 joins vertices already connected through `0-2-1`; skip.
4. Accept `1-3` weight 5 (cost 11). Now `4 = n - 1` edges accepted; stop.
5. The MST cost is `11`, so the full output is:

```text
dist: 0 3 1 8 11
mst: 11
```

If the graph were disconnected, for example `n = 4` with only `0-1` weight 5 and
`2-3` weight 1, Dijkstra would print `dist: 0 5 -1 -1` from source 0 and Kruskal
would accept two edges (`< 3 = n - 1`) and print `mst: disconnected`.

## Proof: Dijkstra Settling and Kruskal Cut Safety

:::proof title="Non-negative weights make settled distances final; cut-safe edges build an MST"
Claim 1 (Dijkstra correctness for non-negative weights): when the algorithm pops a
non-stale entry `(d, u)` and settles `u`, `d` equals the true shortest-path distance
from the source to `u`, and every vertex unreached at termination is unreachable.

Invariant: after each settlement, for every vertex `v`, `dist[v]` is the length of
some path from the source to `v` (or infinity), and for every unsettled vertex the
initial segment of any shortest path that lies in the settled set plus one crossing
edge is represented by some tentative distance or heap entry. The key property is
that unsettled tentative distances are never smaller than the distance just popped:
the heap extracts a minimum, and when `u` is settled its outgoing edges only relax
to values `d + w >= d` because `w >= 0`. Suppose for contradiction that some vertex
`u` is settled with distance `d` greater than its true shortest distance `d*`. Let
`y` be the first unsettled vertex along a true shortest path from the source to `u`
at the moment `u` is popped; its predecessor `x` on that path is settled. By the
relaxation performed when `x` was settled, `dist[y] <= d*` (the path prefix length
to `y`, which is at most `d*`), and since `y` is unsettled and `u` was the minimum
heap pop, `d <= dist[y] <= d* < d`, a contradiction. Thus settled distances are
exact. Any vertex with a finite true distance would have been discovered by relaxing
the edges of its path's settled prefixes and eventually popped, so finite-distance
vertices are settled and the rest are truly unreachable.

Claim 2 (non-negativity is necessary): with a negative edge, a settled vertex can
later be improved. Example: directed edges `0 -> 1` weight 1, `0 -> 2` weight 2,
and `2 -> 1` weight -3. Dijkstra settles vertex `1` at distance 1 first, then
settles vertex `2` at distance 2; relaxing `2 -> 1` finds the path `0 -> 2 -> 1`
of total `-1`, which is shorter than the already-settled distance 1 for vertex `1`.
Thus the earlier answer for vertex `1` was wrong. This is why the input contract
restricts weights to non-negative values.

Claim 3 (Kruskal correctness via the cut property): for any cut `(S, V \ S)`, a
minimum-weight edge crossing the cut is safe: there exists an MST containing it.
Proof: take an MST `T`. If it already contains the edge, done. Otherwise adding the
edge to `T` creates a cycle; removing any edge of that cycle crossing the cut and
not equal to the added edge yields a spanning tree with no larger total weight,
because the added edge is minimum across the cut. Hence some MST uses the safe edge.
Kruskal processes edges in nondecreasing weight order; whenever it accepts an edge,
the two endpoints lie in different components of the already-accepted forest, so
the edge is a minimum-weight edge crossing the cut between one component and the
rest (all lighter edges were already processed and either accepted or inside a
component). By the cut property the accepted edge extends to some MST, and the
Union-Find invariant ensures accepted edges never form a cycle. After scanning all
edges, if `n - 1` edges were accepted the forest is a spanning tree and by repeated
safe extensions its weight equals the optimum; if fewer than `n - 1` were accepted
the graph is disconnected and no spanning tree exists. For `n = 1` the empty tree
has cost 0.
:::

## Edge Cases and Common Mistakes

:::callout title="Weighted graph pitfalls"
- **Negative weights in Dijkstra.** The settled-once invariant relies on
  `weight >= 0`. Our contract documents non-negative weights only; if negative edges
  are possible (and no negative cycles), use Bellman-Ford `O(nm)` or reweighting.
- **Forgetting to skip stale heap entries.** Checking only popped node without
  comparing `d != dist[u]` re-relaxes edges with an outdated distance, which can
  overwrite a shorter distance with a worse value or waste work. Always test
  `d != dist[u]` before scanning neighbors.
- **Unreachable vertices.** Leave unreached distances at the sentinel `INF` and
  print `-1`. Using a fixed small sentinel such as `10^9` fails when real path
  weights exceed it; use `INT64_MAX / 4` in fixed-width languages and a large Python
  integer.
- **Overflow when adding weights.** Guard against `INF + weight` by only relaxing
  from popped finite values (as the snippets do), and use 64-bit sums; a path of
  `n` edges of weight `10^9` already exceeds 32-bit signed range for modest `n`.
- **Disconnected MST.** Kruskal must count accepted edges and compare with `n - 1`.
  A disconnected graph still has a minimum spanning forest, but not a spanning tree;
  the snippet prints `mst: disconnected`. The singleton graph `n = 1, m = 0` has
  MST cost `0`.
- **Self-loops and parallel edges.** Dijkstra can ignore self-loops because they
  never improve a non-negative distance; Kruskal's Union-Find rejects self-loops
  automatically and handles parallel edges by accepting the cheapest and rejecting
  the rest. Keep them in the input model; do not assume they are absent.
- **Undirected storage.** Every undirected edge must be inserted in both adjacency
  rows and counted once for Kruskal. Storing only one direction makes distances
  asymmetric and can disconnect the MST.
- **Deterministic tie-breaking.** Heap entries compare `(distance, vertex)` so equal
  distances pop in ascending vertex order in all four languages; Kruskal sorts ties
  by normalized endpoints and input index. MST cost is unique regardless, but
  deterministic edge order keeps traces and debugging reproducible.
- **Wrong output shape.** Print `dist:` followed by exactly `n` integers, then
  `mst: ` with either the numeric cost or `disconnected`, and end every line with a
  newline. Missing the unreachable `-1` entries or adding trailing spaces fails
  exact-byte tests.
:::

:::advanced
## Lazy Heap Versus Indexed Heap

Dijkstra's priority queue can be implemented in two common ways, and the choice
changes the memory profile and the constants without changing correctness.

**Lazy heap (used in this chapter's snippets).** Push a new `(distance, vertex)`
pair every time a relaxation improves `dist[v]`; never delete or update old entries.
When popping, check `d != dist[u]` and skip stale pairs. This is simple, uses the
standard library heap in every language with zero custom code, and needs no map
from vertex to heap index. Complexity: at most one push per successful relaxation,
and there are at most `m` directed adjacency entries scanned when sources are
settled, so the heap holds at most `O(m)` entries; total time is `O(m log m)` (often
written `O((n + m) log n)` when `m` is comparable to `n`) and extra space is
`O(m)`. On dense graphs the heap can hold many stale duplicates, and on graphs
where a vertex's distance improves `k` times it occupies `k` slots. The stale-entry
handling is visible in the trace's 21 steps, where two stale pops are discarded.

**Indexed binary heap with decrease-key.** Store each vertex exactly once in an
array-backed binary heap and keep an auxiliary `position[vertex]` array recording
its current heap slot (or `-1` when settled/not in heap). On a successful
relaxation, if the vertex is already in the heap, overwrite its key and sift it up
(`decrease-key`); otherwise insert it. On extract-min, swap the root with the last
element, shrink, and sift the new root down, updating `position` for every move.
Complexity: each vertex enters and leaves the heap at most once, so heap space is
`O(n)`; each edge performs at most one `decrease-key` or insert at `O(log n)`, and
`n` extract-mins at `O(log n)`, totaling `O((n + m) log n)` time. This removes stale
duplicates, lowers peak memory to `O(n)` for the queue, and is valuable on very
dense graphs or when memory is tight. The cost is implementation complexity: every
sift step must maintain `position`, and a mistake corrupts both the key lookup and
the heap order.

**Which to choose?** For contests and typical sparse graphs, the lazy heap is
shorter, less bug-prone, and fast enough; its extra `O(m)` memory is rarely a
problem except on graphs with millions of decreasing-distance updates. When you
need predictable `O(n)` queue memory or repeatedly run Dijkstra inside a tight loop,
an indexed heap pays off. Asymptotically, a Fibonacci heap can achieve `O(m + n
log n)` with amortized `O(1)` decrease-key, but its constants and pointer overhead
make it impractical compared to either binary heap in almost all real code. Dense
graphs are better served by the `O(n^2 + m)` array-scan Dijkstra without any heap,
or by index-based heaps when sparse-to-medium. Prim's MST algorithm uses exactly the
same priority-queue trade-off on key[vertex] = cheapest edge connecting the vertex
to the growing tree; Kruskal avoids the question by sorting edges once and using
Union-Find.
:::

## Practice

Open the **Sheet** tab and filter for shortest path, minimum spanning tree, and
priority queue problems. These exercises build directly on the two algorithms.

- Reimplement Dijkstra and Kruskal in all four languages and verify all eight cases
  in `tests.json`, including the disconnected graph, the zero-weight parallel-edge
  graph, the self-loop case, and the 64-bit weight sum case.
- Replace the lazy heap with an indexed binary heap using a `position` array and
  decrease-key. Run both versions on a random graph with `n = 5,000, m = 20,000`
  and compare heap operations, stale pops, and peak heap size.
- Implement Prim's algorithm with the same lazy heap and verify it produces the same
  MST cost as Kruskal on random connected graphs. Explain why Prim's key array is
  analogous to Dijkstra's distance array.
- Extend the output to print one actual shortest path to the farthest reachable
  vertex using a parent array updated during relaxation. Discuss why the parent of a
  vertex can change before it is settled, and why the final parent pointers still
  form a shortest-path tree.
- Add a negative-cycle detector using Bellman-Ford on a directed version of the
  input and explain why Dijkstra alone cannot distinguish a missing path from a
  path improved by a negative cycle. Then take the three-vertex counterexample from
  Claim 2 (`0 -> 1` weight 1, `0 -> 2` weight 2, `2 -> 1` weight -3) and step
  through Dijkstra by hand to see how vertex `1` is settled at 1 before the `-1`
  path through vertex `2` is discovered.
