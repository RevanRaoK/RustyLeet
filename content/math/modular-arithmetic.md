---
title: Modular Arithmetic
volume: math
slug: math/modular-arithmetic
summary: Apply modular addition, multiplication, inverses, and fast exponentiation without overflow.
est_minutes: 16
advanced: false
---

## Why Modular Arithmetic Matters

Many problems ask for an answer modulo a fixed number such as `10^9 + 7`.
That instruction is not just a formatting rule; it keeps answers in a
manageable range and lets problems involve counts that would otherwise have
thousands of digits. Modular arithmetic also appears naturally in hashing,
cyclic scheduling, checksums, and cryptography, where only the remainder of a
value matters.

The basic operations are familiar: to add or multiply and keep the remainder,
reduce at each step. The interesting part is exponentiation. Computing `a^e
mod m` by multiplying `e` times is correct but unusable when `e` is `10^9` or
`10^18`. Fast exponentiation cuts the work to `O(log e)` multiplications by
repeatedly squaring a half-sized power. Along the way we must be careful about
integer overflow, because multiplying two values just under `10^9` already
reaches `10^18` and sits near the limit of a 64-bit signed integer.

This lesson derives fast exponentiation, proves it correct, and shows how the
same recursion handles even and odd exponents with a single structure.

## Visual: The Recursion Tree of 3^100 mod 1000

:::visualizer kind=recursion_tree title="Fast exponentiation for 3^100 mod 1000"
:::

The visualizer traces `pow(3, 100, 1000)`. The active frame is the call being
entered or returning, and the call stack follows the recursion. Every call
halves its exponent, so the tree is a single chain of depth `floor(log2 100) +
1 = 7` calls plus the base call, eight frames in total.

The enters descend through exponents `100, 50, 25, 12, 6, 3, 1, 0`. At
exponent 0 the base case returns `1 % 1000 = 1`. On the way back up, even
exponents square the half result and reduce mod 1000; odd exponents square,
reduce, then multiply by the base `3` and reduce again. Watch the odd steps at
exponents 1, 3, and 25: `1 -> 3`, `9 -> 27`, and `481 -> 443`. The top frame
computes `249^2 mod 1000 = 1`, so `3^100 ≡ 1 (mod 1000)`.

## Brute Force: Repeated Multiplication

The definition of exponentiation suggests a loop that multiplies `result` by
`base` and takes the remainder after every multiplication, `e` times:

```text
result = 1 % mod
for step from 0 to e - 1:
    result = (result * base) % mod
```

Each iteration costs a multiplication and a modulo, so the loop is `O(e)`.
For `e = 100` this is tiny, and for `e = 10,000` it still finishes quickly.
For `e = 10^9` it performs a billion iterations and for `e = 10^18` it is
hopeless even on the fastest machine. The brute-force method is correct, and
it is a useful reference for small exponents in tests.

A related naive mistake is to compute `a^e` first and take the modulus at the
end. That number overflows almost immediately in fixed-width arithmetic and is
enormous even with arbitrary-precision integers.

## Bottleneck: Exponent Size and Product Overflow

Two separate bottlenecks appear. The first is the number of multiplications,
which is linear in the exponent. The second is that even when we reduce modulo
`m` after every multiplication, the product of two residues can overflow. If
`m` is near `10^9`, each residue is below `10^9`, so the product stays below
`10^18`, which fits in a signed 64-bit integer (`9.22 * 10^18`). If `m` can be
larger than about `3 * 10^9`, the product of two residues can exceed 64 bits and
must be multiplied with a wider type or a safe multiplication routine.

The key observation for the exponent bottleneck is binary representation. Any
exponent `e` splits into halves: if `e = 2k`, then `a^e = (a^k)^2`; if `e = 2k
+ 1`, then `a^e = (a^k)^2 * a`. Computing `a^k mod m` once and squaring it
replaces two multiplications over `k`-size work with one recursive call, so
the depth is `log2 e`.

## Optimal: Recursive Binary Exponentiation

Define `power(base, exp, mod)` as follows:

```text
if exp == 0:
    return 1 % mod
half = power(base, floor(exp / 2), mod)
result = (half * half) mod mod
if exp is odd:
    result = (result * (base mod mod)) mod mod
return result
```

The base case `exp = 0` returns `1 mod mod`, which handles `mod = 1` correctly
as 0. The recursive call has exponent at most half of `exp`, so the recursion
depth is `O(log exp)`. Each level performs at most two multiplications and two
remainders, making the total time `O(log exp)` with `O(log exp)` stack space
(which iterative binary exponentiation reduces to `O(1)`).

The snippet for this chapter reads three integers `base`, `exp`, and `mod` from
stdin. It clamps non-positive `mod` to `1` and normalizes a negative `base`
into `[0, mod)`, then prints `(base^exp) mod mod` on one line followed by a
newline. All tests keep `mod <= 10^9 + 7`, so the 64-bit products in C, C++,
and Java stay below `1.1 * 10^18` and fit in a signed 64-bit integer.

## Code in Four Languages

The four implementations share the same recursive halving structure so that
their behavior matches the visualizer. Each uses 64-bit signed integers, checks
`mod <= 0` by setting it to 1, and normalizes negative bases.

- **C++20** (`solution.cpp`): `std::int64_t` with portable `<cstdint>` and
  `<iostream>`.
- **C17** (`solution.c`): `int64_t` with `SCNd64`/`PRId64`.
- **Python 3.12+** (`solution.py`): annotated recursion with arbitrary
  precision integers, still reducing at each step.
- **Java** (`Solution.java`): a single `public class Solution` with `long`.

C++20:

```cpp
static std::int64_t power_mod(std::int64_t base, std::int64_t exp,
                              std::int64_t mod) {
    if (exp == 0) {
        return 1 % mod;
    }
    std::int64_t half = power_mod(base, exp / 2, mod);
    std::int64_t result = (half * half) % mod;
    if (exp % 2 != 0) {
        result = (result * (base % mod)) % mod;
    }
    return result;
}
```

C17:

```c
static int64_t power_mod(int64_t base, int64_t exp, int64_t mod) {
    if (exp == 0) {
        return 1 % mod;
    }
    int64_t half = power_mod(base, exp / 2, mod);
    int64_t result = (half * half) % mod;
    if (exp % 2 != 0) {
        result = (result * (base % mod)) % mod;
    }
    return result;
}
```

Python 3.12+:

```python
def power_mod(base: int, exp: int, mod: int) -> int:
    if exp == 0:
        return 1 % mod
    half = power_mod(base, exp // 2, mod)
    result = (half * half) % mod
    if exp % 2 != 0:
        result = (result * (base % mod)) % mod
    return result
```

Java:

```java
private static long powerMod(long base, long exp, long mod) {
    if (exp == 0) {
        return 1 % mod;
    }
    long half = powerMod(base, exp / 2, mod);
    long result = (half * half) % mod;
    if (exp % 2 != 0) {
        result = (result * (base % mod)) % mod;
    }
    return result;
}
```

## Dry Run: 2^10 mod 1000

Compute `power_mod(2, 10, 1000)` by hand:

1. `exp = 10` even, recurse on `(2, 5, 1000)`.
2. `exp = 5` odd, recurse on `(2, 2, 1000)`.
3. `exp = 2` even, recurse on `(2, 1, 1000)`.
4. `exp = 1` odd, recurse on `(2, 0, 1000)`.
5. `exp = 0` returns `1 % 1000 = 1`.
6. At `exp = 1`: `half = 1`, square `1`, odd so multiply by `2`: result `2`.
7. At `exp = 2`: `half = 2`, square `4`, even: result `4`.
8. At `exp = 5`: `half = 4`, square `16`, odd so multiply by `2`: result `32`.
9. At `exp = 10`: `half = 32`, square `1024`, reduce mod 1000: result `24`.
10. Output: `24`.

Check the edge cases: `exp = 0` with `mod = 7` returns `1`, `exp = 0` with
`mod = 1` returns `0`, and `base = 10, exp = 3, mod = 7` reduces `10 mod 7 = 3`
before the odd multiplication and returns `6`.

## Proof: Correctness and Logarithmic Depth

:::proof title="power(base, exp, mod) returns base^exp mod mod"
Claim: For integers `base`, `exp >= 0`, and `mod >= 1`, the recursive
algorithm returns the unique integer `r` with `0 <= r < mod` and `r ≡ base^exp
(mod mod)`.

Base case: `exp = 0`. The algorithm returns `1 % mod`. For `mod >= 1`, `1 mod
mod` lies in `[0, mod)` and is congruent to `base^0 = 1` modulo `mod`.

Inductive step: let `exp > 0` and write `exp = 2k + p` where `k = floor(exp /
2)` and `p` is 0 or 1. The recursive call returns `h ≡ base^k (mod mod)` by
the induction hypothesis. Squaring gives `h^2 ≡ base^{2k} (mod mod)`, which is
already reduced modulo `mod` by the `%` operation. If `p = 0`, this is `base^exp
mod mod` and we return it. If `p = 1`, the algorithm multiplies by `(base mod
mod)` and reduces again, obtaining `h^2 * base ≡ base^{2k + 1} = base^exp (mod
mod)`. Both congruence steps use the fact that multiplication and reduction
respect congruence: if `x ≡ y (mod m)` then `x * z ≡ y * z (mod m)`.

Termination and complexity: the recursive argument is `k = floor(exp / 2)`,
which is strictly smaller than `exp` for every `exp > 0`. After at most
`floor(log2 exp) + 1` halvings the exponent reaches zero, so recursion
terminates in `O(log exp)` calls. Each call performs a constant number of
64-bit products and remainders, and no intermediate product exceeds `(mod -
1)^2`, which fits in a signed 64-bit integer for `mod <= 10^9 + 7`.
:::

## Edge Cases and Common Mistakes

:::callout title="Modular arithmetic pitfalls"
- **Modulus equal to one.** Every integer is congruent to 0 modulo 1. Returning
  `1` instead of `1 % mod` is wrong when `mod = 1`; the snippet returns `0`.
- **Exponent zero.** `base^0 = 1` for every base, including base 0; modulo 1
  the answer is still 0. Do not loop `exp` times starting from 0.
- **Reducing only at the end.** Computing `base ** exp` first overflows or
  allocates a massive integer. Reduce after every multiplication.
- **Overflow in 64-bit products.** `(mod - 1)^2` fits in `int64_t` only when
  `mod` is below about 3 billion. For larger moduli, use a wide multiplication
  helper or `__int128` where the platform allows it.
- **Negative bases or exponents.** Normalize the base with `((base % mod) +
  mod) % mod` for negative inputs; this lesson's protocol uses nonnegative
  exponents, but real problems may mix in subtraction.
- **Wrong odd-exponent multiplication.** The odd case multiplies the squared
  half by the base once, not twice, and reduces after the multiply. Compare
  `2^5 mod 7 = 4` with the trace values.
:::

## Practice

Open the **Sheet** tab and filter by the chapter `math/modular-arithmetic` or
by tags such as exponentiation, modular-inverse, and combinatorics to find
problems that require reducing intermediate results. Write the modular
invariant before coding and test with a small modulus to catch base-case bugs.

- Run the chapter's `tests.json` cases through the local runner and verify the
  huge exponent case `2^1000000000 mod 1000000007` returns `140625001`.
- Rewrite the recursive function as iterative binary exponentiation and
  confirm they agree for every `exp` from 0 to 1000.
- Use Fermat's little theorem to compute `a^(p-2) mod p` as the inverse of `a`
  modulo a prime `p`, then check `a * inverse ≡ 1 (mod p)`.
- Extend the snippet to compute `n! mod p` by multiplying and reducing in a
  loop, and test `n = 0` and `n >= p`.
- Derive the number of recursive calls for `exp = 10^18` and confirm it is
  at most 61.
