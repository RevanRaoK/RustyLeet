---
title: Grid Search
volume: backtracking
slug: backtracking/grid-search
summary: Search word paths and regions on grids with visit guards and pruning.
est_minutes: 18
advanced: false
---

## Why Grid Search Matters

A rectangular grid is an implicit graph: each cell is a node and orthogonal
neighbors are edges. The moment a problem asks whether a path exists, whether a
word can be traced, or how a region is shaped, you need a traversal with clear
visit rules. Unlike an explicit adjacency list, the neighbors are computed on
the fly from row and column offsets, which makes boundary checks and direction
ordering part of the algorithm itself.

This chapter's snippet solves a deterministic reachability question. The input
is `R C`, then `R` lines of `C` integers where `0` is open and `1` is blocked.
Starting at `(0, 0)`, move up, down, left, or right through open cells without
revisiting a cell, and reach `(R - 1, C - 1)`. Directions are tried in the fixed
order right, down, left, up. Output is the coordinate path as space-separated
`(row,col)` pairs, or the exact text `no path` when no route exists. If the
start or target is blocked, the answer is immediately `no path`.

## Visual: A Grid Search That Must Backtrack

:::visualizer kind=grid_2d title="Backtracking on a 3 x 3 grid"
:::

The visualizer shows a three-by-three grid whose open cells are `0` and whose
walls are `1`:

```text
0 0 1
0 1 0
0 0 0
```

The trace has 14 steps. Each step snapshots the whole grid, the active cell,
the running `visited` list, the current `path`, and the `frontier` of unvisited
open neighbors computed in right-down-left-up order. Starting at `(0, 0)`, the
frontier contains `(0, 1)` and `(1, 0)`. The search tries `(0, 1)` first, marks
it, scans its neighbors, and finds none because the right cell is a wall, the
down cell is a wall, and the left cell is already on the path. An `exhausted`
step records that dead end, and a `backtrack` step pops `(0, 1)`.

Back at `(0, 0)`, the next candidate is `(1, 0)`. From there the search walks
down to `(2, 0)`, steps right onto `(2, 1)` and `(2, 2)`, and reaches the
target. Entering the target records an empty frontier because the search stops
immediately instead of exploring the target's neighbors. The successful call
stack keeps every cell marked, so the path stored
in memory is exactly the sequence `(0,0) (1,0) (2,0) (2,1) (2,2)`. Notice how
the `visited` list in the trace is cumulative exploration history, while
`path` shrinks and grows with the recursion. That distinction is useful when
reading the visualizer: a cell can remain in `visited` after it has been
removed from `path`.

## Brute Force: Walk Every Sequence of Moves

The most literal approach enumerates every walk of length up to `R * C`,
choosing one of four directions at each step. Without a visit guard, walks can
oscillate between two open cells forever, so the bound on length is the only
reason the search terminates. Even with a bound, the number of four-way walks
of length `L` is `4^L`, which explodes on tiny grids. The brute force also
allows revisiting cells, so it may keep a path that repeats a coordinate and
only discover the problem when checking it later.

Another brute-force variant copies the path list at every recursive call. That
is correct, but each of the four neighbor attempts allocates a new list of
length up to `R * C`. On a grid with `N` cells that turns an already costly
search into `O(N)` extra work per branch and puts pressure on the allocator,
especially in C and C++ solutions.

## Bottleneck: Revisiting Cells and Mutating Without Undo

Two bottlenecks dominate grid backtracking. First, cycles: without marking
cells as visited, the search immediately bounces back to the previous cell.
Second, state restoration: if you mark a cell visited and forget to clear the
mark when leaving a branch, you can miss a valid route that needs that cell
later. The correct discipline is symmetrical: push and mark on the way in, pop
and clear on the way out. Keeping one shared path buffer with those paired
operations removes all per-branch allocations and makes each candidate edge
take constant bookkeeping time apart from the recursive call.

There is also an algorithmic choice underneath the implementation. For pure
reachability, a search with a permanent visited mark (typically breadth-first
or a simple flood fill) visits each cell at most once, giving `O(R * C)` time.
The snippet keeps the backtracking flavor by unmarking on failed branches so
the same skeleton generalizes to word search and path enumeration, where the
state depends on which cells are currently on the path. In those variants the
worst-case search tree can be exponential in the number of cells, while memory
stays bounded by the grid size for visited and path storage.

## Optimal: Direction Order, Visit Guards, and Undo

The DFS helper receives the current cell `(r, c)` and checks the terminal
condition first: if this is the bottom-right cell, return true so every caller
keeps its path entry. Otherwise iterate the four deltas in the fixed order
`(0, 1)`, `(1, 0)`, `(0, -1)`, `(-1, 0)`. For each neighbor, skip it if it is
outside the grid, blocked (`grid[nr][nc] != 0`), or already marked visited. Then
mark it visited, append it to `path`, and recurse. If the recursive call
returns true, propagate true immediately without popping so the path survives.
Otherwise pop the cell and clear its visited mark before trying the next
direction.

Before calling DFS, validate both endpoints. A blocked start cannot be entered
and a blocked target cannot be reached, so print `no path` and return. If the
start and target are the same open cell on a `1 x 1` grid, the DFS base case
fires immediately and prints `(0,0)`.

Because the direction order is fixed and the outer call starts at the single
source, the first successful path is deterministic. On an all-open `3 x 3`
grid, the right-first order produces `(0,0) (0,1) (0,2) (1,2) (2,2)` rather
than the diagonal shortcut down-then-right. That predictability is what makes
test cases meaningful across all four languages.

## Code in Four Languages

Every implementation reads `R C` followed by `R * C` integers, uses the same
right-down-left-up neighbor order, and prints either the parenthesized path or
`no path`. Coordinates are printed with a comma and no spaces inside each pair,
and pairs are separated by one space.

- **C++20** (`solution.cpp`): `std::vector<std::vector<int>>` grid and a
  `std::vector<std::pair<int, int>>` path; only portable headers including
  `<utility>` and `<cstddef>`.
- **C17** (`solution.c`): flat `int` grid with manual index arithmetic, one
  `malloc` per buffer, and a `visited` byte array initialized with `calloc`.
- **Python 3.12+** (`solution.py`): `list[list[int]]` grid, `list[list[bool]]`
  visited table, and annotated recursive function.
- **Java** (OpenJDK 17–25+): `int[][]` grid, `boolean[][]` visited, parallel
  `pathR`/`pathC` arrays, and a single-element `pathLen` array passed by
  reference so recursion updates the shared path length.

The DFS transition has this shape:

C++20:

```cpp
const int dr[4] = {0, 1, 0, -1};
const int dc[4] = {1, 0, -1, 0};
for (int d = 0; d < 4; ++d) {
    int nr = r + dr[d];
    int nc = c + dc[d];
    if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
        continue;
    }
    if (grid[nr][nc] != 0 || visited[nr][nc]) {
        continue;
    }
    visited[nr][nc] = 1;
    path.push_back({nr, nc});
    if (dfs(grid, rows, cols, nr, nc, visited, path)) {
        return true;
    }
    path.pop_back();
    visited[nr][nc] = 0;
}
```

C17:

```c
static const int dr[4] = {0, 1, 0, -1};
static const int dc[4] = {1, 0, -1, 0};
for (int d = 0; d < 4; ++d) {
    int nr = r + dr[d];
    int nc = c + dc[d];
    if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
        continue;
    }
    size_t idx = (size_t)nr * (size_t)cols + (size_t)nc;
    if (grid[idx] != 0 || visited[idx]) {
        continue;
    }
    visited[idx] = 1;
    int depth = *path_len;
    path_r[depth] = nr;
    path_c[depth] = nc;
    *path_len = depth + 1;
    if (dfs(grid, rows, cols, nr, nc, visited, path_r, path_c, path_len)) {
        return true;
    }
    *path_len = depth;
    visited[idx] = 0;
}
```

Python 3.12+:

```python
for dr, dc in ((0, 1), (1, 0), (0, -1), (-1, 0)):
    nr = r + dr
    nc = c + dc
    if nr < 0 or nr >= rows or nc < 0 or nc >= cols:
        continue
    if grid[nr][nc] != 0 or visited[nr][nc]:
        continue
    visited[nr][nc] = True
    path.append((nr, nc))
    if search(grid, rows, cols, nr, nc, visited, path):
        return True
    path.pop()
    visited[nr][nc] = False
```

Java:

```java
for (int d = 0; d < 4; d++) {
    int nr = r + DR[d];
    int nc = c + DC[d];
    if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
        continue;
    }
    if (grid[nr][nc] != 0 || visited[nr][nc]) {
        continue;
    }
    visited[nr][nc] = true;
    int depth = pathLen[0];
    pathR[depth] = nr;
    pathC[depth] = nc;
    pathLen[0] = depth + 1;
    if (dfs(grid, rows, cols, nr, nc, visited, pathR, pathC, pathLen)) {
        return true;
    }
    pathLen[0] = depth;
    visited[nr][nc] = false;
}
```

## Dry Run: The 3 x 3 Detour Grid

Use the grid from the visualizer:

```text
0 0 1
0 1 0
0 0 0
```

1. Start at `(0, 0)`, mark visited, and push it. The right neighbor `(0, 1)`
   is open and unvisited; move there.
2. At `(0, 1)`, right is `(0, 2)` which is a wall, down is `(1, 1)` which is a
   wall, left is `(0, 0)` which is already on the path, and up is outside.
   Every direction fails, so pop `(0, 1)` and clear its mark. The trace shows
   this as the scan, exhausted, and backtrack steps.
3. Back at `(0, 0)`, the next direction is down to `(1, 0)`. From `(1, 0)`,
   right is the wall `(1, 1)`, down is `(2, 0)`, and up is visited, so move
   down.
4. At `(2, 0)`, only right `(2, 1)` works. At `(2, 1)`, right `(2, 2)` is the
   target. At `(2, 2)`, the base case returns true and every frame on the
   stack returns true without popping.
5. The printed line is:
   `(0,0) (1,0) (2,0) (2,1) (2,2)` followed by a newline.

The path length is five while the total grid area is nine, so the search
visited six cells in total: the five path cells plus the failed cell `(0, 1)`.

## Proof: Correctness of the Backtracking DFS

:::proof title="Path invariant and exhaustive search"
Claim: whenever `dfs(r, c)` is called, `path` holds a simple path from `(0, 0)`
to `(r, c)` consisting only of open cells, and the visited marks are true
exactly for the cells currently in `path`. The call returns true if and only if
some continuation of `path` reaches `(R - 1, C - 1)` using only open unvisited
cells, and on a successful return `path` contains that full route.

Base case: if `(r, c)` is the target, the route is already complete and the
function returns true with the invariant intact.

Inductive step: for each neighbor `(nr, nc)` in the fixed direction order, the
code skips out-of-bounds cells, walls, and cells present on the current path.
For an eligible neighbor it marks it, appends it to `path`, and recurses. By
the induction hypothesis, if that recursive call returns true, the new path is
a valid route to the target and the early return preserves every appended
cell. If it returns false, no valid continuation exists through that neighbor,
so the code removes the neighbor from `path` and clears its mark, restoring
the exact state before the attempt. After every neighbor is tried without
success, no continuation exists at all, so returning false is correct. Because
the loop order is fixed, the first found route is deterministic.

The caller only invokes `dfs` after confirming both endpoints are open and
after marking `(0, 0)` and placing it in `path`, so the precondition holds at
the root. The recursion terminates because each successful step extends a
simple path in a finite grid; the visited mark prevents cycling, and depth is
at most `R * C`. Memory use is `O(R * C)` for the visited table, path buffer,
and recursion stack.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls that break grid search"
- **Row and column swap.** Use `nr = r + dr[d]` with vertical delta and
  `nc = c + dc[d]` with horizontal delta. Mixing axes passes small tests by
  accident on square grids and fails on rectangular ones.
- **Forgetting to unmark visited.** If a branch fails and leaves the mark, a
  later route that must pass through that cell is wrongly rejected. Pop the
  path and clear visited together.
- **Marking a neighbor before checking it is open.** Check bounds, wall value,
  and visited first; only then mark and push.
- **Start or target is a wall.** Check both endpoints before launching DFS;
  otherwise a blocked start looks like an immediate open cell or crashes on
  indexing assumptions.
- **`1 x 1` grid.** The start equals the target. Accept it when the single cell
  is open and print `(0,0)`; reject it when the cell is a wall.
- **Non-deterministic direction order.** Iterating a hash set or changing move
  order between languages yields different valid paths and breaks the tests.
  Keep right, down, left, up in all four files.
- **Stack overflow on large grids.** Recursive DFS depth can reach `R * C`.
  For very large open grids, an iterative stack or BFS with a permanent visited
  array is safer and avoids recursion limits.
- **Output formatting.** Print `no path` exactly in lowercase with a newline
  when unreachable; do not print an empty line. Parenthesized pairs use no
  spaces around the comma.
- **Assuming unmarking is required for plain reachability.** It is needed for
  path-sensitive variants such as word search or enumerating all simple paths;
  a permanent visited mark is sufficient and optimal for a single reachability
  query.
:::

## Practice

Filter the **Sheet** tab by `backtracking/grid-search` for related exercises.
Each drill below keeps the same coordinate conventions and deterministic
direction order.

- Turn the snippet into word search: given a grid of letters and a target word,
  backtrack while matching consecutive letters, unmarking after each failed
  branch, and return the coordinate path for the first match in row-major scan
  order.
- Replace DFS with breadth-first search to find a shortest path in an open
  grid. Store a parent table and reconstruct the coordinates from target back
  to start.
- Count connected regions of open cells (islands) by running a flood fill and
  marking cells permanently; compare the time bound with backtracking.
- Add diagonal moves and verify that boundary checks reject out-of-bounds
  diagonals correctly, then count how many distinct paths exist on a small
  obstacle-free grid using dynamic programming.
- Try the local runner cases `requires_backtrack`, `no_path`, `start_blocked`,
  and `maze_4x5`; confirm that your path matches the deterministic direction
  order byte for byte.
