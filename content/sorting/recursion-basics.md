---
title: Recursion Basics
volume: sorting
slug: sorting/recursion-basics
summary: Break problems into smaller calls and design base cases that always terminate.
est_minutes: 12
advanced: false
---

## Why Learn to Think Recursively

Recursion is a way of describing a computation in terms of smaller copies of
itself. Instead of tracking every loop variable by hand, you write two things:
a base case that answers the smallest inputs directly, and a recursive step
that transforms the current input into a simpler one and trusts the call to
answer it. The language runtime keeps a stack of active calls, each holding its
own arguments and local variables, and unwinds them as results return.

That model is the backbone of the divide-and-conquer sorting algorithms later
in this volume. Merge sort splits an interval into halves and merges their
answers; quick sort partitions around a pivot and recurses on the sides. Before
those, this chapter practices the mechanics on the greatest common divisor:
the Euclidean algorithm is one of the shortest recursive programs in computer
science, has a crisp base case, makes guaranteed progress every call, and
still teaches the call-stack picture you will reuse everywhere.

## Visual: Following the Call Stack

:::visualizer kind=recursion_tree title="Recursive GCD on 1071 and 462"
:::

The visualizer shows the recursion tree for `gcd(1071, 462)` across 13 steps.
Each box is a stack frame labeled with its arguments, and the highlighted frame
is the one currently executing. The connector from parent to child shows which
call created which frame, while the call-stack strip lists the active chain of
frames from the root down to the current call.

Watch the first argument hop into the second slot as the remainder takes over:
`gcd(1071, 462)` calls `gcd(462, 147)`, which calls `gcd(147, 21)`, which calls
`gcd(21, 0)`. The fourth frame immediately hits the base case because its
second argument is zero, so it returns `21`. Nothing else needs to be
computed: each waiting frame passes that same `21` back up the stack, turning
its state from active to returned as it finishes.

## Brute Force: Checking Divisors One by One

A direct definition of greatest common divisor handles zero inputs first and
then checks every candidate divisor of the remaining positive values:

```text
if a == 0:
    return b
if b == 0:
    return a
for d from min(a, b) down to 1:
    if a % d == 0 and b % d == 0:
        return d
return 1
```

The zero guards give the required `gcd(0, 0) = 0`, `gcd(0, 42) = 42`, and
`gcd(42, 0) = 42`, and ensure the loop only runs on positive inputs. The
answer is correct and easy to test, especially for small numbers. For two
positive inputs the cost is proportional to the smaller one: `O(min(a, b))`
checks in the worst case when the inputs are coprime, such as two consecutive
integers. For 64-bit values near a trillion, that loop can run a trillion
iterations for a pair whose true gcd is just one.

## Bottleneck: Linear Work in the Input Values

The divisor scan barely uses the arithmetic relationship between `a` and `b`.
It treats every candidate independently, even though one remainder operation
already exposes the shared structure. If you subtract multiples of `b` from
`a`, common divisors are unchanged: any number dividing both `a` and `b` also
divides `a - q * b`. Repeated subtraction is just division with remainder, and
the remainder is strictly smaller than `b`.

Reducing the problem to `gcd(b, a mod b)` shrinks the second argument fast.
The divisor loop ignores that reduction and pays linear time in the magnitude
of the inputs, which is the wrong cost model for large integers and also hides
the recursion pattern we want to practice.

## Optimal: Euclidean Recursion

The recursive Euclidean algorithm has a one-line base case and a one-line
recursive step:

```text
gcd(a, b):
    if b == 0:
        return a
    return gcd(b, a % b)
```

For nonnegative inputs, every call with `b > 0` produces `a % b < b`, so the
new second argument is strictly smaller than the old one. The sequence of
second arguments is a strictly decreasing sequence of nonnegative integers,
so it must reach zero, at which point the base case returns the current first
argument. No loop counter, accumulator, or extra storage is needed; each frame
only stores its two arguments until its child returns.

The number of calls is `O(log min(a, b))`. The classic worst case occurs when
consecutive Fibonacci numbers are passed in, because each remainder is the
previous Fibonacci number and the arguments shrink by roughly a factor of the
golden ratio per level. For 64-bit inputs the depth stays below a hundred
frames. Time is `O(log min(a, b))` and stack space is `O(log min(a, b))`.

## Code in Four Languages

The stdin contract is one line with two nonnegative integers `a` and `b`.
Output is their greatest common divisor as a single integer followed by a
newline. `gcd(0, 0)` is defined as `0`, and negative inputs are rejected with a
non-zero exit status in all four implementations.

- **C++20** (`solution.cpp`): `std::int64_t` arguments and a direct recursive
  helper; portable headers only.
- **C17** (`solution.c`): `int64_t` with `SCNd64`/`PRId64` conversions and the
  same helper function.
- **Python 3.12+** (`solution.py`): annotated `int` function over arbitrary
  precision integers, reading tokens from `sys.stdin.buffer`.
- **Java** (`Solution.java`): a single public class using `long` arguments and
  a private static recursive method.

The recursive core in C++20:

```cpp
static std::int64_t gcd(std::int64_t a, std::int64_t b) {
    if (b == 0) {
        return a;
    }
    return gcd(b, a % b);
}
```

C17:

```c
static int64_t gcd(int64_t a, int64_t b) {
    if (b == 0) {
        return a;
    }
    return gcd(b, a % b);
}
```

Python 3.12+:

```python
def gcd(a: int, b: int) -> int:
    if b == 0:
        return a
    return gcd(b, a % b)
```

Java:

```java
private static long gcd(long a, long b) {
    if (b == 0) {
        return a;
    }
    return gcd(b, a % b);
}
```

## Dry Run: `gcd(1071, 462)`

1. **Frame 1: `gcd(1071, 462)`.** The second argument is `462`, not zero.
   Compute `1071 % 462`: `462 * 2 = 924`, remainder `147`. Call
   `gcd(462, 147)` and pause this frame.
2. **Frame 2: `gcd(462, 147)`.** `147` is nonzero. `147 * 3 = 441`, so
   `462 % 147 = 21`. Call `gcd(147, 21)`.
3. **Frame 3: `gcd(147, 21)`.** `21` divides `147` exactly (`21 * 7 = 147`),
   so the remainder is `0`. Call `gcd(21, 0)`.
4. **Frame 4: `gcd(21, 0)`.** The second argument is zero, so the base case
   returns `21`. This frame is finished and pops off the call stack.
5. **Unwind.** Frame 3 returns `21`, frame 2 returns `21`, and frame 1 returns
   `21`. The final printed answer is `21`.

The trace records `13` steps: four calls, four base-case checks, one base
return, three unwinding returns, and the final result step. Only the deepest
frame evaluates a base return; every other frame simply forwards its child's
value.

## Proof: Invariant and Termination

:::proof title="Why the recursive GCD is correct and always finishes"
Claim: for all integers `a >= 0` and `b >= 0`, the function returns a common
divisor of `a` and `b` that is divisible by every other common divisor, and it
terminates.

First, the key identity: for `b > 0`, let `r = a mod b`, so `a = q * b + r`
for some integer `q`. Any integer `d` dividing both `a` and `b` divides
`a - q * b = r`, so `d` divides `b` and `r`. Conversely, any `d` dividing `b`
and `r` divides `q * b + r = a`, so it divides `a` and `b`. Therefore the
common divisors of `(a, b)` and `(b, r)` are identical sets, and their greatest
common divisors are equal: `gcd(a, b) = gcd(b, a mod b)`.

Base case: when `b == 0`, every divisor of `a` divides `a` and `0`, and `a`
itself divides both, so `gcd(a, 0) = a`. This matches the returned value,
including `gcd(0, 0) = 0`, which is the convention used here.

Recursive step: for `b > 0`, by the identity the answer equals
`gcd(b, a mod b)`, which is exactly what the recursive call computes. By
induction on the number of remaining calls, the returned value is the correct
gcd.

Termination: each recursive call has second argument `a mod b`, which satisfies
`0 <= a mod b < b`. Thus the second argument strictly decreases on every call
while staying nonnegative, so after finitely many steps it must equal zero and
the base case triggers.
:::

## Edge Cases and Common Mistakes

:::callout title="Recursion traps to check early"
- **Base case checks the wrong argument.** `if (a == 0) return b;` also works
  for positive pairs, but the standard invariant lives on the second argument
  `b == 0`. Pick one base case and make sure the recursive call reduces exactly
  that argument.
- **Wrong recursive arguments.** Writing `gcd(a - b, b)` without a base guard
  can loop forever when `a` is smaller than `b` or when both are zero. Using
  `a % b` guarantees strict decrease of the second argument.
- **Negative inputs.** Remainder behavior with negative numbers differs by
  language. Reject negatives or normalize with absolute values before
  recursing so all four implementations agree.
- **Missing zero handling.** Both `gcd(0, 0)` and `gcd(42, 0)` must work; test
  both orders of zero and nonzero arguments.
- **Deep recursion on huge inputs.** Euclidean recursion is only logarithmic
  in depth, so the stack stays tiny, unlike naive recursion such as Fibonacci
  that can allocate exponential calls.
- **Integer width.** Values near a trillion exceed 32-bit integers. Use
  `int64_t`, `long`, or Python `int` consistently in all four snippets.
:::

## Practice

Open the **Sheet** tab and filter by the `recursion-basics` tag for warm-up
exercises on base cases, call trees, and unwinding.

- Rewrite the same Euclidean algorithm as a loop that reuses two variables and
  confirm both versions print the same answers on `tests.json`.
- Add a helper `lcm(a, b)` computed as `a / gcd(a, b) * b`, placing the
  division before the multiplication to limit growth.
- Trace `gcd(17, 13)` by hand and count the frames; explain why coprime inputs
  are a good check for the recursion depth.
- Implement a recursive power function and identify which argument shrinks in
  each call.
- List three bugs that can break a recursive function (missing base case, no
  progress, wrong combine) and give a one-line example of each.
