---
title: Memory & Cache
volume: foundations
slug: foundations/memory-cache
summary: Reason about memory layout, cache lines, and why locality changes real runtime.
est_minutes: 12
advanced: false
---

## Why Memory Layout Matters

Two programs can execute the same number of additions and still differ by a
factor of ten in wall-clock time. The usual reason is not the processor's
arithmetic unit but where the data lives. A modern CPU reads memory in small
fixed-size chunks called cache lines, typically 64 bytes, and keeps recently
used lines in fast levels of cache. When the next read lands in a line that is
already nearby, the processor waits almost nothing. When it jumps to a far
line, it pays a latency that is many times larger than an addition.

This gap is why a flat array often beats a linked list during a scan even
though both visit `n` values. The array lays its elements next to each other,
so a single cache line fetch delivers several upcoming values. The list
scatters nodes across the heap, forcing a fresh fetch for nearly every step
and preventing the hardware prefetcher from guessing what comes next.

Understanding layout also explains why loop order is not a cosmetic choice.
Iterating rows of a row-major matrix touches contiguous addresses; iterating
columns jumps across memory with a stride equal to the row width. Both loops
visit the same cells, yet one streams through cache while the other can miss
on almost every access.

## Visual: Row-Major Versus Column-Major Walk

:::visualizer kind=grid_2d title="Walking a 4x4 grid in two orders"
:::

The visualizer shows a `4 x 4` grid stored row-major, so cell `(r, c)` lives at
address `r * 4 + c`. One cache line holds four entries, which means each row is
exactly one line. The first phase walks the grid row by row; the second resets
the cache and walks it column by column. The active cell is outlined, visited
cells accumulate, and the frontier shows the next cell to touch.

During the row-major phase every four consecutive steps refer to the same line,
so the miss count climbs only from 0 to 4. During the column-major phase cell
`(0, 0)` is on line 0, then `(1, 0)` is on line 1, then `(2, 0)` is on line 2,
and so on. Every single step changes line, and the count reaches 16. The grid is
identical; only the access order changed.

## Brute Force: Follow the Loops You Were Taught

The straightforward way to fill or read a matrix is the textbook double loop:

```text
for row from 0 to rows - 1:
    for col from 0 to cols - 1:
        process(cell[row][col])
```

This is the natural order of diagrams and nested arrays, and it is cache
friendly when the matrix is stored row-major. The equivalent traversal column
first is just as easy to write:

```text
for col from 0 to cols - 1:
    for row from 0 to rows - 1:
        process(cell[row][col])
```

Both loops are `O(rows * cols)` in operation count. If you only count array
accesses, they look identical. On real hardware the column-first loop can be
dramatically slower because each step moves by one full row width in memory.
For a wide matrix that stride exceeds a cache line, so almost no reuse occurs
between consecutive steps.

## Bottleneck: The Stride and the Cache Line

A cache line is fetched as a unit. If your next access falls in the same line,
it is a hit and costs only a few cycles. If it falls in another line, the
processor must wait for that line to arrive. Spatially local loops reuse most
of each fetched line; strided loops often use one element and discard the rest.

Several effects amplify the difference. A hardware prefetcher notices regular
sequential addresses and requests upcoming lines before the loop asks for
them, which further helps the row-major walk. Large strides confuse that
prefetcher or need many parallel streams, and the memory bus becomes the
bottleneck. For a matrix with `r` rows and `c` columns, the column-major stride
is `c` elements. When `c` is larger than the number of elements per line, no
two consecutive steps share a line, so the number of misses climbs toward the
number of cells.

This is why naive matrix multiplication, with its innermost loop over a row of
one operand and a column of the other, can be slower than a version with the
same multiplication count that reorders the loops. The arithmetic is identical;
the memory traffic is not.

## Optimal: Match Traversal Order to Storage Order

The main optimization is free: choose loop order so that the innermost loop
walks contiguous memory. For a row-major matrix, keep `col` as the inner loop.
If a formula genuinely needs column access, transpose the matrix once or
process a small block of rows and columns together so the reused operands stay
in cache while they are needed.

The snippet for this chapter models this effect directly. Its stdin is three
integers: `rows`, `cols`, and a positive `line_size` giving how many elements
fit in one cache line. It simulates two traversals of a row-major grid of
addresses `0 .. rows * cols - 1` under a deliberately simple one-line cache:
each time the touched line differs from the previously touched line, a miss is
counted. It prints the row-major miss count and the column-major miss count,
separated by a space, on one line ending with a newline. An empty grid prints
`0 0`. This single-line model is an idealization, but it captures the key
qualitative effect and makes the counts easy to verify by hand.

For much larger data, the next step beyond loop order is blocking: process
tiles whose working set fits in a fast cache level, so each fetched line is
reused across several operations. The advanced section below expands on that
idea.

## Code in Four Languages

The stdin format is `rows cols line_size`. The output is
`row_misses col_misses`. All four implementations use 64-bit integers, guard a
non-positive line size by clamping it to 1, and simulate the two walks with
explicit address arithmetic.

- **C++20** (`solution.cpp`): `<cstdint>` and `<iostream>`, no nonstandard
  headers.
- **C17** (`solution.c`): `int64_t`, `SCNd64`, and `PRId64`.
- **Python 3.12+** (`solution.py`): integer floor division and annotated
  `main`.
- **Java** (`Solution.java`): a single `public class Solution` reading all
  tokens before parsing.

C++20:

```cpp
for (std::int64_t col = 0; col < cols; ++col) {
    for (std::int64_t row = 0; row < rows; ++row) {
        std::int64_t address = row * cols + col;
        std::int64_t line = address / line_size;
        if (line != previous) {
            ++col_misses;
            previous = line;
        }
    }
}
```

C17:

```c
for (int64_t col = 0; col < cols; ++col) {
    for (int64_t row = 0; row < rows; ++row) {
        int64_t address = row * cols + col;
        int64_t line = address / line_size;
        if (line != previous) {
            ++col_misses;
            previous = line;
        }
    }
}
```

Python 3.12+:

```python
for col in range(cols):
    for row in range(rows):
        address = row * cols + col
        line = address // line_size
        if line != previous:
            col_misses += 1
            previous = line
```

Java:

```java
for (long col = 0; col < cols; col++) {
    for (long row = 0; row < rows; row++) {
        long address = row * cols + col;
        long cacheLine = address / lineSize;
        if (cacheLine != previous) {
            colMisses++;
            previous = cacheLine;
        }
    }
}
```

## Dry Run: A 4x4 Grid With Four Elements per Line

Take `rows = 4`, `cols = 4`, `line_size = 4`.

1. **Row-major walk.** Addresses run `0, 1, 2, 3` on line 0, `4, 5, 6, 7` on
   line 1, `8..11` on line 2, and `12..15` on line 3. The first address of
   each line causes a miss, the other three are hits: 4 misses.
2. **Column-major walk.** Column 0 visits addresses `0, 4, 8, 12`, which lie
   on lines `0, 1, 2, 3`, so all four are misses. Column 1 visits `1, 5, 9,
   13`, again lines `0, 1, 2, 3`, and every one differs from the previous
   line. Columns 2 and 3 behave the same way. Total: 16 misses.
3. **Output.** `4 16`.

Now shrink the grid to a single row of ten cells with the same line size. The
row-major walk gives 3 misses. The column-major walk also visits addresses
`0..9` in order because there is only one row, so it also gives 3 misses. A
single column likewise matches the row-major result, which is a useful sanity
check for the column loop.

## Proof: Counting Misses in the Idealized Cache

:::proof title="Row-major misses equal ceil(total / line_size)"
Claim: For a row-major walk over `total = rows * cols` cells with line size
`L >= 1`, the simulated single-line cache reports exactly
`ceil(total / L)` misses when `total > 0`, and 0 when `total = 0`.

Proof: The row-major walk visits addresses `0, 1, ..., total - 1` in
increasing order. Consecutive addresses either stay in the same line, when
`address` is not a multiple of `L`, or cross into the next line exactly when
`address` is a positive multiple of `L`. Line `k` contains addresses
`[k * L, (k + 1) * L - 1]`, so the visited addresses cover line `0` through
line `floor((total - 1) / L)`. The first visit to each covered line causes
exactly one miss, because lines are visited in increasing order and never
returned to. The number of covered lines is `floor((total - 1) / L) + 1`, which
equals `ceil(total / L)` for `total > 0`.

For the column-major walk with at least two rows (`rows >= 2`), consider any
column `col` and two consecutive rows `row` and `row + 1`. Their addresses are
`row * cols + col` and `(row + 1) * cols + col`, which differ by exactly `cols`.
If `cols >= L`, those two addresses never share a line, so every row step in
every column changes line and the miss count reaches `rows * cols`. For the 4x4
example with `L = 4`, this gives 16 misses, matching the trace. With a single
row (`rows = 1`), both walks scan the same row in address order and report
`ceil(cols / L)` misses. When `cols < L` (and `rows >= 2`), some consecutive
column entries can share a line, and the count depends on how the row width and
line size align, which is why the snippet simulates the walk instead of using a
single closed formula.
:::

## Edge Cases and Common Mistakes

:::callout title="Memory pitfalls worth checking"
- **Zero-sized dimensions.** An empty grid has no accesses, so both miss
  counts must be `0`. Make sure loops with `rows = 0` or `cols = 0` do not
  index anything or divide by zero.
- **Non-positive line size.** A line size of zero would divide by zero. Clamp
  it to 1 so the simulation stays total and matches across languages.
- **Confusing layout with indexing.** Writing `grid[row][col]` means adjacent
  columns are adjacent in memory only when the grid is row-major. If you store
  column-major, the cache-friendly loop order flips.
- **Overflowing address arithmetic.** `row * cols + col` should use 64-bit
  integers in fixed-width languages; a 32-bit product overflows for large
  grids.
- **Assuming cache is the only cost.** Branches, allocator overhead, and
  pointer chasing also hurt; layout is one large factor, not the whole story.
- **Over-optimizing tiny inputs.** Locality changes machine constants, not
  Big-O. Keep the algorithm's complexity right first, then improve locality.
:::

:::advanced
## Cache Blocking and Loop Tiling

When a working set is larger than a cache level, no single traversal order
keeps everything resident. Blocking, also called tiling, splits the loops into
small chunks so that a chunk of operands fits in a fast level while it is
reused many times. For matrix multiplication `C = A * B` stored row-major, a
standard tiled order writes:

```text
for i_block in steps of BS:
    for k_block in steps of BS:
        for j_block in steps of BS:
            for i in i_block:
                for k in k_block:
                    for j in j_block:
                        C[i][j] += A[i][k] * B[k][j]
```

The inner `j` loop walks contiguous memory in both `B` and `C`, and the tile
sizes are chosen so that a `BS x BS` block of each matrix fits comfortably in
L1 or L2. The arithmetic count is unchanged, but each loaded cache line is
reused across an entire block instead of being fetched again on the next
iteration.

Two related ideas appear in high-performance code. Structure-of-arrays layout
stores all `x` coordinates together, then all `y` coordinates, which lets
loops over one field stream without wasting bandwidth on unused fields.
Software prefetch hints can request a line a few iterations ahead when the
access pattern is known but the hardware prefetcher cannot follow it. In
concurrent code, keep each thread's writes on separate cache lines to avoid
false sharing, where independent variables bounce the same line between cores.
All of these are locality tools built on the same rule: fetch once, use many
times, and keep the next access close to the last one.
:::

## Practice

Open the **Sheet** tab and filter by the chapter `foundations/memory-cache` or
by tags related to arrays, matrices, and performance to find problems where
loop order and data layout matter. After solving a problem, check whether two
correct implementations differ mainly in memory access order.

- Run the chapter's `tests.json` cases through the local runner and confirm
  the `8 x 8` grid with line size 4 yields `16 64`.
- Write a program that transposes a `1000 x 1000` matrix in place and compare
  a naive swap loop with a tiled version.
- Measure or estimate the miss count for a `6 x 10` grid with line size 4 in
  both traversal orders before running the snippet.
- Explain why a linked list scan can be slower than an array scan even though
  both have the same Big-O time.
- Rewrite a matrix multiplication loop from `i-j-k` order to `i-k-j` order and
  reason about why the contiguous inner loop helps.
