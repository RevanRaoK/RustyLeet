---
title: Monotonic Stack
volume: stacks
slug: stacks/monotonic-stack
summary: Maintain ordered candidates to find next greater or smaller elements in one pass.
est_minutes: 18
advanced: false
---

## Why Monotonic Stacks Exist

Many sequence questions ask about the nearest future element that is larger or
smaller than the current one. Examples include next greater element, daily
temperatures, largest rectangle in a histogram, trapping rain water, and
stock-span calculations. A nested scan answers each position independently and
repeats the same comparisons over and over.

A monotonic stack keeps only the unresolved positions that are still plausible
candidates. Depending on the variant, the stack's values are strictly
decreasing or strictly increasing from bottom to top. When a new value arrives,
it resolves every smaller (or larger) candidate on top of the stack, popping
them permanently. Each index enters and leaves the stack at most once, so the
whole scan is linear even though it contains a nested loop.

## Visual: Resolving the Next Greater Element

:::visualizer kind=array_1d title="Next greater element with a decreasing-index stack"
:::

The bars are the input `[2, 1, 2, 4, 3]`. The blue `i` badge tracks the
current index. The dashed comparison pair links the current index to the stack
top being tested, and the lower `aux` row shows the values currently held in
the index stack from bottom to top.

At index 0 value 2 the stack is empty, so index 0 is pushed. At index 1 value
1, the top value 2 is not smaller, so index 1 is also pushed. At index 2 value
2, the top value 1 is smaller and gets popped with next greater value 2; the
next comparison against value 2 fails because equals does not resolve under a
strictly-greater rule. At index 3 value 4, both stacked values 2 and 2 are
smaller, so they pop and resolve to 4. The final stack holds indices whose
answer is `-1`. The output is `4 2 4 -1 -1`.

## Brute Force: Scan Right for Each Position

For every index `i`, walk `j` from `i + 1` to `n - 1` until `a[j] > a[i]`.
If such a `j` exists, record `a[j]`; otherwise record `-1`.

```text
for i in 0 .. n - 1:
    result[i] = -1
    for j in i + 1 .. n - 1:
        if a[j] > a[i]:
            result[i] = a[j]
            break
```

This uses `O(1)` extra space and is easy to reason about. Its worst case is
`O(n^2)`: a strictly decreasing array makes every inner search run to the end,
and an array of equal values does the same because equals never satisfies
`a[j] > a[i]`.

## Bottleneck: Repeating the Same Losing Comparisons

The quadratic behavior comes from comparing the same later elements against
many earlier positions. When index `i` is still waiting for a greater value,
and a later index `k` arrives with `a[k] >= a[i]`, the candidate represented by
`i` is dominated for every future step: `k` is closer to the future and at
least as large. A stack of unresolved indices in decreasing value order
captures exactly those undominated candidates.

When processing `a[i]`, every stack top with a strictly smaller value finally
sees its first greater element, which is `a[i]`. Pop it and write `a[i]` into
its answer slot. Stop when the stack is empty or the top value is greater than
or equal to `a[i]`. Then push `i` itself. The stack values remain decreasing
from bottom to top, and the leftover entries never found a greater element, so
their slots keep `-1`.

## Optimal: One Pass With a Decreasing Stack

```text
result = array of -1 of length n
stack = empty stack of indices
for i in 0 .. n - 1:
    while stack not empty and a[stack.top] < a[i]:
        result[stack.pop] = a[i]
    stack.push(i)
```

Each index is pushed exactly once and popped at most once. Every loop iteration
either pushes one index or removes one, so the total number of operations is
`O(n)` time with `O(n)` worst-case auxiliary space for the stack. The answer
array takes `O(n)` as well.

The comparison direction selects the variant. To find the next smaller element
instead, pop while `a[stack.top] > a[i]`. To handle "next greater or equal",
change the strict comparison to `<=`. For previous greater or smaller elements,
scan from right to left with the same loop. The stack always holds indices in
the order they will be resolved, and each new element resolves a suffix of it.

## Code in Four Languages

Each snippet reads `n`, then `n` space-separated integers, and prints the next
strictly greater value for every position, using `-1` when none exists. Output
is on one line separated by spaces with a trailing newline; `n = 0` prints only
the newline.

- **C++20** (`solution.cpp`): two `std::vector` arrays plus a
  `std::vector<std::size_t>` stack of indices.
- **C17** (`solution.c`): `malloc` for values, result, and the index stack,
  with `top` as a `size_t` count and one cleanup path.
- **Python 3.12+** (`solution.py`): lists and a `stack` list of indices using
  `append` and `pop`.
- **Java** (`Solution.java`): `long[]` values and result, `int[] stack` with an
  integer `top` count.

The core loop in C++20 and Java:

C++20:

```cpp
for (std::size_t i = 0; i < static_cast<std::size_t>(n); ++i) {
    while (!stack.empty() && values[stack.back()] < values[i]) {
        result[stack.back()] = values[i];
        stack.pop_back();
    }
    stack.push_back(i);
}
```

Java:

```java
for (int i = 0; i < n; i++) {
    while (top > 0 && values[stack[top - 1]] < values[i]) {
        result[stack[top - 1]] = values[i];
        top--;
    }
    stack[top++] = i;
}
```

C17 keeps the top as a count into a preallocated array:

```c
size_t top = 0;
for (size_t i = 0; i < count; ++i) {
    while (top > 0 && values[stack[top - 1]] < values[i]) {
        result[stack[top - 1]] = values[i];
        --top;
    }
    stack[top++] = i;
}
```

Python mirrors it with a simple list:

```python
for i in range(n):
    while stack and values[stack[-1]] < values[i]:
        result[stack.pop()] = values[i]
    stack.append(i)
```

## Dry Run: Next Greater for `[2, 1, 2, 4, 3]`

Initialize `result = [-1, -1, -1, -1, -1]` and an empty index stack.

1. **i = 0, value 2.** Stack empty, nothing to pop. Push 0. Stack: `[0]`.
2. **i = 1, value 1.** Top is index 0 with value 2; `2 < 1` is false. Push 1.
   Stack: `[0, 1]`, values `[2, 1]`.
3. **i = 2, value 2.** Top index 1 has value 1; `1 < 2` is true, so pop 1 and
   set `result[1] = 2`. New top index 0 has value 2; `2 < 2` is false. Push 2.
   Stack: `[0, 2]`, values `[2, 2]`.
4. **i = 3, value 4.** Top index 2 value 2 `< 4`: pop 2, `result[2] = 4`.
   Top index 0 value 2 `< 4`: pop 0, `result[0] = 4`. Stack empty. Push 3.
   Stack: `[3]`.
5. **i = 4, value 3.** Top index 3 value 4; `4 < 3` is false. Push 4.
   Stack: `[3, 4]`, values `[4, 3]`.
6. **Finish.** Indices 3 and 4 remain on the stack, so their result stays `-1`.
   Output: `4 2 4 -1 -1`.

Notice that equal values do not resolve each other. The two 2s at indices 0
and 2 both resolve at the 4 at index 3, and both rest in the stack until then.

## Proof: Correctness of the Monotonic Stack

:::proof title="Each popped index gets its first strictly greater value"
Claim: whenever an index `k` is popped while processing index `i`, `a[i]` is
the first value to the right of `k` that is strictly greater than `a[k]`, and
every index popped or left on the stack obeys the decreasing-value invariant
from bottom to top.

At the start of iteration `i`, the stack contains indices `k < i` whose next
strictly greater element has not yet appeared, in increasing index order with
values non-increasing from bottom to top. Every value between `k` and `i - 1`
is at most `a[k]`, because if a later value had exceeded `a[k]`, `k` would have
been popped during that earlier iteration.

When `a[stack.top] < a[i]`, none of the values processed between that index
`k` and `i` exceeded `a[k]`, while `a[i]` now does. Therefore `i` is the very
first index to the right of `k` with a greater value, and storing `a[i]` in
`result[k]` is correct. The pop loop removes every top whose value is below
`a[i]`; the next top, if any, has value at least `a[i]`, so pushing `i` keeps
values non-increasing from bottom to top.

Indices that remain on the stack after the final iteration never encountered a
greater value to their right, so their initialized `-1` is correct. Every
index is pushed once when the loop reaches it and removed at most once, so the
loop runs in `O(n)` total operations and the invariant and answer are correct.
:::

## Edge Cases and Common Mistakes

:::callout title="Monotonic stack pitfalls"
- **Wrong inequality on duplicates.** Using `<=` instead of `<` makes equal
  values resolve one another, returning the next greater-or-equal instead of
  the next strictly greater element. Pick the comparison that matches the
  problem statement.
- **Storing values instead of indices.** To write answers at the original
  positions you need the index, not only the value; storing values loses where
  the answer belongs.
- **Dereferencing an empty stack.** Always check `stack` is non-empty before
  reading the top in the while condition.
- **Reversing the scan direction.** Next greater scans left to right; previous
  greater scans right to left. Mixing directions returns the wrong side.
- **Forgetting the default answer.** Initialize every result to `-1` (or the
  problem's sentinel) so unresolved indices have a valid output.
- **Empty input formatting.** For `n = 0` print only the newline, not a stray
  space.
- **Negative and equal values.** The algorithm compares numeric order only;
  negative values and repeated values work as long as the comparison operator
  is strict and the initialization sentinel does not clash with a real value.
:::

## Practice

Filter the **Sheet** tab by `stacks/monotonic-stack` for next-greater,
histogram, and span problems. Then work through:

- Test all eight cases in `tests.json`: empty, single, monotone increasing and
  decreasing, duplicates, negatives, and a mixed sequence.
- Adapt the four solutions to compute the next smaller element instead and
  confirm the comparison flips to `>`.
- Compute daily temperature waits: for each day, how many days until a strictly
  warmer temperature appears. Reuse the same stack but store day counts.
- Solve the largest rectangle in a histogram with a sentinel height of zero at
  both ends of the stack scan.
- Explain why each index is pushed and popped at most once, giving `O(n)` total
  work despite the nested `while` loop.
