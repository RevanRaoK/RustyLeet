---
title: Prefix Hashing
volume: strings
slug: strings/prefix-hashing
summary: Build rolling hash prefixes to compare substrings quickly while tracking collisions.
est_minutes: 18
advanced: false
---

## Why Prefix Hashing Exists

Direct string comparison checks characters one by one until a mismatch or the
end. That is fine for a single comparison, but many substring-equality queries
on a long string turn into `O(q * L)` work. Prefix hashing preprocesses a
string in `O(n)` so that two equal-length substrings can be compared with a
constant number of modular arithmetic operations.

This is the same precompute-and-subtract shape as prefix sums, now over a
polynomial fingerprint of characters. It is the backbone of rolling-hash
algorithms: substring equality checks, longest common prefix binary search,
Rabin–Karp pattern matching, duplicate-substring detection, and plagiarism
scanners. Because the fingerprint compresses a long substring into a fixed
integer, different substrings can in principle share a hash; the chapter also
covers how a second modulus shrinks collision risk to negligible levels and
how a direct verification step guards against even that.

## Visual: Prefix Hashes for `abacaba`

:::visualizer kind=array_1d title="Building double prefix hashes"
:::

The trace preprocesses `abacaba` with base `131` and moduli `1000000007` and
`1000000009`, then answers two queries. The upper row shows ASCII codes of
the seven characters. The lower `aux` strip shows the first prefix-hash array
`h1` growing from `[0]` to its full eight entries. Step by step:

- `h1 = [0, 1, 133, 17424, 2282547, 299013658, 170788927, 373349284]`.
- `h2 = [0, 1, 133, 17424, 2282547, 299013658, 170788849, 373339022]`.

The two hash arrays agree until the values grow large enough that reducing
modulo the two different primes produces different residues, starting at index
6. Query one compares `[0, 3)` (`aba`) with `[4, 7)` (`aba`): both hashes are
`17424` in both arrays, so the direct verification checks three characters and
reports `1`. Query two compares `[0, 4)` (`abac`) with `[1, 4)` (`bac`):
lengths 4 and 3 differ, so it reports `0` without hashing. The trace has 13
steps.

## Brute Force: Compare Characters Directly

The straightforward way to answer a substring-equality query is a loop over
`min(len1, len2)` characters:

```text
if len1 != len2: return false
for t from 0 to len1 - 1:
    if a[l1 + t] != a[l2 + t]: return false
return true
```

Preprocessing cost is zero and space is zero, which makes it ideal for a few
isolated queries. Its per-query cost is `O(len)`, so `q` queries over long
overlapping ranges cost `O(q * n)` in the worst case. For checking all
substrings of length `k` against a pattern in a text of length `n`, repeated
direct comparison becomes quadratic.

## Bottleneck: Re-reading Characters Across Queries

Consider one query checking whether the substring starting at `l` matches the
substring starting at `l + 1` over length `k`. The answer is almost certainly
"no" at the very first mismatching character, but a comparison that matches
must scan all `k` characters. Worse, many different queries re-read the same
characters over and over. Prefix sums solved the same redundancy for scalar
sums because sums are associative and invertible; strings are not numeric, but
we can map each character to a code and combine them with a polynomial so
that the resulting value still has an invertible prefix decomposition.

Pick a base `B` larger than the alphabet size and a prime modulus `M`. Define
the polynomial hash of a character sequence `c0 c1 ... c_{m-1}` as

```text
H(c) = c0 * B^(m-1) + c1 * B^(m-2) + ... + c_{m-1}  (mod M)
```

If we maintain a prefix array `h[i]` equal to the hash of the first `i`
characters, then

```text
h[i + 1] = (h[i] * B + code(s[i])) mod M
```

The polynomial for substring `[l, r)` is hidden inside `h[r]` with the prefix
`[0, l)` shifted by `r - l` positions. Subtracting that shifted prefix removes
it:

```text
hash(l, r) = (h[r] - h[l] * B^(r - l)) mod M
```

A precomputed power array `p[k] = B^k mod M` makes the formula `O(1)` per
query. This is the rolling-hash subtraction rule.

## Optimal: Double Prefix Hash With Verification

One modulus with, say, `M = 1_000_000_007` already has collision probability
around `1 / M` for random strings, which is small but not negligible across
millions of queries. A second prime modulus `1_000_000_009` computed in
parallel makes accidental collisions astronomically unlikely, because a
collision must occur in both moduli simultaneously. The snippets implement
this double-hash scheme:

1. **Preprocess** `h1`, `h2`, `p1`, `p2` in one `O(n)` pass:
   - `code = s[i] - 'a' + 1` (use `1..26`, never `0`, so leading `a`s are not
     invisible).
   - `h[i + 1] = (h[i] * 131 + code) mod M`.
   - `p[i + 1] = (p[i] * 131) mod M`, with `p[0] = 1`.
2. **Per query** `(l1, r1, l2, r2)`:
   - If `r1 - l1 != r2 - l2`, return `0` immediately.
   - Compute both substring hashes for both ranges. If the two hashes differ
     in either modulus, return `0`.
   - If both pairs match, verify characters directly from `s`; return `1`
     only if every character matches.

The verification step makes the routine **Monte Carlo free of false
positives**: a collision can cause an unnecessary character check, but it can
never cause a wrong `1`. Because hash equality is deterministic for truly
equal substrings, differing substrings usually stop after `O(1)` hash work,
while matching substrings pay `O(length)` verification. If a problem requires
strict worst-case `O(1)` per comparison and accepts probabilistic answers,
drop the verification loop; if it demands deterministic worst-case time, use
a suffix array or suffix automaton instead.

Complexity: `O(n)` preprocessing time and space; `O(1)` per unequal-substring
query, `O(L)` for equal substrings due to verification. All modular products
stay below `10^18`, which fits in a signed 64-bit integer (`int64_t`/`long`).

## Code in Four Languages

Input is token-based: `n`, then the lowercase string of length `n` (absent
when `n = 0`), then `q`, then `q` lines with four integers
`l1 r1 l2 r2` describing half-open ranges `[l1, r1)` and `[l2, r2)`. Output is
one `1` or `0` per query. All four implementations use the same base, moduli,
modular normalization, and verification step.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` hash/power tables
  and a `sub_hash` helper; portable headers only.
- **C17** (`solution.c`): four `malloc`-allocated `int64_t` arrays with one
  cleanup path covering every early return, plus `sub_hash`.
- **Python 3.12+** (`solution.py`): annotated lists and a typed `sub_hash`
  helper.
- **Java** (`Solution.java`): `long[]` tables and `long` modular arithmetic
  inside one `public class Solution`.

The preprocessing and substring formula:

C++20:

```cpp
for (std::size_t i = 0; i < n; ++i) {
    std::int64_t code = s[i] - 'a' + 1;
    h1[i + 1] = (h1[i] * BASE + code) % MOD1;
    h2[i + 1] = (h2[i] * BASE + code) % MOD2;
    p1[i + 1] = (p1[i] * BASE) % MOD1;
    p2[i + 1] = (p2[i] * BASE) % MOD2;
}
```

C17:

```c
for (size_t i = 0; i < n; ++i) {
    int64_t code = s[i] - 'a' + 1;
    h1[i + 1] = (h1[i] * BASE + code) % MOD1;
    h2[i + 1] = (h2[i] * BASE + code) % MOD2;
    p1[i + 1] = (p1[i] * BASE) % MOD1;
    p2[i + 1] = (p2[i] * BASE) % MOD2;
}
```

Python 3.12+:

```python
for i in range(n):
    code = ord(s[i]) - ord("a") + 1
    h1[i + 1] = (h1[i] * BASE + code) % MOD1
    h2[i + 1] = (h2[i] * BASE + code) % MOD2
    p1[i + 1] = (p1[i] * BASE) % MOD1
    p2[i + 1] = (p2[i] * BASE) % MOD2
```

Java:

```java
for (int i = 0; i < n; i++) {
    long code = s.charAt(i) - 'a' + 1;
    h1[i + 1] = (h1[i] * BASE + code) % MOD1;
    h2[i + 1] = (h2[i] * BASE + code) % MOD2;
    p1[i + 1] = (p1[i] * BASE) % MOD1;
    p2[i + 1] = (p2[i] * BASE) % MOD2;
}
```

The shared substring hash rule:

```text
sub_hash(h, p, l, r, mod):
    value = (h[r] - (h[l] * p[r - l]) mod mod) mod mod
    if value < 0: value = value + mod
    return value
```

## Dry Run: Prefix Hashes for `abacaba`

Codes: `a=1`, `b=2`, `c=3`, `B=131`.

1. `i = 0` (`a`): `h1[1] = (0*131 + 1) mod M = 1`.
2. `i = 1` (`b`): `h1[2] = (1*131 + 2) = 133`.
3. `i = 2` (`a`): `h1[3] = (133*131 + 1) = 17424`.
4. `i = 3` (`c`): `h1[4] = (17424*131 + 3) = 2282547`.
5. `i = 4` (`a`): `h1[5] = (2282547*131 + 1) mod 1000000007 = 299013658`.
6. `i = 5` (`b`): `h1[6] = (299013658*131 + 2) mod 1000000007 = 170788927`;
   the second modulus gives `170788849`.
7. `i = 6` (`a`): `h1[7] = 373349284`; `h2[7] = 373339022`.

Query `[0, 3)` vs `[4, 7)`: length 3, `h1[3] = 17424`, and
`h1[7] - h1[4] * B^3 = 373349284 - 2282547 * 2248091 mod 1000000007 = 17424`.
Both moduli produce `17424` for both ranges, so verification compares
`a b a` with `a b a` and returns `1`. Query `[0, 4)` vs `[1, 4)` has lengths 4
and 3, so it returns `0` before computing any hash. The trace has 13 steps:
one start, seven build steps, two steps per query, and one done step.

## Proof: Correctness of Polynomial Prefix Hashing

:::proof title="Prefix-subtraction identity and collision guard"
Claim: for every `0 <= l <= r <= n`,
`hash(l, r) = (h[r] - h[l] * B^(r - l)) mod M` equals the polynomial hash of
the substring `s[l..r)` with coefficients `code(s[l]), ..., code(s[r - 1])`.
Additionally, the guarded comparison never reports a false equality.

Polynomial expansion: by induction on `i`, `h[i]` equals
`sum_{k=0}^{i-1} code(s[k]) * B^(i - 1 - k)`. The base `h[0] = 0` is the empty
sum. For the step, multiplying `h[i]` by `B` shifts every exponent up by one,
and adding `code(s[i])` appends the new least significant term, matching the
definition.

Substring extraction:
`h[r] = h[l] * B^(r - l) + sum_{k=l}^{r-1} code(s[k]) * B^(r - 1 - k) (mod M)`.
Subtracting the shifted prefix cancels the first `l` terms and leaves exactly
the polynomial of `s[l..r)`. Because all operations are taken modulo `M`,
normalizing a negative remainder into `[0, M)` preserves the residue class.

Equality guard: if two substrings are truly equal, their character sequences
are identical, so their polynomial hashes are identical in both moduli; the
length check passes and verification compares equal characters and reports
`1`. If they are unequal and lengths differ, the length check reports `0`.
If lengths are equal and hashes differ in either modulus, the strings must be
unequal (equal strings cannot produce different hashes), so `0` is correct.
If hashes collide despite unequal strings, the verification loop detects the
first differing character and reports `0`. Hence the routine never returns a
false `1` and never misses a true equality. Empty substrings (`l == r`) have
`h[r] - h[r] * p[0] = 0` in both moduli and verify as equal because the loop
runs zero times.
:::

## Edge Cases and Common Mistakes

:::callout title="Prefix-hashing pitfalls"
- **Zero-valued character codes.** Coding `a` as `0` makes `a`, `aa`, and
  leading `a` runs hash the same. Use `1..26` so every character contributes.
- **Forgetting the power array or its base case.** `p[0]` must be `1`, and
  `p[k] = B^k mod M` must use the same base and modulus as the hash array.
  Mixing moduli between `h` and `p` produces garbage.
- **Negative modulo in C, C++, and Java.** `%` can yield a negative result
  when the dividend is negative. Add the modulus once after the subtraction:
  `value = (value % mod + mod) % mod`.
- **Comparing different-length substrings with hashes only.** A length mismatch
  must short-circuit first; polynomial hashes of different lengths are not on
  the same exponent scale and can coincide trivially.
- **Huge bases.** If `B >= M`, polynomial coefficients wrap unpredictably;
  choose a base larger than the alphabet but smaller than the modulus. Picking
  `B = 1` collapses to a sum and collides constantly.
- **Chained modular multiplication overflow.** In 32-bit `int`, `h[i] * B`
  overflows once hashes exceed a few million. Compute in 64-bit (`int64_t`,
  `long`) before taking `% mod`; a product of two values below `10^9` stays
  below `10^18`.
- **Assuming `O(1)` for all queries with verification.** Direct verification
  on hash matches costs `O(length)` for equal substrings. State this trade-off
  in complexity discussions; drop verification only if probabilistic equality
  is acceptable.
- **Empty string and `q = 0`.** For `n = 0`, allocate arrays of length 1 with
  `h[0] = 0`, `p[0] = 1`, and answer any `[0, 0)` query with `1`.
:::

## Practice

Open the **Sheet** tab and filter by chapter `strings/prefix-hashing` or tags
such as `hashing`, `string`, and `binary-search`.

- Implement double prefix hashing in all four languages and run the seven
  cases in `tests.json`, including empty input, repeated blocks, and length
  mismatches.
- Solve "longest duplicate substring" by binary-searching the length and
  checking duplicate substring hashes with a hash set.
- Implement Rabin–Karp pattern matching: hash a pattern and a sliding window,
  updating the window hash in `O(1)`, and verify on matches.
- Find the longest common prefix of two arbitrary substrings using binary
  search on length plus prefix-hash equality.
- Deliberately construct a single-modulus collision for a small modulus (for
  example `M = 101`, `B = 10`) and show why a second modulus or verification
  catches it.
- Compare prefix hashing with a suffix array for substring equality: list
  which guarantees (determinism, collision freedom, build time, memory) each
  approach provides.
