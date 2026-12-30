---
title: Number Theory
volume: math
slug: math/number-theory
summary: Work with divisibility, primes, sieve tables, and greatest common divisors.
est_minutes: 15
advanced: false
---

## Why Number Theory Shows Up Everywhere

Divisibility questions hide inside many algorithmic problems even when the
statement never mentions primes. Two cycles align after how many steps? That is
a least common multiple. Can a set of item sizes fill a container exactly? That
is a greatest common divisor question. Fraction reductions, modular periods,
and rational approximations all lean on the same core facts about integers.

The central tool is the greatest common divisor, or gcd: the largest positive
integer dividing both inputs. Computing it naively looks like it might require
scanning down from the smaller number, which is slow for large inputs. Euclid's
algorithm reduces the problem to a much smaller pair in one cheap step and
finishes in logarithmic time. Understanding why that reduction preserves the
gcd is a rehearsal for the sort of invariant proof used throughout algorithm
design.

This lesson also connects gcd to lcm, the least common multiple, and shows how
to combine them without overflowing fixed-width integers. Later sections point
toward prime tables and extended Euclidean methods that build on the same base.

## Visual: Euclid's Algorithm as a Call Chain

:::visualizer kind=recursion_tree title="Euclid's algorithm on gcd(144, 89)"
:::

The visualizer traces `gcd(144, 89)` as a chain of recursive calls. Each frame
shows `gcd(a, b)`; the active call is highlighted and the stack follows the
single chain of remainders. There is no branching because each call makes
exactly one recursive call, but the chain length is the interesting part.

Starting from `gcd(144, 89)`, `144 mod 89 = 55`, so the next call is `gcd(89,
55)`. Then `89 mod 55 = 34`, `55 mod 34 = 21`, `34 mod 21 = 13`, `21 mod 13 =
8`, `13 mod 8 = 5`, `8 mod 5 = 3`, `5 mod 3 = 2`, `3 mod 2 = 1`, `2 mod 1 =
0`, and finally `gcd(1, 0)` hits the base case and returns 1. All eleven frames
return 1 as the call chain unwinds. The remainders shrink like a Fibonacci
sequence, which is the worst case for Euclid: consecutive Fibonacci numbers
force the longest chain for their size.

## Brute Force: Scan Downward for a Common Divisor

The definition of gcd suggests an immediate algorithm: start at the smaller of
`a` and `b` and test candidate divisors downward until finding one that divides
both. It always finds the greatest common divisor first because candidates are
checked from largest to smallest. For small numbers it is fine, and its code is
short.

Its cost is the problem. For two large coprime numbers near `10^9`, the scan
tests up to a billion candidates before reaching 1. Even with early exits the
worst case is `O(min(a, b))` trial divisions, which is linear in the value of
the inputs rather than their digit count. Factoring each number by trial
division up to its square root is faster for mid-size values but still far
slower than Euclid for 64-bit numbers.

The same brute-force mindset leads to the definition `lcm(a, b) = a * b /
gcd(a, b)`. That formula is correct, but multiplying `a * b` first can overflow
64-bit integers even when the lcm itself fits, so the order of operations
matters.

## Bottleneck: Repeated Subtractions and Large Scans

Euclid's algorithm can be viewed as repeated subtraction: `gcd(a, b) = gcd(a -
b, b)` when `a > b`. That identity is correct, but performing one subtraction at
a time is still slow when one argument is much larger than the other; for
`gcd(10^9, 1)` it takes a billion subtractions. The `%` operator batches all
those subtractions in one operation, jumping directly to `a mod b`.

So the bottleneck is not the mathematical idea of reducing by the smaller value
but the number of reduction steps. With remainders, every two steps shrink the
larger argument by at least a factor of two, giving a logarithmic number of
calls. Without remainders, the worst case is linear. Similarly, computing lcm
by multiplying first risks overflow and wasted precision; dividing by the gcd
before multiplying keeps intermediate values small.

## Optimal: Euclidean Reduction and Safe lcm

Euclid's algorithm relies on one identity:
`gcd(a, b) = gcd(b, a mod b)` for nonnegative `a, b` with `b > 0`. The base
case is `gcd(a, 0) = a`. Each recursive call swaps the pair and replaces the
first argument with the remainder, which is strictly smaller than the second.
Continue until the second argument hits zero; the remaining first argument is
the gcd.

The snippet for this chapter takes two nonnegative integers `a` and `b` on
stdin, takes absolute values to keep the helper total, and prints `gcd(a, b)`
and `lcm(a, b)` separated by a space followed by a newline. The lcm is computed
as `(a / g) * b` when `g` is nonzero, and `0` when both inputs are zero (the
only case where gcd is zero). All four implementations use signed 64-bit
integers, which hold the products for the tested cases.

## Code in Four Languages

The gcd helper is recursive in all four languages so the call chain matches the
visualizer. The lcm uses the divide-first order to limit intermediate values.

- **C++20** (`solution.cpp`): `std::int64_t` with `<cstdint>` and `<iostream>`.
- **C17** (`solution.c`): `int64_t` with `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): arbitrary-precision integers; the same
  recursion and `//` division mirror the other languages.
- **Java** (`Solution.java`): a single `public class Solution` with `long` and
  `Math.abs`.

C++20:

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

## Dry Run: gcd and lcm of 144 and 89

1. `144 mod 89 = 55`: replace `(144, 89)` with `(89, 55)`.
2. `89 mod 55 = 34`: replace with `(55, 34)`.
3. `55 mod 34 = 21`, `34 mod 21 = 13`, `21 mod 13 = 8`, `13 mod 8 = 5`,
   `8 mod 5 = 3`, `5 mod 3 = 2`, `3 mod 2 = 1`, `2 mod 1 = 0`.
4. Base case `gcd(1, 0)` returns `1`. So `gcd(144, 89) = 1`.
5. lcm: `(144 / 1) * 89 = 12816`. Output: `1 12816`.

Check a non-coprime pair: `gcd(12, 18)`. `18 mod 12 = 6`, `12 mod 6 = 0`, so
gcd is 6. lcm is `(12 / 6) * 18 = 2 * 18 = 36`. Check the product relation:
`6 * 36 = 216 = 12 * 18`. For the zero cases, `gcd(0, 5) = 5` because
`gcd(0, 5) = gcd(5, 0) = 5` and the lcm is 0, while `gcd(0, 0) = 0` and lcm
is 0 by the snippet's convention.

## Proof: Why Euclid Preserves the gcd

:::proof title="gcd(a, b) = gcd(b, a mod b)"
Claim: For integers `a >= 0` and `b > 0`, let `r = a mod b`. Then every common
divisor of `a` and `b` is also a common divisor of `b` and `r`, and vice versa.

Proof: Write `a = q * b + r`, where `q = floor(a / b)` and `0 <= r < b`. Let
`d` divide both `a` and `b`. Then `d` divides `q * b`, so it divides `a - q * b
= r`. Thus `d` divides both `b` and `r`. Conversely, let `d` divide both `b`
and `r`. Then `d` divides `q * b + r = a`, so `d` divides both `a` and `b`.
Therefore the two pairs have exactly the same set of common divisors, and since
the greatest common divisor depends only on that set, `gcd(a, b) = gcd(b, r)`.

Termination follows because `0 <= r < b`. The next pair `(b, r)` has a strictly
smaller second argument, so the recursion cannot continue forever. When `b = 0`
there is no remainder, and every divisor of `a` divides `a` and 0, so the gcd
is `a`. For the step count, if `b <= a`, then after two reductions the pair
`(a mod b, b mod (a mod b))` has both values at most `a / 2`; hence at most
`2 * log2(max(a, b)) + 1` calls occur. The Fibonacci pair `(144, 89)` realizes
eleven calls, close to the worst case for its size.

Finally, `lcm(a, b) * gcd(a, b) = a * b` when not both are zero. Writing
`a = g * a'` and `b = g * b'` with `gcd(a', b') = 1`, any common multiple of
`a` and `b` must be a multiple of `g * a' * b'`, so the least common multiple is
`g * a' * b' = (a / g) * b`.
:::

## Edge Cases and Common Mistakes

:::callout title="Number theory pitfalls"
- **Both inputs zero.** `gcd(0, 0)` is 0, and dividing by it to compute lcm
  would fail. Handle `g == 0` explicitly and return lcm 0.
- **Multiplying before dividing.** `a * b / gcd(a, b)` can overflow in 64-bit
  arithmetic even when the lcm is small enough to fit. Use `(a / g) * b`.
- **Negative inputs.** `%` on negative values yields negative remainders in
  C/C++/Java, which breaks the `r < b` termination argument. Clamp or take
  absolute values before starting.
- **Recursion stack on subtraction-based Euclid.** Replacing `a % b` with a
  single subtraction loop can take linear time; use the remainder operation.
- **Forgetting the base case.** Without the `b == 0` check, the recursion would
  divide by zero on the next step.
- **Assuming lcm fits.** Even with divide-first, the lcm of two 64-bit values
  can exceed `int64_t`. Check the problem bounds; Python integers will not
  overflow, but C/C++/Java longs will.
:::

:::advanced
## Extended Euclid, Modular Inverses, and Sieves

Euclid's algorithm can be extended to return integers `x` and `y` such that
`a * x + b * y = gcd(a, b)`. The recursive idea mirrors the plain algorithm:
if `gcd(a, b)` returns coefficients for `(b, a mod b)`, then writing `a mod b =
a - q * b` lets you substitute and rewrite the expression in terms of `a` and
`b`. This extended gcd is the standard way to find a modular inverse: when
`gcd(a, m) = 1`, the coefficient `x` from extended Euclid satisfies `a * x ≡ 1
(mod m)`, so `x mod m` is the inverse of `a` modulo `m`. It also underpins
solving linear congruences and the Chinese Remainder Theorem.

On the prime side, the sieve of Eratosthenes builds a boolean table for all
primes up to `N` in `O(N log log N)` time. Start with every number marked
prime; for each prime `p <= sqrt(N)`, mark multiples `p * p, p * p + p, ...`
as composite. Storing the smallest prime factor for each number instead of a
boolean lets you factor any value up to `N` in `O(log N)` steps by repeatedly
dividing out its smallest prime factor. These tables are the standard
precomputation when a problem asks many divisibility or prime-counting queries
on values bounded by a few million.

Prime factorization also powers a general formula for the number of divisors
and the Euler totient function. If `n = p1^e1 * p2^e2 * ...`, then the number
of positive divisors is `(e1 + 1) * (e2 + 1) * ...` and `phi(n) = n * (1 -
1/p1) * (1 - 1/p2) * ...`. Computing a sieve of totients in one pass uses the
same marking idea: initialize `phi[i] = i`, and for each prime `p` multiply
every multiple's totient by `(p - 1) / p`. Together with Euclid's algorithm,
these tools cover most elementary number theory appearing in interviews and
contest problems.
:::

## Practice

Open the **Sheet** tab and filter by the chapter `math/number-theory` or by
tags such as gcd, primes, and sieve to find problems involving divisibility.
Write down the gcd or prime invariant before coding, and check overflow on
multiplicative formulas.

- Run the chapter's `tests.json` cases through the local runner and verify the
  large pair returns gcd 1 and the exact product as lcm.
- Implement a non-recursive gcd loop and compare its trace with the recursive
  visualizer on `(144, 89)`.
- Implement extended Euclid and use it to compute the inverse of 3 modulo 11,
  then verify `3 * 4 ≡ 1 (mod 11)`.
- Build a sieve up to 100 and list the primes; then compute `phi(36)` from its
  prime factorization.
- Prove that two consecutive Fibonacci numbers are coprime.
