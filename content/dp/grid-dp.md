---
title: Grid DP
volume: dp
slug: dp/grid-dp
summary: Count or optimize paths across a matrix with directional transitions and border bases.
est_minutes: 16
advanced: false
---

## Why Grid DP Exists

A matrix with moves that only go right and down has a special structure: every
path to a cell arrives from exactly two places, the cell above and the cell to
its left. Brute-force enumeration grows exponentially with the number of rows
and columns, yet the number of distinct cells is only `rows * cols`. Grid DP
exploits that gap by storing one best value per cell and filling the matrix in
an order that guarantees both predecessors are already known.

Problems in this family include counting monotone lattice paths, finding a
minimum-cost route through a toll grid, and finding the largest square of
allowed cells. They all share the same recipe: define a state on a cell, write
the transition from the incoming directions, and set the border bases. The
running example for this chapter is **Grid Toll**: start at the top-left cell
and move only right or down until reaching the bottom-right cell. Each cell has
a nonnegative toll, and a toll of `-1` is a wall. Find the minimum total toll
including both endpoints, or report that no route exists.

## Visual: Filling a 4 by 5 DP Table

:::visualizer kind=grid_2d title="Grid Toll DP table"
:::

The visualizer plays the trace for this 4 by 5 toll matrix:

```text
3 1 4 1 5
9 2 6 5 3
5 8 9 7 9
3 2 3 8 4
```

Each cell displays its DP value: the cheapest total toll to reach it from the
top-left corner. The active cell is solid and tagged `active`, and previously
computed cells carry the `vis` tag. The grid begins zeroed, so uncomputed cells
look like zeros until their turn. On the final step the `ok` path tag traces
one optimal route from start to finish, with total `30`.

Watch how the first row and first column only have one incoming direction.
Once the interior begins, every cell compares an upper value with a left value.
At `(1,1)`, for instance, the toll is `2`, and the predecessors are `4` above
and `12` on the left, so the cell becomes `6`. Notice also that `(0,4)` and
`(1,3)` both hold `14`; the tie rule picks the upper predecessor when walking
backward, which is why the highlighted route runs across the top row before
dropping down the last column.

## Brute Force: Enumerate Every Monotone Path

The direct approach tries every sequence of moves. From a cell, recursively
branch right and down, adding the current cell's toll and taking the minimum
over both branches. Walls return infinity immediately.

```text
solve(r, c):
    if r >= rows or c >= cols or grid[r][c] == -1: return infinity
    if r == rows - 1 and c == cols - 1: return grid[r][c]
    return grid[r][c] + min(solve(r + 1, c), solve(r, c + 1))
```

For a 10 by 10 grid this already expands about `48620` complete paths, and for
a 30 by 30 grid the number of paths is around `3 * 10^16`. The recursion tree
is not just large; it is full of repeated subproblems. Every time two different
partial routes meet at the same cell, the call from that cell solves the exact
same suffix again. Cells near the top-left are reached by few prefixes, while
cells near the bottom-right are shared by enormous numbers of them.

## Bottleneck: Repeated Suffixes Across Shared Cells

The tree has exponentially many nodes, but only `rows * cols` distinct
positions. The future cost from `(r, c)` depends on `(r, c)` alone, never on
how you got there. That is the overlap that dynamic programming removes: cache
the answer per cell so each cell is evaluated once. The dependency arrows point
from `(r - 1, c)` and `(r, c - 1)` into `(r, c)`, which means a simple
row-major sweep visits every predecessor before its dependents. No sorting or
priority queue is needed because the grid coordinates already form a
topological order.

A second bottleneck appears if you synthesize routes from scratch for every
cell. Even with memoization, reconstructing a path by re-solving the grid for
each step would multiply the work by the path length. Store parent choices or
walk backward from the destination using the completed table, which costs only
`O(rows + cols)` steps.

## Optimal: One Entry per Cell

Let `dp[i][j]` be the minimum total toll of a path from `(0, 0)` to `(i, j)`,
including the toll at `(i, j)`, or infinity when no such path exists. The base
and transition rules are:

| Cell | Condition | `dp[i][j]` |
| --- | --- | --- |
| `(0, 0)` | open | `grid[0][0]` |
| any cell | grid value `-1` | unreachable (wall) |
| top row, `j > 0` | open | `dp[0][j - 1] + grid[0][j]` |
| left column, `i > 0` | open | `dp[i - 1][0] + grid[i][0]` |
| interior | open, reachable predecessor exists | `min(dp[i - 1][j], dp[i][j - 1]) + grid[i][j]` |

If both predecessors are unreachable for an open interior cell, the cell stays
unreachable. Fill the table with nested loops over rows and columns. Each cell
does constant work, so the time is `O(rows * cols)` and the memory is
`O(rows * cols)`. The answer is `dp[rows - 1][cols - 1]`, or `IMPOSSIBLE` when
it remains at infinity. Empty grids with `rows == 0` or `cols == 0` have no
route and are handled before the loops.

Tie-breaking matters only for reconstruction, not for the minimum value. When
walking backward, compare `dp[i - 1][j]` and `dp[i][j - 1]`: subtracting the
current cell's toll from the current DP value tells you which predecessor was
used. Prefer the upper predecessor on a tie so the reconstructed path is
deterministic.

## Code in Four Languages

The stdin format is `rows cols` followed by `rows * cols` integers in row-major
order. Output is the minimum toll followed by a newline, or `IMPOSSIBLE`
followed by a newline when no path exists or the grid is empty.

- **C++20**: a `std::vector<std::vector<std::int64_t>>` grid and DP table.
- **C17**: flat `malloc` buffers indexed as `i * cols + j`, with cleanup on
  every exit path.
- **Python 3.12+**: nested lists built from the token stream, with explicit
  bounds guards.
- **Java**: `long[][]` arrays and `Solution` as the only public class.

The DP core is the same in every language. C++20:

```cpp
for (std::size_t i = 0; i < rows; ++i) {
    for (std::size_t j = 0; j < cols; ++j) {
        if (grid[i][j] == -1) {
            continue;
        }
        if (i == 0 && j == 0) {
            dp[i][j] = grid[i][j];
            continue;
        }
        std::int64_t best = INF;
        if (i > 0) {
            best = dp[i - 1][j];
        }
        if (j > 0 && dp[i][j - 1] < best) {
            best = dp[i][j - 1];
        }
        if (best != INF) {
            dp[i][j] = best + grid[i][j];
        }
    }
}
```

C17:

```c
for (size_t i = 0; i < rows; ++i) {
    for (size_t j = 0; j < cols; ++j) {
        size_t k = i * cols + j;
        if (grid[k] == -1) {
            continue;
        }
        if (i == 0 && j == 0) {
            dp[k] = grid[k];
            continue;
        }
        int64_t best = INF;
        if (i > 0) {
            best = dp[(i - 1) * cols + j];
        }
        if (j > 0 && dp[i * cols + (j - 1)] < best) {
            best = dp[i * cols + (j - 1)];
        }
        if (best != INF) {
            dp[k] = best + grid[k];
        }
    }
}
```

Python 3.12+:

```python
for i in range(rows):
    for j in range(cols):
        if grid[i][j] == -1:
            continue
        if i == 0 and j == 0:
            dp[i][j] = grid[i][j]
            continue
        best = INF
        if i > 0:
            best = dp[i - 1][j]
        if j > 0 and dp[i][j - 1] < best:
            best = dp[i][j - 1]
        if best != INF:
            dp[i][j] = best + grid[i][j]
```

Java:

```java
for (int i = 0; i < rows; i++) {
    for (int j = 0; j < cols; j++) {
        if (grid[i][j] == -1) {
            continue;
        }
        if (i == 0 && j == 0) {
            dp[i][j] = grid[i][j];
            continue;
        }
        long best = INF;
        if (i > 0) {
            best = dp[i - 1][j];
        }
        if (j > 0 && dp[i][j - 1] < best) {
            best = dp[i][j - 1];
        }
        if (best != INF) {
            dp[i][j] = best + grid[i][j];
        }
    }
}
```

## Dry Run: A 4 by 5 Toll Grid

Fill the table row by row using the matrix from the visualizer.

1. **Row 0:** `3`, then `3 + 1 = 4`, `4 + 4 = 8`, `8 + 1 = 9`, `9 + 5 = 14`.
2. **Row 1:** `9 + 3 = 12`; then `(1,1)` takes `min(4, 12) + 2 = 6`;
   `(1,2)` takes `min(6, 8) + 6 = 12`; `(1,3)` takes `min(12, 9) + 5 = 14`;
   `(1,4)` takes `min(14, 14) + 3 = 17`.
3. **Row 2:** `5 + 12 = 17`; `(2,1)` takes `min(6, 17) + 8 = 14`;
   `(2,2)` takes `min(14, 12) + 9 = 21`; `(2,3)` takes `min(21, 14) + 7 = 21`;
   `(2,4)` takes `min(21, 17) + 9 = 26`.
4. **Row 3:** `3 + 17 = 20`; `(3,1)` takes `min(14, 20) + 2 = 16`;
   `(3,2)` takes `min(16, 21) + 3 = 19`; `(3,3)` takes `min(19, 21) + 8 = 27`;
   `(3,4)` takes `min(27, 26) + 4 = 30`.

Walking backward from `(3,4)` compares the upper `26` with the left `27`, so
the predecessor is `(2,4)`. Continuing, the route is `(0,0) -> (0,1) ->
(0,2) -> (0,3) -> (0,4) -> (1,4) -> (2,4) -> (3,4)`, and its tolls sum to
`3 + 1 + 4 + 1 + 5 + 3 + 9 + 4 = 30`.

## Proof: Correctness by Row-Major Induction

:::proof title="Induction over row-major cell order"
Claim: when the loop finishes processing cell `(i, j)`, `dp[i][j]` equals the
minimum total toll among all right/down paths from `(0, 0)` to `(i, j)`, or it
is infinity exactly when no such path exists.

Base case: cell `(0, 0)` is processed first. If it is an open cell, the only
path from it to itself is the single-cell path with cost `grid[0][0]`. If it is
a wall, no path starts there and the entry stays at infinity.

Inductive step: consider any other open cell `(i, j)` and assume the claim holds
for every cell processed earlier in row-major order, which includes its upper
neighbor `(i - 1, j)` when `i > 0` and its left neighbor `(i, j - 1)` when
`j > 0`. Every monotone path ending at `(i, j)` with more than one cell must
enter from exactly one of those two neighbors. Therefore the minimum path cost
is `grid[i][j]` plus the minimum reachable cost among the existing neighbors.
The algorithm starts from infinity, lowers that value with the upper entry when
present and then with the left entry when smaller, and adds `grid[i][j]` only
if some reachable predecessor remains. This matches the set of possible paths:
a reachable predecessor yields a valid path with the computed cost, and every
valid path is represented by one of the predecessors, so no cheaper path is
missed. A wall cell has no valid incoming path, so leaving it at infinity is
correct.

After the last cell, the claim gives the optimal cost to the destination. If
that entry is infinity, no monotone path exists, so `IMPOSSIBLE` is correct.
Both loops visit each cell once, so the algorithm terminates.
:::

## Edge Cases and Common Mistakes

:::callout title="Grid DP pitfalls"
- **Border bases.** The top row can only arrive from the left and the left
  column only from above. Testing both predecessor bounds with the same code
  is safer than writing separate loops that forget one border.
- **Walls are not tolls.** A `-1` entry means the cell is forbidden. Skip it
  entirely; do not add `-1` and treat it as a discount.
- **Unreachable neighbors.** Do not add a cell toll to the infinity sentinel.
  If both predecessors are unreachable, the current cell stays unreachable.
- **Empty grids.** `rows == 0` or `cols == 0` means there is no start or end
  cell. Handle it before indexing into the first or last row.
- **Single-cell grids.** For a `1 x 1` open grid the answer is the only cell's
  toll, including when that toll is zero. A blocked single cell is impossible.
- **Large sums.** Many cells with tolls near `10^12` exceed 32-bit range. Use
  64-bit integers for the tolls, the DP table, and the sentinel.
- **Reverse-direction confusion.** For right/down movement, the destination is
  the bottom-right cell. Filling from the top-left is the natural forward pass;
  filling backward from the destination also works but must flip the
  recurrence to look down and right instead of up and left.
- **Reconstruction tie drift.** If you walk backward without a fixed tie rule,
  different runs can highlight different optimal paths. Decide the tie rule
  once, for example preferring the upper cell on equal values.
:::

## Practice

Open the **Sheet** tab and filter by the `dp/grid-dp` chapter for matrix path
problems, then try these drills.

- Implement the Grid Toll solution in all four languages and run every case in
  the local tests, including the empty grid, single blocked cell, wall that
  cuts off the destination, duplicate tolls, and large 64-bit tolls.
- Count all monotone paths from top-left to bottom-right on an open `r x c`
  grid using `ways[i][j] = ways[i - 1][j] + ways[i][j - 1]`, with the first row
  and column set to one. Compare with the binomial coefficient
  `C(r + c - 2, c - 1)` on small grids.
- Add path reconstruction to your Grid Toll program: store a parent direction
  per cell, print the coordinates of the chosen route, and verify that their
  tolls add up to `dp[rows - 1][cols - 1]`.
- Change the movement rules to allow right, down, and diagonal steps. Decide
  which transition table entry changes before you touch the code.
- Test a grid where the cheapest path must detour around a wall near the
  bottom-right corner and explain why the greedy "take the cheaper immediate
  neighbor" heuristic fails there.
