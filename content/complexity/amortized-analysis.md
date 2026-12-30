---
title: Amortized Analysis
volume: complexity
slug: complexity/amortized-analysis
summary: Average work over a sequence of operations to explain structures that occasionally pay a large cost.
est_minutes: 14
advanced: false
---

## Why Amortized Analysis Exists

Some data structures are wonderful most of the time and terrible once in a
while. A dynamic array that doubles its storage on overflow is the classic
example: appending is trivial until the buffer fills, then the structure
allocates a larger block and copies every existing element. If you look only at
the worst single append, its cost is `O(n)`. That number is true yet misleading:
you cannot trigger a full copy on every append, because after a resize the
buffer has plenty of free slots.

Amortized analysis makes that intuition precise. Instead of asking "what is
the worst cost of one operation?", it asks "what is the average cost per
operation over any sequence of `m` operations, even when an adversary chooses
the sequence?" When the answer is bounded, we write the amortized complexity.
The bound applies to the total sequence cost, not to a probabilistic
assumption about random inputs.

This tool matters because many everyday structures rely on occasional expensive
rebuilds: dynamic arrays, hash tables with rehashing, union-find with path
compression, and binary counters with carries. Understanding amortization lets
you defend `O(1)` claims for those operations instead of hand-waving.

## Visual: Appending Eight Values to a Growing Buffer

:::visualizer kind=array_1d title="Doubling capacity on overflow"
:::

The visualizer pushes values `1` through `8` into an initially empty array.
Each step shows the current capacity slots; filled slots hold their stored
values and unused slots hold `0`. The pointer `i` marks the newest element,
`cap` marks the last slot of the current capacity, and the auxiliary strip
records the copy cost paid by each resize so far.

Watch the resize steps. The first push grows capacity from `0` to `1` at no
copy cost. The second push grows `1` to `2` and copies one element; the third
push grows `2` to `4` and copies two; the fifth push grows `4` to `8` and
copies four. By the eighth push the total number of copied elements is `0 + 1
+ 2 + 4 = 7`, while eight pushes have happened. Every stored element has been
copied on average less than once.

## Brute Force: Grow by One Each Time

The simplest way to implement an unbounded array is to allocate exactly one
more slot whenever the current buffer is full, copying everything across. It is
easy to write and has no wasted capacity. Its cost, however, compounds: the
`k`-th push copies `k - 1` elements, so `n` pushes perform

`0 + 1 + 2 + ... + (n - 1) = n * (n - 1) / 2 = O(n^2)`

copies in total. For `n = 10,000` that is roughly fifty million copies, and for
`n = 100,000` it is five billion. The single-operation view hides the problem
because every push except a rare expensive one is cheap, while the aggregate is
quadratic.

A second common attempt is to double capacity but forget to copy the old
values, or to allocate a fresh array of size `n + 1` inside a function and
lose the old buffer. Correctness and total cost both matter.

## Bottleneck: How Often Expensive Resizes Happen

The reason growing by one is slow is the frequency of resizing: a resize happens
on every push once the array is full, so the copied prefix grows with each new
element. The fix is to buy slack at each resize. When the buffer fills, double
its capacity instead of adding one slot. Now after a resize there are `k` free
slots, enough to absorb `k` cheap pushes before the next expensive one arrives.

The expensive resizes happen at sizes `1, 2, 4, 8, 16, ...`. Between two
consecutive resizes the capacity doubles, so the number of resizes over `n`
pushes is only `O(log n)`, and each element is copied only a small number of
times across the entire lifetime of the structure. That is the key shift: rare
large payments replace frequent medium payments.

## Optimal: Doubling Capacity and Charging Each Push

With capacity doubling, consider `n` pushes starting from an empty array.
Resizes occur when the size reaches a power of two. At a resize from capacity
`c` to `2c`, the copy costs `c` for `c = 0, 1, 2, 4, ...`. The largest copy is
less than the current number of pushes, and the total copies across all resizes
is a geometric series bounded by the final capacity, which is less than `2n`.
Total work including the writes is therefore less than `3n`, giving an
amortized cost of at most 3 units per push, or `O(1)`.

The snippet for this chapter simulates exactly this policy. Its stdin is a
single nonnegative integer `n`; negative values are treated as zero. It starts
with capacity 0 and size 0, pushes `n` values with capacity doubling, and
prints two integers on one line: the final capacity and the total number of
elements copied during resizes. For `n = 0` the output is `0 0`. The four
implementations all use 64-bit integers and compute the counts with the same
loop, so the outputs match byte for byte.

## Code in Four Languages

The protocol is one integer `n` on stdin and `capacity copies` on stdout. Each
implementation tracks `capacity`, `size`, and `copies`; when `size` reaches
`capacity`, capacity becomes `1` from zero or doubles, and the existing `size`
elements are charged to `copies`.

- **C++20** (`solution.cpp`): `std::int64_t` counters and a plain `for` loop.
- **C17** (`solution.c`): `int64_t` with `SCNd64` and `PRId64`.
- **Python 3.12+** (`solution.py`): annotated `main`, integer arithmetic.
- **Java** (`Solution.java`): a single `public class Solution` with `long`.

C++20:

```cpp
for (std::int64_t push = 0; push < n; ++push) {
    if (size == capacity) {
        if (capacity == 0) {
            capacity = 1;
        } else {
            copies += size;
            capacity *= 2;
        }
    }
    ++size;
}
```

C17:

```c
for (int64_t push = 0; push < n; ++push) {
    if (size == capacity) {
        if (capacity == 0) {
            capacity = 1;
        } else {
            copies += size;
            capacity *= 2;
        }
    }
    ++size;
}
```

Python 3.12+:

```python
for _ in range(n):
    if size == capacity:
        if capacity == 0:
            capacity = 1
        else:
            copies += size
            capacity *= 2
    size += 1
```

Java:

```java
for (long push = 0; push < n; push++) {
    if (size == capacity) {
        if (capacity == 0) {
            capacity = 1;
        } else {
            copies += size;
            capacity *= 2;
        }
    }
    size++;
}
```

## Dry Run: Five Pushes

Run the simulation for `n = 5`.

1. Push 1: `size = 0 = capacity`, capacity becomes 1, no copy. `size = 1`.
2. Push 2: `size = 1 = capacity`, copies `1`, capacity becomes 2. `size = 2`.
   Total copies: 1.
3. Push 3: `size = 2 = capacity`, copies `2`, capacity becomes 4. `size = 3`.
   Total copies: 3.
4. Push 4: `size = 3 < 4`, no resize. `size = 4`.
5. Push 5: `size = 4 = capacity`, copies `4`, capacity becomes 8. `size = 5`.
   Total copies: 7.
6. Output: `8 7`.

For four pushes (`n = 4`) the output is `4 3`, while for five pushes
(`n = 5`) it is `8 7`: the copying policy does not change, but the fifth push
crosses a power-of-two boundary and doubles capacity. For `n = 1024` the capacity lands exactly on 1024 with 1023
total copies, matching the geometric sum `1 + 2 + ... + 512`.

## Proof: The Aggregate Method

:::proof title="At most 3 units of work per push"
Claim: Starting from capacity 0 and size 0, `n` pushes with capacity doubling
perform at most `3n` units of work, where writing a pushed value and copying a
value each count as one unit.

Let `k` be the final capacity after `n` pushes. For `n = 0` the total work is
zero. For `n > 0`, capacity takes the values `1, 2, 4, ..., k` over the run,
where `k < 2n` because capacity is at most the smallest power of two not less
than `n`, and for `n >= 2` that power of two is strictly less than `2n`
(checking `n = 1` separately gives `k = 1 < 2`).

Each resize copies every currently stored element. The copies happen when the
size is `1, 2, 4, ..., k/2` (the first resize from 0 to 1 copies nothing). Thus
the total number of copies is

`1 + 2 + 4 + ... + k/2 = k - 1 < 2n`.

Adding the `n` writes performed by the pushes themselves, the total work over
the whole sequence is less than `n + 2n = 3n`. Dividing the total work by `n`
operations gives an amortized cost of less than 3 units per push, which is
`O(1)`.

The bound is worst-case over all sequences: every adversarial choice of `n`
pushes triggers the same resizes, because the policy depends only on size.
This is stronger than an average over random inputs. A potential method proof
can also be built by defining the potential as twice the size minus the
capacity; the amortized cost of each push is then at most 3, and the potential
stays nonnegative.
:::

## Edge Cases and Common Mistakes

:::callout title="Amortization traps"
- **Charging the resize to one operation.** The worst-case cost of a single
  push is still `O(n)`; only the average over a sequence is `O(1)`. State which
  guarantee you mean.
- **Growing by a small constant.** Doubling gives `O(1)` amortized; adding a
  fixed `+10` slots gives `O(n)` amortized per push for large `n` because the
  number of resizes is linear. Growth must be multiplicative.
- **Shrinking too aggressively.** If you halve capacity when size drops below
  half, alternating pushes and pops can thrash between resize and un-resize.
  Shrink only at a lower threshold, such as a quarter of capacity.
- **Zero initial capacity.** Decide how a resize from capacity 0 behaves; the
  code here grows to 1 without copying anything, and `n = 0` must output
  `0 0`.
- **Overflow in fixed-width types.** The capacity can double past the input
  count, so keep it in 64-bit integers and avoid a `size * 2` overflow check
  that wraps.
- **Confusing memory wasted with time saved.** Doubling leaves up to half the
  buffer unused; that is the memory price for `O(1)` amortized appends.
:::

## Practice

Open the **Sheet** tab and filter by the chapter
`complexity/amortized-analysis` or by tags covering dynamic arrays, stacks,
and union-find to find problems where an occasional rebuild is hidden inside a
fast operation. After solving each problem, write the aggregate cost over `n`
operations rather than only the best-case single step.

- Run the chapter's `tests.json` cases through the local runner and check that
  `n = 1024` outputs `1024 1023`.
- Modify the snippet to simulate growth by a constant `+4` and compare the
  copy counts for `n = 100`.
- Explain why halving capacity immediately whenever size drops to half can
  cause a sequence of operations to cost `O(n)` each in the worst case.
- Prove that a binary counter incrementing `n` times flips `O(n)` bits in
  total.
- Design a queue built from two stacks and analyze the amortized cost of
  enqueue and dequeue over `n` operations.
