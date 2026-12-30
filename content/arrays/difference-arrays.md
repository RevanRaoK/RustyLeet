---
title: Difference Arrays
volume: arrays
slug: arrays/difference-arrays
summary: Batch many range updates and recover final values with one sweep.
est_minutes: 15
advanced: false
---

## Why Difference Arrays Exist

Prefix sums turn many *reads* of ranges into constant-time work. Difference
arrays are the mirror image for *writes*: apply many "add `delta` to every
element of `[l, r)`" operations, then materialize the final array once. Think
of booking systems that apply thousands of interval adjustments before
printing a schedule, or graphics buffers that accumulate brush strokes over
large spans.

Updating every cell of every range directly is `O(q * n)` in the worst case.
A difference array compresses each range update into **two point updates**,
letting all `q` updates finish in `O(q)` time, followed by a single linear
prefix-sum sweep to recover the answers. The catch is that queries can only be
answered after the full sweep — this is an offline, batch technique.

The same representation has a second, equally useful reading: given a static
array, its difference array captures *how much the value changes* from one
index to the next. Accumulating changes rebuilds values, just like a prefix
sum rebuilds totals.

## Visual: Two Marks per Range Update

:::visualizer kind=array_1d title="Range additions through a difference array"
:::

The trace starts from `[1, 2, 3, 4, 5, 6]` and applies three updates:
`[1, 4) + 5`, `[0, 2) - 2`, and `[3, 6) + 1`. The upper row shows the array.
The lower `aux` strip is the difference array `diff` of length `n + 1`; the
last cell is a sentinel that lets an update ending at `n` recorded without
special cases. First each `diff[i]` is initialized to `a[i] - a[i - 1]` (with
`diff[0] = a[0]`). Each update then emits two point steps: add `delta` at
index `l`, and subtract `delta` at index `r`.

Watch the middle update `[0, 2) - 2`. It lowers `diff[0]` by 2 and raises
`diff[2]` by 2, because subtracting a negative delta adds. Nothing between
index 0 and index 2 is touched. During the final six sweep steps the running
total is added to `diff[i]` and written into `a[i]`, yielding
`[-1, 5, 8, 10, 6, 7]`.

## Brute Force: Touch Every Cell in Every Range

The literal implementation loops over each range update:

```text
for each update (l, r, delta):
    for i from l to r - 1:
        a[i] += delta
```

This is simple and correct, and it is the right choice when there are only a
handful of updates. Its cost is proportional to the total length of all
ranges. One update covering the whole array costs `n`; a thousand such updates
cost `1000 * n`. For `n = 100,000` and `q = 100,000` full-range updates that
is ten billion additions, even though the final answer only needs a hundred
thousand numbers.

## Bottleneck: Rewriting the Same Span

The brute-force loop repeats the same work for elements that receive identical
increments. If every update starts and ends at boundaries, then all elements
between two boundaries share the same history of additions. We only need to
record where the change *starts* and where it *stops*, not a full copy at each
position.

That observation is exactly a difference array. Adding `delta` on `[l, r)`
means "from index `l` onward, remember `+delta`" and "from index `r` onward,
forget `delta`". Storing the start and stop as point modifications on `diff`
costs `O(1)` per update. Recovering `a[i]` then means summing `diff[0..i]`, so
one prefix pass of `O(n)` finishes everything.

## Optimal: Mark the Boundaries, Then Sweep

Two phases cover all updates:

1. **Initialize** `diff` of length `n + 1` with zeros. Encode the initial
   array by setting `diff[0] = a[0]` and `diff[i] = a[i] - a[i - 1]` for
   `1 <= i < n`. (If the initial array is all zeros, this step is just zeros.)
2. **Apply** each update `(l, r, delta)` with `diff[l] += delta` and
   `diff[r] -= delta`. The `r` index may equal `n`, which is why `diff` has an
   extra cell.
3. **Sweep** with `running = 0`; for each `i` from `0` to `n - 1`, set
   `running += diff[i]` and `a[i] = running`.

Complexity: `O(n + q)` time and `O(n)` extra space. With zero-based half-open
ranges every update is valid when `0 <= l <= r <= n`; an empty update `l == r`
modifies the same cell twice and cancels itself, so no special case is needed.

If the initial array is all zeros, step 1 shrinks to an allocation. The same
technique works for 2D matrices (a 2D difference grid with four corner marks
per rectangle) and for counting intervals (add 1 to each range, then sweep to
find the coverage count at each position).

## Code in Four Languages

Input is token-based: `n`, then `n` initial integers (none when `n = 0`), then
`q`, then `q` triples `l r delta` with zero-based half-open `[l, r)`. Output
is the final array on one line separated by single spaces; an empty array
prints just a newline. Every arithmetic operation uses 64-bit integers so
accumulated deltas cannot overflow 32 bits.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` and portable headers.
- **C17** (`solution.c`): `calloc` for the zeroed difference array, explicit
  `free` on every path, and `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): annotated lists and integer indices.
- **Java** (`Solution.java`): `long[]` arrays inside one `public class
  Solution`.

The two update marks and the sweep:

C++20:

```cpp
for (std::size_t k = 0; k < q; ++k) {
    std::size_t l = 0, r = 0;
    std::int64_t delta = 0;
    std::cin >> l >> r >> delta;
    diff[l] += delta;
    diff[r] -= delta;
}
std::int64_t running = 0;
for (std::size_t i = 0; i < n; ++i) {
    running += diff[i];
    a[i] = running;
}
```

C17:

```c
diff[l] += delta;
diff[r] -= delta;

int64_t running = 0;
for (size_t i = 0; i < n; ++i) {
    running += diff[i];
    a[i] = running;
}
```

Python 3.12+:

```python
for _ in range(q):
    l = int(data[pos])
    r = int(data[pos + 1])
    delta = int(data[pos + 2])
    pos += 3
    diff[l] += delta
    diff[r] -= delta
running = 0
for i in range(n):
    running += diff[i]
    values[i] = running
```

Java:

```java
for (int k = 0; k < q; k++) {
    int l = Integer.parseInt(tokens.get(pos++));
    int r = Integer.parseInt(tokens.get(pos++));
    long delta = Long.parseLong(tokens.get(pos++));
    diff[l] += delta;
    diff[r] -= delta;
}
long running = 0;
for (int i = 0; i < n; i++) {
    running += diff[i];
    a[i] = running;
}
```

## Dry Run: Three Overlapping Updates

Start from `a = [1, 2, 3, 4, 5, 6]` with `n = 6`.

1. **Encode the array.** `diff[0] = 1`; then differences are all `1`:
   `diff = [1, 1, 1, 1, 1, 1, 0]`. The trailing `diff[6]` starts at zero.
2. **Update `[1, 4) + 5`.** `diff[1]` becomes `1 + 5 = 6`; `diff[4]` becomes
   `1 - 5 = -4`. `diff = [1, 6, 1, 1, -4, 1, 0]`.
3. **Update `[0, 2) - 2`.** `diff[0]` becomes `1 - 2 = -1`; `diff[2]` becomes
   `1 - (-2) = 3`. `diff = [-1, 6, 3, 1, -4, 1, 0]`.
4. **Update `[3, 6) + 1`.** `diff[3]` becomes `1 + 1 = 2`; `diff[6]` becomes
   `0 - 1 = -1`. `diff = [-1, 6, 3, 2, -4, 1, -1]`.
5. **Sweep.** Running totals are `-1`, `5`, `8`, `10`, `6`, `7`. The final
   array is `[-1, 5, 8, 10, 6, 7]`.

To check one position by hand, index 3 receives `+5` from the first update and
`+1` from the third, so `4 + 5 + 1 = 10`. The trace records 20 steps: one
allocation, six initialization steps, six point-mark steps, six sweep steps,
and one completion step.

## Proof: Correctness of Boundary Marks

:::proof title="Invariant of the difference array"
Claim: after all updates, define `F(k) = sum(diff[0..k])`. For every
`0 <= i < n`, the sweep writes `a[i] = original[i] + sum of deltas of all
updates (l, r, d) with l <= i < r`.

Base encoding: the initialization sets `diff[0] = original[0]` and
`diff[i] = original[i] - original[i - 1]` for `i >= 1`. Telescoping the prefix
sum gives `sum(diff[0..i]) = original[i]`: the intermediate terms cancel in
pairs.

Effect of an update: adding `delta` to `diff[l]` and subtracting it from
`diff[r]` changes any prefix sum `F(i) = sum(diff[0..i])` by:

- `+delta` when `i >= l` and `i < r` (only the `l` mark is inside),
- `+delta - delta = 0` when `i >= r` (both marks are inside),
- `0` when `i < l` (neither mark is inside).

Thus an update changes exactly the positions `i` in `[l, r)` by `delta`, and
leaves every other position unchanged. Since the extra cell at index `n` is
never read by the sweep over `0..n-1`, updates with `r = n` are harmless.
Combining the initial encoding with all updates by induction on the number of
updates proves the final values. Empty updates `l == r` add and subtract at
the same cell, a net zero change, which matches an empty range.
:::

## Edge Cases and Common Mistakes

:::callout title="Difference-array pitfalls"
- **Array too short.** Allocate `n + 1` cells. Forgetting the extra slot makes
  an update ending at `r = n` write out of bounds in C and C++, or raise an
  index error in Java and Python.
- **Inclusive ranges.** The protocol uses half-open `[l, r)`. If the source
  problem uses inclusive `[l, r]`, record the stop at `r + 1` instead.
- **Forgetting sign on subtraction.** With a negative `delta`, the stop mark
  is `diff[r] -= delta`, which *adds* the magnitude. Writing
  `diff[r] = -delta` overwrites earlier marks instead of accumulating them.
- **Applying updates immediately.** The difference array stores pending
  changes. Answering queries before the sweep reads raw differences, not
  values.
- **Mixing with an initial array.** If the input starts nonzero, encode it as
  differences first (or equivalently add its difference array to `diff`).
  Otherwise the sweep overwrites the original values.
- **32-bit overflow.** Many deltas on a large range can push values past
  `2^31 - 1`. Use `int64_t`/`long`/Python `int` throughout.
- **Empty array.** For `n = 0`, `diff` has length 1 and the sweep runs zero
  times; output a single newline and free both buffers in C.
- **Internal zero within output.** A sampled non-negative delta can make one
  element zero while its neighbors stay positive. Zero is not a terminator;
  keep printing every position.
:::

## Practice

Open the **Sheet** tab and filter by chapter `arrays/difference-arrays` or tags
such as `difference-array` and `range-update`.

- Reproduce the algorithm in all four languages and run the seven cases in
  `tests.json`, paying attention to empty updates and 64-bit values.
- Solve "corporate flight bookings" style problems by marking each booking
  interval once and sweeping once.
- Generalize to a 2D difference grid: a rectangle adds a mark at four corners,
  and a 2D prefix sum recovers the final matrix.
- Build an offline "number of overlapping intervals" report: add `+1` at each
  start and `-1` after each end, then sweep to obtain coverage counts.
- Explain why the technique is offline and why online point queries would
  need a different structure such as a Fenwick tree.
