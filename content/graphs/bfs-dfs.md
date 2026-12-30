---
title: BFS & DFS
volume: graphs
slug: graphs/bfs-dfs
summary: Explore reachable vertices in breadth or depth order with visit tracking.
est_minutes: 16
advanced: false
---

## Why BFS and DFS Matter

Almost every graph task starts by exploring a component: which vertices can you
reach, in what order, and how far away are they? Breadth-first search (BFS) and
depth-first search (DFS) are the two systematic ways to visit reachable vertices
without getting lost in cycles. BFS expands in rings around a source and therefore
finds shortest paths measured in edge count. DFS commits to a branch until it dead
ends before backtracking, which makes it the natural skeleton for connectivity
checks, cycle detection, topological ordering, and backtracking search.

Both algorithms look deceptively similar. The difference is the data structure that
holds discovered-but-unexplored vertices: a queue for BFS (first in, first out) and
a stack for DFS (last in, first out). The other essential ingredient is visit
tracking. Without a visited marker, a graph with a cycle sends either algorithm
around the cycle forever.

This chapter uses an undirected graph with vertices `0..n-1`, possible parallel
edges, self-loops, and disconnected components. Neighbor lists are sorted so that
both traversals have a deterministic order. The snippets read one graph and one
source vertex, then print the BFS order, the DFS preorder, and shortest unweighted
distances from the source. Unreachable vertices print distance `-1`.

## Visual: BFS Rings From a Source

:::visualizer kind=graph title="Breadth-first search from vertex 0"
:::

The visualizer runs BFS from source `0` on a six-vertex graph with edges `(0, 1)`,
`(0, 2)`, `(1, 3)`, `(2, 3)`, `(2, 4)`, `(3, 5)`, and `(4, 5)` across 22 steps.
The source starts visited with distance `0` and sits alone in the frontier queue.
Each step either dequeues a vertex (active node), inspects an edge to a neighbor
(active edge), or discovers a new vertex. The visited vertices grow in complete
rings: `0` at distance `0`, then `1` and `2` at distance `1`, then `3` and `4` at
distance `2`, then `5` at distance `3`. The `distances` column updates only when a
neighbor is first discovered.

The edge steps show two kinds of decisions. When the active edge leads to an
unvisited vertex, the step marks it visited, records its distance one more than the
current vertex's distance, and appends it to the queue. When the edge leads to a
vertex already in the visited set, the step skips it; the triangle `0-1-2-3` and the
shared neighbors of `3` and `4` produce several such skips. Because vertices are
processed in the order they were enqueued, all distance-`k` vertices finish before
any distance-`k+1` vertex is dequeued. That is the invariant that makes the recorded
distances exact shortest-path lengths.

## Brute Force: Walk Without a Plan

A naive explorer could try every sequence of adjacent vertices of length at most
`n - 1` looking for paths, or run DFS without a visited set and hope the graph is a
tree. For a graph with a cycle, such a recursion never terminates:

```text
explore(u):
    for v in neighbors(u):
        explore(v)
```

On the triangle `0-1-2-0`, `explore(0)` calls `explore(1)` calls `explore(2)` calls
`explore(0)` forever. Adding a depth cutoff avoids the infinite loop but explores
exponentially many walks; on a graph with `m` edges there can be exponentially many
distinct paths between two vertices. Even for reachability alone, blindly retrying
paths can revisit the same vertex far more often than necessary.

BFS without deduplication has the same trouble: the queue receives every path
prefix, so its size and the work explode with the number of walks rather than the
number of vertices and edges. A vertex can be enqueued once per path that reaches
it. On a dense graph this is catastrophic.

## Bottleneck: Repeated Exploration of the Same Vertex

The bottleneck in both brute approaches is processing a vertex more than once. Once
a vertex is discovered, every later edge that reaches it carries no new reachability
information for BFS; for DFS it also cannot lead to an unvisited part of its
component, because the first visit already explores everything reachable from it.

The fix is a boolean visited array. For BFS, mark a vertex visited at the moment it
is enqueued (not when dequeued), so each vertex enters the queue at most once. For
DFS, mark at discovery as well; the exploration tree then contains each reachable
vertex exactly once. Each adjacency entry is inspected once when its endpoint is
processed, so both traversals spend `O(n + m)` time on a graph stored as adjacency
lists.

There is a subtlety with DFS ordering. The snippets need deterministic output that
matches recursive DFS with neighbors in ascending order. A naive iterative DFS that
pushes all neighbors of `u` in reverse order and marks them visited immediately can
produce a different preorder when a sibling already sits on the stack. The version
used here keeps an explicit frame stack with a per-vertex next-neighbor index,
which reproduces the recursive preorder exactly while using `O(n)` stack space.

## Optimal: Queue for BFS, Frame Stack for DFS

Both traversals share the sorted adjacency lists built in the previous chapter.
BFS:

```text
queue = [source]
visited[source] = true
dist[source] = 0
while queue not empty:
    u = pop front
    append u to bfs_order
    for v in sorted neighbors of u:
        if not visited[v]:
            visited[v] = true
            dist[v] = dist[u] + 1
            push back v
```

DFS with an explicit frame stack that mirrors recursion:

```text
visited[source] = true
stack = [source]
next_idx = zeros
append source to dfs_order
while stack not empty:
    u = top of stack
    advance next_idx[u] until an unvisited neighbor v or end of row
    if v found:
        next_idx[u] += 1
        visited[v] = true
        push v
        append v to dfs_order
    else:
        pop stack
```

BFS visits every reachable vertex once and scans each reachable adjacency entry
once, giving `O(n + m)` time and `O(n)` extra memory for the queue, visited flags,
and distances. DFS scans each reachable entry once and uses `O(n)` memory for the
stack, visited flags, and next-neighbor cursors. The explicit stack avoids call
stack overflow on long path graphs, which is a real risk for recursive DFS in C,
C++, and Java on inputs with hundreds of thousands of vertices.

The distance array is meaningful only for BFS. Initializing every entry to `-1`
lets the output distinguish unreachable vertices (`-1`) from the source (`0`)
without a separate connectedness check.

## Code in Four Languages

All four snippets read `n m source` followed by `m` pairs `u v` describing an
undirected graph with vertices `0..n-1`. They print three lines:

- `bfs:` followed by reachable vertices in BFS discovery order,
- `dfs:` followed by reachable vertices in DFS preorder, neighbors ascending,
- `dist:` followed by `n` integers, BFS shortest edge distances with `-1` for
  unreachable vertices.

- **C++20** (`solution.cpp`): adjacency lists in `std::vector<std::vector<int>>`,
  a vector-backed queue with a head index, and a frame stack with a `next_idx`
  vector for DFS. `std::int64_t` distances.
- **C17** (`solution.c`): the two-pass adjacency build from the representation
  chapter, then heap-allocated BFS/DFS work arrays. Cleanup runs on both the success
  path and the allocation-failure label so no allocation leaks.
- **Python 3.12+** (`solution.py`): typed lists for adjacency, BFS queue with a
  head index, and a frame stack with per-vertex cursor list.
- **Java** (`Solution.java`): a single `public class Solution` using edge arrays,
  `int[][]` adjacency rows sorted with `Arrays.sort`, and flat work arrays.

BFS neighbor handling in each language is the same:

C++20:

```cpp
while (head < queue.size()) {
    int u = queue[head++];
    bfs_order.push_back(u);
    for (int v : adj[static_cast<std::size_t>(u)]) {
        if (!bfs_seen[static_cast<std::size_t>(v)]) {
            bfs_seen[static_cast<std::size_t>(v)] = 1;
            dist[static_cast<std::size_t>(v)] = dist[static_cast<std::size_t>(u)] + 1;
            queue.push_back(v);
        }
    }
}
```

C17:

```c
while (q_head < q_tail) {
    int u = queue[q_head++];
    bfs_order[bfs_count++] = u;
    for (size_t k = 0; k < deg[(size_t)u]; ++k) {
        int v = adj[(size_t)u][k];
        if (!bfs_seen[(size_t)v]) {
            bfs_seen[(size_t)v] = 1;
            dist[(size_t)v] = dist[(size_t)u] + 1;
            queue[q_tail++] = v;
        }
    }
}
```

Python 3.12+:

```python
while head < len(queue):
    u = queue[head]
    head += 1
    bfs_order.append(u)
    for v in adj[u]:
        if not bfs_seen[v]:
            bfs_seen[v] = True
            dist[v] = dist[u] + 1
            queue.append(v)
```

Java:

```java
while (qHead < qTail) {
    int u = queue[qHead++];
    bfsOrder[bfsCount++] = u;
    for (int v : adj[u]) {
        if (!bfsSeen[v]) {
            bfsSeen[v] = true;
            dist[v] = dist[u] + 1;
            queue[qTail++] = v;
        }
    }
}
```

## Dry Run: Six Vertices From Source 0

Use the visualizer graph: `n = 6`, `m = 7`, source `0`, edges `(0, 1)`, `(0, 2)`,
`(1, 3)`, `(2, 3)`, `(2, 4)`, `(3, 5)`, `(4, 5)`.

Sorted adjacency rows:

```text
0: 1 2
1: 0 3
2: 0 3 4
3: 1 2 5
4: 2 5
5: 3 4
```

**BFS from 0.**

1. Enqueue `0`, mark visited, distance `0`. Queue: `[0]`.
2. Dequeue `0`; neighbors `1`, `2` are new. Set distances `1`, `1`, enqueue both.
   Queue: `[1, 2]`. BFS order: `0`.
3. Dequeue `1`; neighbors `0` (visited), `3` (new, distance `2`). Queue: `[2, 3]`.
4. Dequeue `2`; neighbors `0` (visited), `3` (visited), `4` (new, distance `2`).
   Queue: `[3, 4]`.
5. Dequeue `3`; neighbors `1`, `2` visited; `5` new with distance `3`. Queue:
   `[4, 5]`.
6. Dequeue `4`; neighbors `2` visited, `5` visited. Queue: `[5]`.
7. Dequeue `5`; neighbors `3`, `4` visited. Queue empty.

BFS order is `0 1 2 3 4 5`; distances are `0 1 1 2 2 3`.

**DFS from 0 with ascending neighbors.**

1. Visit `0`. Try neighbor `1`.
2. Visit `1`. Neighbor `0` visited; try `3`.
3. Visit `3`. Neighbor `1` visited; try `2`.
4. Visit `2`. Neighbor `0` visited, `3` visited; try `4`.
5. Visit `4`. Neighbor `2` visited; try `5`.
6. Visit `5`. Neighbors `3`, `4` both visited; unwind the stack all the way back.

DFS preorder is `0 1 3 2 4 5`. Notice BFS and DFS differ: BFS reached `2` before
`3` because both are neighbors of vertices at distance 1, while DFS descended
through `1` into `3` before returning to `0`'s second neighbor `2`. The program
prints:

```text
bfs: 0 1 2 3 4 5
dfs: 0 1 3 2 4 5
dist: 0 1 1 2 2 3
```

## Proof: Termination, Distance Exactness, and Visit Completeness

:::proof title="BFS distances are shortest and both traversals visit exactly the reachable set"
Claim 1 (termination and visit bound): every vertex is enqueued or pushed at most
once, and both loops terminate after visiting each reachable vertex once. For BFS,
the visited flag is set before pushing to the queue, so each vertex enters at most
once; each dequeue removes one vertex permanently. For DFS, `visited[v]` is set
immediately when `v` is pushed onto the frame stack, and each stack entry is pushed
once and popped once. In both algorithms every loop iteration either advances a
cursor over a finite adjacency row or removes a vertex from the queue or stack, so
termination follows.

Claim 2 (reachability): both algorithms visit exactly the vertices reachable from
the source. Every visited vertex is reachable by induction on when it is marked:
the source is reachable from itself, and a newly marked vertex is adjacent to a
visited vertex with a constructed path, so appending that edge yields a path from
the source. Conversely, suppose a reachable vertex were not visited; take a shortest
path from the source to it and let `v` be the first vertex on that path that is not
visited. Its predecessor `u` is visited and eventually processed (dequeued or
expanded), at which point the edge `u-v` is scanned and `v` is marked, a
contradiction. Thus the visited set is exactly the source's component.

Claim 3 (BFS shortest distances): when BFS finishes, `dist[v]` equals the minimum
number of edges on any path from the source to `v`. Every assignment sets `dist[v]
= dist[u] + 1` along an actual edge, so `dist[v]` is the length of some path and
therefore at least the true shortest distance. For the opposite inequality, BFS
processes vertices in nondecreasing distance order: the queue is FIFO and newly
discovered vertices are appended with distance one larger than the vertex being
processed, so distances are nondecreasing in the queue. If a vertex `v` has true
shortest distance `k`, take a shortest path of length `k` and let `u` be its
penultimate vertex. By induction `u` is discovered at distance `k - 1`; when `u`
is processed, `v` is already visited (so its distance was set no later, at most
`k`) or it is discovered with distance `k`. Hence `dist[v] <= k`, and combined with
the lower bound, equality holds. Unreachable vertices keep `-1`.

Claim 4 (DFS preorder equals recursive DFS): the frame stack holds the current root-
to-active-vertex path; the top frame `u` advances its cursor until it finds the
first unvisited neighbor `v`, then pushes `v` and emits it, otherwise pops `u`
exactly when all its adjacency entries have been scanned. This is the same control
flow as a recursive DFS that iterates neighbors in ascending order, so the emitted
preorder is identical.
:::

## Edge Cases and Common Mistakes

:::callout title="Traversal pitfalls"
- **Marking visited too late in BFS.** If you mark a vertex visited when dequeued
  instead of enqueued, parallel edges or converging paths enqueue the same vertex
  multiple times, inflating the queue and potentially the work. Mark on push.
- **Iterative DFS order drift.** Pushing all neighbors in reverse and marking them
  visited immediately can reorder siblings when a vertex is reachable from multiple
  pending neighbors. Use the frame stack with per-vertex cursors (as in the snippets)
  or verify against recursive DFS on dense test graphs.
- **Disconnected graphs.** Starting from a source only reaches its own component.
  Distances for other vertices stay `-1` and their ids do not appear in the BFS or
  DFS lines. If the task asks for all components, loop sources `0..n-1` and restart
  on any unvisited vertex.
- **Self-loops and parallel edges.** Both are handled for free by the visited check;
  duplicates only add constant extra scans. Do not delete them unless the problem
  requires simple graphs, because degree and ordering checks may depend on them.
- **Source in a different component.** For input with vertices `0,1,2` connected and
  `3,4` connected, source `3` prints only `3 4` and distance entries `-1 -1 -1 0 1`
  depending on vertex order; never assume vertex 0 is reachable.
- **Recursion depth.** Recursive DFS can overflow the call stack on a path of length
  hundreds of thousands. The explicit frame stack uses heap memory bounded by `n`.
- **Using BFS for weighted shortest paths.** BFS minimizes edge count, not weight.
  Weighted edges need Dijkstra's algorithm, covered later in this volume.
- **Formatting with empty reachability list?** A valid source is always visited, so
  every traversal prints at least the source after the `bfs:` or `dfs:` prefix.
:::

## Practice

Browse the **Sheet** tab for BFS, DFS, bipartite checking, and connected-component
problems. These exercises extend the traversal skeleton directly.

- Reimplement both traversals in all four languages and verify all seven cases in
  `tests.json`, including the parallel-edge and self-loop case and the disconnected
  source-middle case.
- Modify the program to start from vertex `0` even if it is isolated, then print one
  line listing connected components in ascending discovery order. Compare the
  component count with a Union-Find solution later in this volume.
- Add cycle detection for undirected graphs: during BFS or DFS, an edge to an
  already-visited vertex that is not the parent implies a cycle. Make sure
  parallel edges and self-loops are reported as cycles, and explain how your parent
  tracking handles them.
- Run BFS on an unweighted grid using the same queue logic with `(row, col)` states
  and four directional neighbors; confirm distances match Manhattan shortest paths
  around obstacles.
- Time both traversals on a path graph with `n = 200,000` and verify the iterative
  DFS finishes without stack overflow while a naive recursive version fails.
