---
title: Topological Sort
volume: graphs
slug: graphs/topological-sort
summary: Order directed acyclic graphs with Kahn's queue or postorder DFS.
est_minutes: 18
advanced: false
---

## Why Topological Sort Matters

A directed edge often expresses a prerequisite: course B requires course A, task C
depends on output from task B, module D imports module A. If those dependencies
contain no directed cycle, they can be arranged in a line so every arrow points
forward. Such a line is a topological order, and producing one is the first step in
build systems, package managers, spreadsheet recalculation, and course-planner
features.

The definition is simple: a permutation of all `n` vertices where for every
directed edge `u -> v`, `u` appears before `v`. A graph can have many topological
orders when unrelated vertices have no edges between them, so this chapter fixes a
deterministic output rule: always emit the smallest-numbered vertex whose
prerequisites are already satisfied. That produces the lexicographically smallest
topological order, which is easy to compare across implementations.

Cycles destroy the possibility of an ordering. If `A` must precede `B`, `B` must
precede `C`, and `C` must precede `A`, no first vertex exists. The snippet therefore
also acts as a cycle detector: if the process cannot emit all vertices, it prints
exactly `cycle`.

## Visual: Kahn's Algorithm With a Min-Heap

:::visualizer kind=graph title="Repeatedly emitting the smallest ready vertex"
:::

The visualizer runs Kahn's algorithm on a seven-vertex directed acyclic graph with
edges `0 -> 1`, `0 -> 2`, `1 -> 3`, `1 -> 4`, `2 -> 4`, `3 -> 5`, `4 -> 5`, and
`5 -> 6`, across 17 steps. Directed edges are drawn as arrows in the edge list, and
the `distances` column in each step is repurposed to display the current indegree of
every vertex: it starts at `[0, 1, 1, 1, 2, 2, 1]` and ends at all zeros.

The `frontier` shows the min-heap of vertices whose indegree has reached zero.
Initially only vertex `0` is ready, so the first pop emits `0` and relaxes its two
outgoing edges. Relaxing `0 -> 1` lowers vertex `1`'s indegree from 1 to 0 and
pushes it into the frontier; relaxing `0 -> 2` does the same for vertex `2`. The
frontier now contains `{1, 2}` and the smallest is popped next. Every active edge
step shows the old indegree, the new indegree, and whether the target became ready.
The visited set grows in emission order, and the final step reports the order
`0 1 2 3 4 5 6`.

Watch the shared dependency on vertex `4`: edges `1 -> 4` and `2 -> 4` must both be
relaxed before `4`'s indegree drops from 2 to 0. The algorithm does not guess; it
counts precisely how many incoming constraints remain. The same mechanism detects
cycles: a cycle keeps every vertex on the cycle at indegree at least 1 forever, so
the frontier eventually empties early.

## Brute Force: Try Permutations Until One Fits

A direct check tries every permutation of vertices and verifies that every directed
edge points forward.

```text
for each permutation order of 0 .. n-1:
    position[vertex] = index in order
    valid = true
    for each edge (u, v):
        if position[u] > position[v]:
            valid = false
            break
    if valid:
        return order
return "cycle"
```

This is correct by definition and can even find the lexicographically smallest order
by generating permutations in lexicographic order. Its cost is `n!` permutations
times `O(m)` validation, which is hopeless beyond `n = 10`. The brute force also
gives no insight into how to detect cycles or how to maintain readiness
incrementally; it simply searches blindly for an order that works.

## Bottleneck: Rescanning All Edges After Every Choice

A less extreme naive method repeatedly scans for "a vertex with no unplaced
predecessors" by checking all edges each time. Finding one candidate takes `O(n +
m)` work, and doing that `n` times gives `O(n(n + m))` time, which is quadratic on
sparse graphs. The wasted work is recomputing the same indegree information after
placing a single vertex.

The key observation is that placing vertex `u` only changes the status of vertices
directly reachable from `u`: their count of unplaced prerequisites drops by one per
incoming edge from `u`. Everything else is unchanged. If we maintain an indegree
array from the start and decrement only the outgoing neighbors of the popped vertex,
each edge is relaxed exactly once across the entire run. A vertex becomes available
when its counter reaches zero, so we only need a data structure for vertices
currently at zero. A queue gives `O(n + m)` time and some topological order; a
min-heap gives the same time plus an extra `O(log n)` factor on insertions and
removals, and yields the lexicographically smallest order.

Why not use a plain sorted list for the ready set? Removing the minimum from a
sorted array costs `O(n)` per removal, reintroducing quadratic behavior. A binary
heap keeps push and pop at `O(log n)` with tiny constants, and in C++ the standard
priority queue with greater ordering is exactly this structure.

## Optimal: Kahn's Algorithm With a Min-Heap

Compute indegrees for every vertex. Put all indegree-zero vertices into a min-heap.
Repeatedly pop the smallest vertex `u`, append it to the order, and for each
outgoing edge `u -> v`, decrement `indegree[v]`; if it becomes zero, push `v` onto
the heap. After the heap empties, if the emitted count is `n` the order is valid;
otherwise a cycle remains and the program prints `cycle`.

```text
indegree = [0] * n
for (u, v) in edges:
    indegree[v] += 1
ready = min-heap of all i with indegree[i] == 0
order = []
while ready not empty:
    u = pop smallest
    order.append(u)
    for v in outgoing neighbors of u:
        indegree[v] -= 1
        if indegree[v] == 0:
            push v
if len(order) != n:
    print "cycle"
else:
    print order
```

Sorting outgoing adjacency rows is not required for correctness of the order
because the heap controls which ready vertex is emitted next, but sorting keeps
edge-relaxation traces and any secondary output deterministic. Total time is
`O(n + m + n log n)` = `O((n + m) log n)` in the worst case with heap operations,
and `O(n + m)` space for adjacency lists, indegree counters, heap, and output.
Using a plain queue instead of a heap gives linear `O(n + m)` time but an arbitrary
order determined by input edge order.

The alternative classic formulation is DFS postorder: run DFS on every unvisited
vertex, append a vertex to a list after all outgoing neighbors finish, then reverse
the list. A directed graph has a cycle exactly when DFS finds a back edge to a vertex
still on the recursion stack. That version uses `O(n + m)` time without a heap and
can be easier to combine with other DFS work, but it needs explicit color states
(white, gray, black) or a stack frame for cycle detection and does not
automatically produce the lexicographically smallest order unless you process
neighbors in a carefully controlled order.

## Code in Four Languages

All four snippets read `n m` followed by `m` directed pairs `u v` meaning an edge
`u -> v`, with vertices numbered `0..n-1`. If the graph is acyclic they print the
lexicographically smallest topological order as space-separated integers on one
line. If any directed cycle exists (including a self-loop), they print the single
line `cycle`.

- **C++20** (`solution.cpp`): adjacency rows in
  `std::vector<std::vector<std::size_t>>`, `std::int64_t` indegrees, and a
  `std::priority_queue` with `std::greater<std::size_t>` for the min-heap.
- **C17** (`solution.c`): adjacency built with the familiar two-pass degree/fill
  pattern, sorted rows, and an explicit array-backed binary min-heap with
  `heap_push` and `heap_pop` helpers. All buffers are freed at the end.
- **Python 3.12+** (`solution.py`): adjacency lists and indegree list built from raw
  stdin tokens, with `heapq` for the ready heap.
- **Java** (`Solution.java`): edge arrays, exactly sized `int[][] adj`, and
  `PriorityQueue<Integer>` as the min-heap.

The relaxation loop is the heart of the algorithm. C++20:

```cpp
while (!ready.empty()) {
    std::size_t u = ready.top();
    ready.pop();
    order.push_back(u);
    for (std::size_t v : adj[u]) {
        indegree[v] -= 1;
        if (indegree[v] == 0) {
            ready.push(v);
        }
    }
}
```

C17:

```c
while (heap_size > 0) {
    int u = heap_pop(heap, &heap_size);
    order[count++] = u;
    for (size_t k = 0; k < outdeg[(size_t)u]; ++k) {
        int v = adj[(size_t)u][k];
        indegree[(size_t)v]--;
        if (indegree[(size_t)v] == 0) {
            heap_push(heap, &heap_size, v);
        }
    }
}
```

Python 3.12+:

```python
while ready:
    u = heapq.heappop(ready)
    order.append(u)
    for v in adj[u]:
        indegree[v] -= 1
        if indegree[v] == 0:
            heapq.heappush(ready, v)
```

Java:

```java
while (!ready.isEmpty()) {
    int u = ready.poll();
    order[count++] = u;
    for (int v : adj[u]) {
        indegree[v]--;
        if (indegree[v] == 0) {
            ready.add(v);
        }
    }
}
```

## Dry Run: Seven Vertices, Eight Directed Edges

Use the visualizer graph with `n = 7` and edges `0 -> 1`, `0 -> 2`, `1 -> 3`,
`1 -> 4`, `2 -> 4`, `3 -> 5`, `4 -> 5`, `5 -> 6`.

Initial indegrees: vertex `0` has 0; vertex `1` has 1 (from 0); vertex `2` has 1
(from 0); vertex `3` has 1 (from 1); vertex `4` has 2 (from 1 and 2); vertex `5`
has 2 (from 3 and 4); vertex `6` has 1 (from 5). The ready heap contains `[0]`.

1. **Pop 0.** Order `[0]`. Relax `0 -> 1`: indegree 1 becomes 0, push 1. Relax
   `0 -> 2`: indegree 1 becomes 0, push 2. Heap `[1, 2]`.
2. **Pop 1.** Order `[0, 1]`. Relax `1 -> 3`: indegree 1 becomes 0, push 3.
   Relax `1 -> 4`: indegree 2 becomes 1, not ready. Heap `[2, 3]`.
3. **Pop 2.** Order `[0, 1, 2]`. Relax `2 -> 4`: indegree 1 becomes 0, push 4.
   Heap `[3, 4]`.
4. **Pop 3.** Order `[0, 1, 2, 3]`. Relax `3 -> 5`: indegree 2 becomes 1, not
   ready. Heap `[4]`.
5. **Pop 4.** Order `[0, 1, 2, 3, 4]`. Relax `4 -> 5`: indegree 1 becomes 0, push
   5. Heap `[5]`.
6. **Pop 5.** Order `[0, 1, 2, 3, 4, 5]`. Relax `5 -> 6`: indegree 1 becomes 0,
   push 6. Heap `[6]`.
7. **Pop 6.** Order `[0, 1, 2, 3, 4, 5, 6]`. No outgoing edges. Heap empty.

All seven vertices were emitted, so the graph is acyclic and the program prints:

```text
0 1 2 3 4 5 6
```

For a cyclic input such as `n = 3` with edges `0 -> 1`, `1 -> 2`, `2 -> 0`,
every indegree starts at 1, the heap is empty immediately, zero vertices are
emitted, and the output is `cycle`.

## Proof: Kahn's Output Is a Valid Order, and Failure Implies a Cycle

:::proof title="Kahn's algorithm succeeds exactly on DAGs and emits a valid order"
Claim 1 (validity on success): if the algorithm emits all `n` vertices, the emitted
order is topological. Consider any edge `u -> v`. Vertex `v` cannot be emitted
before `u`, because `indegree[v]` counts `u -> v` among its incoming edges and starts
at least 1. It only reaches 0 when all incoming edges, including `u -> v`, have been
relaxed; relaxation of `u -> v` occurs only after `u` is popped. Hence `u` appears
earlier than `v` in the output order.

Claim 2 (never stalls on a DAG): if a directed graph is acyclic and has at least
one remaining vertex, some remaining vertex has remaining indegree 0. Suppose not:
every remaining vertex has at least one incoming edge from another remaining vertex.
Starting from any remaining vertex and repeatedly following an incoming edge stays
within the finite remaining set, so some vertex repeats, forming a directed cycle.
That contradicts acyclicity. Therefore, whenever vertices remain in a DAG, the
ready heap is nonempty and the algorithm emits another vertex. By induction on the
number of emitted vertices, all `n` vertices are emitted, and combined with Claim 1
the output is a valid topological order.

Claim 3 (detecting cycles): if the algorithm emits fewer than `n` vertices, the
remaining vertices form a nonempty set in which every vertex has remaining indegree
at least 1; the same walk following incoming edges produces a directed cycle.
Conversely, if a directed cycle exists, each vertex on it has an incoming edge from
the previous cycle vertex, so no cycle vertex can ever have indegree 0; the
algorithm cannot emit all vertices and prints `cycle`. Thus the check `count != n`
is both sound and complete for cycle detection.

Claim 4 (lexicographically smallest): at each position, any valid topological
order of the remaining graph must choose a vertex whose remaining indegree is 0.
Choosing the smallest such vertex places the smallest possible integer at the
current position, and the prefix decisions remain feasible because removing a
source from a DAG leaves a DAG. Inducting over positions shows the emitted order is
lexicographically smallest among all topological orders. Self-loops and parallel
edges are handled by the same counting: a self-loop keeps its vertex's indegree
positive forever, and parallel edges each decrement once, so the target becomes
ready only after the last copy is relaxed.
:::

## Edge Cases and Common Mistakes

:::callout title="Topological sort pitfalls"
- **Forgetting cycle detection.** A graph with a cycle is not sortable; printing
  the partial order after the heap empties is wrong. Check `len(order) == n` and
  print `cycle` otherwise.
- **Self-loops.** `u -> u` increments `u`'s indegree and is relaxed only when `u`
  is popped, which can never happen. Self-loops always produce `cycle`.
- **Parallel edges.** Counting indegree per edge and decrementing per edge works
  even with duplicates, because the counter reaches zero exactly once. Do not
  deduplicate only one side of the count.
- **Heap versus queue.** A plain queue still produces a valid order but its output
  depends on adjacency order and language container behavior. Use a min-heap for
  the deterministic lexicographically smallest order used by the tests.
- **Disconnected DAGs.** Multiple components are fine: every component's sources
  enter the initial heap, and the min-heap interleaves them by vertex number. The
  disconnected fork test `0 3`, `1 3`, `2 4` produces `0 1 2 3 4`.
- **Directed versus undirected input.** Kahn's algorithm assumes directed edges.
  Feeding an undirected graph as two directed edges creates 2-cycles and prints
  `cycle`; decide the graph type before parsing.
- **Wrong priority queue comparator in C++.** `std::priority_queue` is a max-heap by
  default. Pass `std::greater<...>` explicitly for the smallest-first behavior.
- **Integer width.** Indegree values fit in `int` for reasonable graphs, but using
  `int64_t` in C++ and signed counters in C avoids underflow surprises if you
  accidentally process an edge twice.
:::

## Practice

Open the **Sheet** tab and filter for topological sort, course schedule, and
dependency ordering problems.

- Reimplement Kahn's algorithm in all four languages and verify all eight cases in
  `tests.json`, including the parallel-edge case and both cycle cases.
- Implement the DFS postorder variant with three-color cycle detection and compare
  its output with Kahn's on a disconnected DAG. Explain why the orders may differ
  unless neighbors are processed in a controlled order.
- Modify the algorithm to report one concrete cycle when it detects failure, for
  example by keeping parent pointers from the last relaxation pass and walking back
  from a remaining vertex with positive indegree.
- Solve the "minimum height / course ordering" variant where you must choose
  between multiple valid orders and optimize a secondary criterion. Show why the
  greedy min-heap answer is no longer sufficient when the secondary objective is
  nontrivial.
- Given a DAG whose edges carry durations, compute earliest completion times by
  processing vertices in topological order and relaxing edges like shortest paths on
  a DAG. Discuss why this runs in linear time even with arbitrary nonnegative
  weights.
