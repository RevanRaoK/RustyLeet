---
title: Big-O & Constraints
volume: foundations
slug: foundations/big-o-constraints
summary: Translate input bounds into a target time budget and identify which operations dominate a solution.
est_minutes: 12
advanced: false
---

## Why Big-O Matters

Every programming task arrives with two numbers that are easy to overlook: how
large the input can grow, and how much time the judge allows. A solution that
finishes instantly on ten items can time out on one hundred thousand, and the
gap is usually not a constant factor of speed but a different growth curve.
Big-O notation is the compact language for that curve.

The notation ignores machine speed and small constants. It asks a sharper
question: as the input size `n` doubles, how does the amount of work change?
Constant work stays flat, logarithmic work adds one step, linear work doubles,
quadratic work quadruples, and exponential work explodes. Knowing these shapes
lets you reject impossible approaches before writing a single line of code.

The practical habit is to read the constraints first. A bound like `n <= 10^5`
is a hint that an `O(n log n)` or `O(n)` algorithm is expected, while
`n <= 10^18` usually points to logarithmic time or arithmetic reasoning. This
lesson builds the translation table from bounds to operations and shows how to
count the dominant term in a loop nest.

## Visual: Growth Curves Side by Side

:::visualizer kind=array_1d title="Growth snapshots as n rises"
:::

The visualizer compares four operation counts at each input size from `n = 1`
to `n = 10`. The four bars are `floor(log2 n)`, `n`, `n * floor(log2 n)`, and
`n^2`, marked by the pointer labels `log`, `linear`, `nlogn`, and
`quadratic`. The active bar is the quadratic count, and the comparison pair
highlights `nlogn` against `quadratic` so you can watch the gap widen.

At `n = 2` the bars are `1, 2, 2, 4`, which still looks almost interchangeable.
By `n = 10` they are `3, 10, 30, 100`. The lesson is visual: lower-order terms
do not matter at the small sizes you use for debugging, but they decide pass or
fail once `n` becomes large. When you double `n` from 8 to 10 the quadratic bar
jumps from 64 to 100, while the logarithmic bar moves only from 3 to 3.

## Brute Force: Checking Every Pair

Many first attempts compare every pair of items. Given `n` values, a double
loop visits `(n - 1) + (n - 2) + ... + 1 = n * (n - 1) / 2` pairs. That is
`O(n^2)` work. On a small test it feels fine; on `n = 100,000`, the inner
statement runs about five billion times, which typically exceeds any
interactive time limit by two orders of magnitude.

The table below shows how the same statement inside different loop structures
scales. Treat each row as a rough count of elementary operations, rounded to
the leading term.

| Loop shape | Count | At n = 1,000 | At n = 100,000 |
| --- | --- | --- | --- |
| single pass | `n` | 1,000 | 100,000 |
| halving pass | `log2 n` | 10 | 17 |
| single pass with halving inside | `n log2 n` | 10,000 | 1.7 million |
| nested pair loop | `n^2` | 1 million | 10 billion |

A modern desktop CPU executes on the order of `10^8` to `10^9` simple
operations per second in a judge environment, though language overhead and
memory access can reduce that by a large factor. A rough working budget is
`10^8` elementary operations per second of allowed time. With a one-second
limit, a quadratic solution is comfortable only up to `n` around ten thousand,
while a linear solution handles tens of millions of items.

Two rules keep estimates honest. First, count the operation that sits deepest
in the loop and dominates the total; adding a second linear pass does not
change `O(n)`. Second, drop constants inside Big-O but keep them in your head
when comparing two algorithms that share the same complexity: a single pass
with cheap arithmetic beats a single pass with a heavy hash computation.

## Bottleneck: Hidden Factors Inside the Bound

A correct Big-O class is necessary but not sufficient. Suppose two solutions
are both `O(n)`, yet one allocates a new array on every iteration and the other
reuses a buffer. Their asymptotics match, but the first may run slow because of
allocation and cache traffic. Similarly, an `O(n log n)` sort with expensive
comparisons can lose to counting over a small fixed key range.

There is also a subtle trap in average-case claims. A hash map lookup is
`O(1)` on average, but adversarial keys can collide and degrade one lookup to
`O(n)`; over `n` lookups the worst case becomes `O(n^2)`. When the problem
states adversarial tests or uses integers with a known pattern, verify that
the expected constant holds in the worst case or add a deterministic fallback.

Finally, watch for accidental nested scans. Searching for each element in a
list of `n` items with a linear search inside a loop turns an intended `O(n)`
algorithm into `O(n^2)`. Replacing the inner scan with a set, a sorted prefix,
or a running aggregate is the standard cure.

## Optimal: Count Before You Code

The optimal plan is a small checklist applied to every problem:

1. Read `n`, the value range, and the time limit.
2. Budget the operations: about `10^8` basic steps per second, fewer when
   memory traffic or library calls are heavy.
3. Pick a target complexity from the bound: `n <= 20` allows `2^n`; `n <= 500`
   allows `n^3`; `n <= 5,000` allows `n^2`; `n <= 2 * 10^5` calls for
   `O(n log n)` or `O(n)`; `n <= 10^18` requires `O(log n)` or `O(1)`.
4. Identify the dominant loop or query and prove that no inner operation
   exceeds the budget.
5. Check space as well: an `O(n^2)` table with `n = 5,000` needs 25 million
   entries and can exhaust memory even when time is not the issue.

The snippet for this lesson makes the curves concrete. Its stdin is a single
nonnegative integer `n` (up to around one million for 64-bit safety). It
computes `floor(log2 n)` by repeated halving, then prints the four counts
`floor(log2 n)`, `n`, `n * floor(log2 n)`, and `n * n` on one line separated
by spaces, ending with a newline. For `n = 0`, every count is zero; for
`n = 1`, the logarithm is zero. The implementations use 64-bit integers so the
quadratic column stays exact well beyond the ranges used in the tests.

## Code in Four Languages

All four snippets follow the same stdin/stdout contract: one integer `n` on
stdin, four space-separated integers on stdout, and a trailing newline. The
logarithm is computed by a portable halving loop rather than a floating-point
call, so `floor(log2 n)` is exact for every input.

- **C++20** (`solution.cpp`): `std::int64_t` with portable `<cstdint>` and
  `<iostream>` headers.
- **C17** (`solution.c`): `int64_t` with `SCNd64`/`PRId64` format macros.
- **Python 3.12+** (`solution.py`): integer-only arithmetic with type hints.
- **Java** (`Solution.java`): a single `public class Solution` using `long`.

C++20:

```cpp
static std::int64_t floor_log2(std::int64_t n) {
    std::int64_t lg = 0;
    while (n > 1) {
        n >>= 1;
        ++lg;
    }
    return lg;
}
```

C17:

```c
static int64_t floor_log2(int64_t n) {
    int64_t lg = 0;
    while (n > 1) {
        n >>= 1;
        ++lg;
    }
    return lg;
}
```

Python 3.12+:

```python
def floor_log2(n: int) -> int:
    lg = 0
    while n > 1:
        n >>= 1
        lg += 1
    return lg
```

Java:

```java
private static long floorLog2(long n) {
    long lg = 0;
    while (n > 1) {
        n >>= 1;
        lg++;
    }
    return lg;
}
```

## Dry Run: Reading the Table for n = 8

Run the snippet on `n = 8`.

1. `8 > 1`, shift right to `4`, `lg = 1`.
2. `4 > 1`, shift right to `2`, `lg = 2`.
3. `2 > 1`, shift right to `1`, `lg = 3`.
4. `1` is not greater than `1`, so the loop stops with `floor_log2(8) = 3`.
5. The remaining columns are `n = 8`, `n * lg = 24`, and `n * n = 64`.
6. Output: `3 8 24 64`.

Now double the input to `n = 16`. The logarithm becomes 4, the linear column
becomes 16, `n log n` becomes 64, and `n^2` becomes 256. The visible pattern is
the whole point of the analysis: each doubling adds one to the log factor,
doubles the linear factor, and quadruples the quadratic factor. If a judge
accepts `n = 8` in a blink, nothing about that says it accepts `n = 10^5` for
the quadratic implementation.

## Proof: Counting Loop Work Correctly

:::proof title="Why the dominant term describes the runtime"
Claim: Suppose an algorithm performs `a * n^2 + b * n + c` elementary steps
with positive constants `a, b, c`. Then its running time is `O(n^2)` and
`Omega(n^2)`, so it is `Theta(n^2)`.

For the upper bound, choose `n >= 1`. Since `b * n <= b * n^2` and `c <= c *
n^2`, the total is at most `(a + b + c) * n^2`, which gives `O(n^2)` with
constant `a + b + c`. For the lower bound, every term is nonnegative, so the
total is at least `a * n^2`, which gives `Omega(n^2)` with constant `a`.
Together the two bounds pin the growth at `Theta(n^2)`.

The same argument justifies ignoring lower-order terms in loop counts. A
single pass of `n` additions inside a loop that also runs `n` times gives
`n^2` work regardless of whether we add 1 or 7 operations per iteration. What
matters for the bound is the product of the loop trip counts.

Finally, nested loops do not always multiply. If the inner loop halves its
range each outer step (`n + n/2 + n/4 + ...`), the geometric series is bounded
by `2n`, so the whole structure is `O(n)`. Summing a geometric progression
uses the identity `sum_{k>=0} r^k = 1 / (1 - r)` for `0 <= r < 1`, which is
the same tool used later for amortized analysis.
:::

## Edge Cases and Common Mistakes

:::callout title="Where cost estimates go wrong"
- **Ignoring the input bound.** The same algorithm can be optimal for `n = 100`
  and unusable for `n = 10^5`. Read the largest allowed value before choosing
  an approach.
- **Adding complexities vs. multiplying them.** Two sequential loops over `n`
  items cost `O(n)`, not `O(n^2)`. A loop nested inside another loop usually
  multiplies the trip counts.
- **Confusing space with time.** An `O(n)` algorithm that allocates an `n` by
  `n` table still uses `O(n^2)` memory and can fail.
- **Treating `log n` as base-sensitive.** Inside Big-O the base changes only a
  constant factor, but in concrete counts `floor(log2 n)` and the natural
  logarithm differ by about 1.44; report the base you actually compute.
- **Overflowing the growth counts.** `n * n` in 32-bit arithmetic wraps for
  `n = 50,000`. Use 64-bit integers when computing comparison tables, and note
  that `n = 0` must not divide or loop forever.
- **Assuming a fast average is guaranteed.** Hash-based structures and
  randomized pivots need a worst-case check when inputs may be adversarial.
:::

## Practice

Open the **Sheet** tab and filter by the chapter `foundations/big-o-constraints`
or by difficulty and complexity tags to find problems whose input bounds force
a particular target complexity. After each attempt, write down the expected
operation count for the largest allowed `n` before running the local tests.

- Run the chapter's `tests.json` cases through the local runner and verify that
  changing `n` from 1,024 to 1,000,000 moves the quadratic column by six orders
  of magnitude.
- Take three of your previous solutions and annotate the dominant loop in each,
  then state the Big-O of time and space.
- Construct an input of size 100,000 where a linear search inside a loop would
  time out, and rewrite it with a hash set to make it pass.
- Explain why `n = 0` and `n = 1` both produce a zero logarithmic column in the
  snippet.
