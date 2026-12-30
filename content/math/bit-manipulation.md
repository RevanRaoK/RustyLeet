---
title: Bit Manipulation
volume: math
slug: math/bit-manipulation
summary: Use bitwise operators, shifts, and masks to solve parity and subset problems compactly.
est_minutes: 14
advanced: false
---

## Why Work at the Bit Level

Integers inside a computer are stored as binary words, and many problems become
shorter and faster when you operate directly on those bits instead of treating
each number as an opaque decimal quantity. Parity checks, duplicate detection,
subset enumeration, toggling flags, and counting set bits all have compact
bitwise solutions that run in a single machine operation per word.

Bitwise operations are also a useful correctness tool. XOR has algebraic
properties that cancel pairs immediately; `x & (x - 1)` clears the lowest set
bit; shifting left multiplies by two while shifting right divides. Knowing
these identities lets you replace nested loops and auxiliary sets with a few
instructions, and it sharpens your understanding of fixed-width integer limits
in C, C++, and Java.

The goal of this lesson is not memorizing a bag of tricks but understanding
three building blocks: masking a bit, shifting it into position, and counting
set bits. Once those are solid, the standard patterns follow naturally.

## Visual: Scanning Bits Across Four Values

:::visualizer kind=array_1d title="Per-value bit passes and set-bit tallies"
:::

The visualizer scans `[5, 12, 7, 9]` from left to right. The pointer `i` marks
the value currently being inspected, and the auxiliary row holds four counters,
one for each bit position `0` through `3`, recording how many scanned values
have that bit set. Each value gets an inspect step that updates the running XOR
and total popcount, followed by one step per bit position.

For the first value `5` (`0101` in four-bit form), bit 0 is set, bit 1 is clear,
bit 2 is set, and bit 3 is clear, so the tallies become `[1, 0, 1, 0]`. The
second value `12` (`1100`) sets bits 2 and 3, updating them to `[1, 0, 2, 1]`.
After all four values the XOR is `5 ^ 12 ^ 7 ^ 9 = 7` and the sum of popcounts
is `2 + 2 + 3 + 2 = 9`. Watch how repeated values or pairs that match in every
bit cancel out of the XOR while still contributing to the popcount total.

## Brute Force: Pair Cancellation and Decimal Digit Loops

Suppose you need the value that appears an odd number of times, or the XOR of a
list. A direct approach uses a hash set: for each value, if it is in the set
remove it, otherwise insert it. At the end the set contains the values with odd
frequency. That works in expected `O(n)` time but allocates memory for up to
`n` entries and hashes every element. Another naive method compares every pair
to cancel duplicates, which is `O(n^2)`.

To count set bits, the decimal-minded approach converts each number to a string
of zeros and ones, or repeatedly divides by two and inspects remainders. Both
are correct and easy to debug, but string conversion allocates and division is
much slower than a bitwise shift or a dedicated popcount. Similarly, testing
whether a particular bit is set by dividing by a power of two and taking a
remainder works, yet `(value >> bit) & 1` states the intent directly.

## Bottleneck: Extra Memory and Per-Bit Work

The hash-set method spends `O(n)` extra memory on a problem that needs only one
integer of state. The pairwise method spends quadratic time. The string method
spends allocation and conversion time per element even though the answer is
just a sum over bits. On large inputs or tight inner loops these constant and
memory factors dominate.

There is also a correctness bottleneck when inputs are stored in signed types.
Shifting a negative signed value right in C or C++ is implementation-defined,
and shifting by the width of the type is undefined behavior. Python integers
have arbitrary precision, so bit operations there never wrap; when porting a
solution between Python and fixed-width languages you must decide explicitly
whether the algorithm assumes a fixed word width.

## Optimal: XOR, Masks, and Word-Level Popcount

The optimal solution keeps one accumulator for XOR and one for the count of set
bits. XOR is associative and commutative, and `x ^ x = 0`, `x ^ 0 = x`. That
means every value appearing an even number of times vanishes from the running
XOR regardless of order, and all that remains is the XOR of values with odd
frequency. One pass, `O(1)` extra memory.

For set-bit counting, modern languages expose a word-level primitive.
C++20 provides `std::popcount` in the `<bit>` header, which is portable across
compilers and lowers to a hardware popcount instruction when available. C17 has
no standard popcount function, so a small portable loop shifts out bits with
`value & 1` and `value >>= 1`, or clears the lowest set bit with `value &= value
- 1` until zero. Python 3.12+ offers `int.bit_count()`, and Java offers
`Long.bitCount()` for 64-bit words. All of them agree on unsigned values.

The snippet for this chapter follows a simple protocol. Stdin starts with a
nonnegative integer `n`, followed by `n` nonnegative integers (up to 31 bits in
the tests). Output is two integers on one line: the XOR of all values and the
sum of their popcounts, ending with a newline. For `n = 0` both values are zero.
The C++ implementation uses `std::popcount`, C uses a portable bit loop, Python
uses `int.bit_count`, and Java uses `Long.bitCount`.

## Code in Four Languages

Every implementation reads all tokens, keeps `xor_total` and `bit_total` as
64-bit unsigned or wide values, and prints the two counters separated by one
space.

- **C++20** (`solution.cpp`): includes `<bit>` and uses `std::popcount` on
  `std::uint64_t`.
- **C17** (`solution.c`): `uint64_t` with a portable `popcount` helper using
  shifts and masks, formatted with `PRIu64`.
- **Python 3.12+** (`solution.py`): `int.bit_count()` and typed `main`.
- **Java** (`Solution.java`): `long` accumulators and `Long.bitCount()`.

C++20:

```cpp
std::uint64_t xor_total = 0;
std::uint64_t bit_total = 0;
for (std::size_t i = 0; i < n; ++i) {
    std::uint64_t value = 0;
    std::cin >> value;
    xor_total ^= value;
    bit_total += static_cast<std::uint64_t>(std::popcount(value));
}
```

C17:

```c
static uint64_t popcount(uint64_t value) {
    uint64_t count = 0;
    while (value != 0) {
        count += value & 1u;
        value >>= 1;
    }
    return count;
}
```

Python 3.12+:

```python
for token in data[1:1 + n]:
    value = int(token)
    xor_total ^= value
    bit_total += value.bit_count()
```

Java:

```java
long xorTotal = 0;
long bitTotal = 0;
for (int i = 0; i < n; i++) {
    long value = Long.parseLong(tokens[i + 1]);
    xorTotal ^= value;
    bitTotal += Long.bitCount(value);
}
```

## Dry Run: The Four Values [5, 12, 7, 9]

Write the values in binary: `5 = 0101`, `12 = 1100`, `7 = 0111`, `9 = 1001`.

1. **XOR pass.**
   - `0 ^ 5 = 5` (`0101`)
   - `5 ^ 12 = 9` (`1001`)
   - `9 ^ 7 = 14` (`1110`)
   - `14 ^ 9 = 7` (`0111`)
2. **Popcount pass.**
   - `5 = 0101` has 2 set bits.
   - `12 = 1100` has 2 set bits, running total 4.
   - `7 = 0111` has 3 set bits, running total 7.
   - `9 = 1001` has 2 set bits, running total 9.
3. **Output.** `7 9`.

As a cross-check, if `9` had appeared twice instead of once, the XOR would be
`14 ^ 9 ^ 9 = 14` because the two copies of `9` cancel in the XOR. Their set
bits would still count in the popcount total, which is why the two outputs
measure different things.

## Proof: XOR Cancellation and Independent Bit Counting

:::proof title="Why one running XOR finds values with odd frequency"
Claim: Let `a_1, ..., a_n` be integers and define `X = a_1 ^ ... ^ a_n`. Then
for any value `v`, bit `b` of `X` is 1 exactly when an odd number of the
inputs have bit `b` equal to 1.

Proof: Bitwise XOR acts independently on each bit position. At position `b`,
the operation is addition modulo 2: `0 ^ 0 = 0`, `0 ^ 1 = 1`, `1 ^ 0 = 1`,
and `1 ^ 1 = 0`. Associativity and commutativity of addition modulo 2 mean we
can group the inputs in any order and the result of bit `b` is the sum modulo 2
of the `b`-th bits of all inputs. A sum modulo 2 is 1 precisely when the number
of 1s is odd. Therefore every pair of equal inputs contributes an even count
at every bit and cancels, leaving only the bits of values with odd frequency.

For the popcount total, the sum `sum_i popcount(a_i)` equals `sum_b c_b`, where
`c_b` is the number of inputs with bit `b` set. Both the per-value popcount and
the running tally over bit positions are finite sums of nonnegative integers,
so the order of summation does not change the result. The snippet adds the
`O(log V)` set-bit count for each of `n` values on a 64-bit word, giving `O(n)`
time for a fixed word width and `O(1)` extra space beyond the input stream.
:::

## Edge Cases and Common Mistakes

:::callout title="Bit-level traps"
- **Shifting by too much.** In C and C++, shifting a 32-bit value by 32 or a
  64-bit value by 64 is undefined behavior. Mask or loop only over valid bit
  positions.
- **Signed right shift.** Right-shifting a negative signed integer is
  implementation-defined in C/C++ and arithmetic in Java, so it fills with 1s.
  Use unsigned types or cast deliberately when working on raw bit patterns.
- **Forgetting word width.** `~x` flips all bits in the type width, not just the
  bits you were thinking about. Mask with `(1 << k) - 1` when you want only the
  low `k` bits.
- **Operator precedence.** `value & 1 == 0` parses as `value & (1 == 0)` in C
  and Java because equality binds tighter than bitwise AND. Parenthesize as
  `(value & 1) == 0`.
- **Empty input.** With `n = 0`, the XOR of zero values is 0 and the total
  popcount is 0. Make sure the parser handles an empty sequence without
  reading past the available tokens.
- **Using signed values for popcount.** A negative two's-complement value has
  many set bits in a fixed word width; specify that inputs are nonnegative or
  mask to the intended width.
:::

## Practice

Open the **Sheet** tab and filter by the chapter `math/bit-manipulation` or by
tags such as bitmask, XOR, and parity to find problems that reward bitwise
thinking. Before coding, write down the exact bit invariant you plan to
maintain.

- Run the chapter's `tests.json` cases through the local runner and verify the
  eight-value wide-range case returns `131801323 54`.
- Given an array where every value appears twice except one, find the single
  value with XOR and then adapt it to find two odd-frequency values.
- Implement `is_power_of_two(x)` using `x > 0 and (x & (x - 1)) == 0` and test
  edge values such as 0, 1, and `2^31`.
- Enumerate all subsets of a list of `n <= 15` items using masks from `0` to
  `(1 << n) - 1`.
- Rewrite the C popcount helper using `value &= value - 1` and compare their
  iteration counts on sparse versus dense bit patterns.
