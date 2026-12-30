---
title: String Basics
volume: strings
slug: strings/string-basics
summary: Represent, scan, and compare character sequences in linear time.
est_minutes: 10
advanced: false
---

## Why String Basics Matter

A string is an array of characters wearing a human-readable costume. Every
indexing rule, bounds check, and loop invariant from arrays applies unchanged,
but strings add their own hazards: encodings, immutability, and the temptation
to build results with repeated concatenation. Before tackling hash maps or
rolling hashes, you need a reliable mental model of how characters are stored
and how a single left-to-right pass can read and write them.

Most interviews start with a string scan: compress repeats, reverse words,
detect palindromes, or find the first unique character. All of these reward
the same habits — use indices to bound a window, compare characters directly,
and use a mutable builder for output so appending stays cheap. This lesson
uses run-length encoding (RLE), which compresses each maximal run of identical
characters into the character followed by its decimal count. For example,
`aaabbc` becomes `a3b2c1`, and a run of length one still writes `1`.

RLE is a clean teaching vehicle because it exercises indexing, lookahead,
character equality, and number-to-text conversion in one short algorithm. It
is also a real format used in fax protocols, bitmap encodings, and simple
compression pipelines.

## Visual: Encoding `mississippi`

:::visualizer kind=array_1d title="Run-length encoding one character at a time"
:::

The trace encodes `mississippi` in 21 steps. Because an array visualizer shows
numbers, each cell holds a character's ASCII code: `m = 109`, `i = 105`,
`s = 115`, and `p = 112`. The lower `aux` strip shows the ASCII codes of the
encoded output built so far, so you can watch text accumulate as numbers. The
`i` marker tracks the start of the current run, and the `j` marker (shown during
lookahead) tracks the next character being compared.

Follow the first few runs. Index 0 holds `m` (`109`); index 1 is `i`, which
differs, so the run of `m` has length 1 and the output appends `m1`. Next, `i`
at index 1 is followed by `s` at index 2, producing `i1`. Then `s` occupies
indices 2 and 3, so the lookahead step at index 3 confirms the match and emits
`s2`. The three `ss` runs and the two `pp` pair produce the final output
`m1i1s2i1s2i1p2i1`.

Notice that each input index is inspected exactly once. That property makes
RLE linear in the string length, no matter how long the runs grow.

## Brute Force: Restart From Every Position

A naive encoder assumes every index might start a new run and scans forward
from that index to count matching characters:

```text
result = ""
for i from 0 to n - 1:
    if i > 0 and s[i] == s[i - 1]:
        continue
    count = 0
    k = i
    while k < n and s[k] == s[i]:
        count += 1
        k += 1
    result = result + s[i] + to_text(count)
```

This still terminates and gives the right answer, but it has two inefficiencies.
First, if implemented without the skip check, each index rescans its entire
run, giving `O(n^2)` comparisons on strings like `aaaaaa...`. Second, in
languages where strings are immutable (Java, Python, and conceptually C++ `std::string`
under reallocation), `result = result + ...` copies the whole output on every
run, which can also become `O(n^2)`. The fix for both is a single forward pass
with a mutable builder.

## Bottleneck: Redundant Lookahead and Repeated Copies

The inner scan for one run already determines where the next run starts: the
first index `j` where the character changes. Jumping the outer loop to `j`
means no character is ever examined twice. The run length is simply `j - i`.

On the output side, repeatedly concatenating onto an immutable string copies
the prefix once per append. A `StringBuilder` (Java), a `list` joined once
(Python), or an `std::string` reserved and appended in place (C++), or a
pre-sized `char` buffer (C), appends in amortized `O(1)` per character. Because
RLE adds at most one count per input character and `digits(c) <= c` for every
positive run length `c`, the output size is at most `2n`.

## Optimal: One Pass With a Run Start and Lookahead

Maintain `i`, the start of the current run. Set `j = i + 1` and advance `j`
while `j < n` and `s[j] == s[i]`. When the loop stops, `j - i` is the run
length. Append the character `s[i]` and the decimal representation of `j - i`
to the builder, then set `i = j` and repeat until `i == n`.

- **Time:** `O(n)` — every index is visited once by lookahead, and appending
  to the builder is amortized `O(1)` per output character.
- **Space:** `O(n)` for the encoded output (plus the input). No extra
  per-character tables are needed.
- **Correctness depends on only one comparison rule:** equality of adjacent
  characters. The algorithm makes no assumption about alphabet size or
  character ordering.

A useful mental model is that the string is partitioned into maximal contiguous
blocks of equal characters. The algorithm identifies each block boundary once,
so it can never misplace a count.

## Code in Four Languages

The stdin contract is token-based to keep empty strings unambiguous: the first
token is `n`, and when `n > 0` the first line is followed by a single
non-whitespace token containing exactly `n` lowercase letters. Output is the
encoded string on one line ending with a newline; when `n = 0`, the output is
just a newline. Counts are plain decimal integers with no separator between
runs.

- **C++20** (`solution.cpp`): `std::string` input and output with
  `std::to_string` for counts and portable headers.
- **C17** (`solution.c`): `scanf` into a `malloc` buffer, `snprintf` into a
  small temporary for counts, and a `2*n + 2` output buffer freed on every
  path.
- **Python 3.12+** (`solution.py`): bytes decoded as ASCII and a list of
  string parts joined once.
- **Java** (`Solution.java`): `StringBuilder` with `charAt` comparisons inside
  one `public class Solution`.

The run-scanning core:

C++20:

```cpp
std::size_t i = 0;
while (i < s.size()) {
    std::size_t j = i + 1;
    while (j < s.size() && s[j] == s[i]) {
        ++j;
    }
    encoded.push_back(s[i]);
    encoded += std::to_string(j - i);
    i = j;
}
std::cout << encoded << '\n';
```

C17:

```c
size_t i = 0;
while (i < n) {
    size_t j = i + 1;
    while (j < n && s[j] == s[i]) {
        ++j;
    }
    encoded[out++] = s[i];
    char count[32];
    int written = snprintf(count, sizeof(count), "%zu", j - i);
    if (written < 0) { /* cleanup and return */ }
    memcpy(encoded + out, count, (size_t)written);
    out += (size_t)written;
    i = j;
}
encoded[out] = '\0';
puts(encoded);
```

Python 3.12+:

```python
i = 0
while i < len(s):
    j = i + 1
    while j < len(s) and s[j] == s[i]:
        j += 1
    parts.append(s[i])
    parts.append(str(j - i))
    i = j
sys.stdout.write("".join(parts) + "\n")
```

Java:

```java
int i = 0;
while (i < s.length()) {
    int j = i + 1;
    while (j < s.length() && s.charAt(j) == s.charAt(i)) {
        j++;
    }
    encoded.append(s.charAt(i));
    encoded.append(j - i);
    i = j;
}
System.out.println(encoded);
```

## Dry Run: Encoding `mississippi`

String: `m i s s i s s i p p i` (indices 0 through 10).

1. `i = 0` (`m`): next is `i`, different. Run length `1` → output `m1`, set
   `i = 1`.
2. `i = 1` (`i`): next is `s`, different. Run length `1` → output `m1i1`,
   set `i = 2`.
3. `i = 2` (`s`): indices 3 is also `s`, index 4 is `i`. Run length `2` →
   output `m1i1s2`, set `i = 4`.
4. `i = 4` (`i`): next is `s`. Length `1` → `m1i1s2i1`, set `i = 5`.
5. `i = 5` (`s`): index 6 is `s`, index 7 is `i`. Length `2` →
   `m1i1s2i1s2`, set `i = 7`.
6. `i = 7` (`i`): next is `p`. Length `1` → `m1i1s2i1s2i1`, set `i = 8`.
7. `i = 8` (`p`): index 9 is `p`, index 10 is `i`. Length `2` →
   `m1i1s2i1s2i1p2`, set `i = 10`.
8. `i = 10` (`i`): end of string. Length `1` → `m1i1s2i1s2i1p2i1`, set
   `i = 11` and stop.

The trace has 21 steps: one start, eleven scan steps (one per character), eight
emit steps (one per run), and one done step. Eight runs, sixteen output
characters, and every input cell highlighted once.

## Proof: Correctness of Run-Length Encoding

:::proof title="Partitioning the string into maximal runs"
Claim: when the scan starts an iteration with index `i < n`, the string
positions `[i, n)` are partitioned into maximal runs. The inner loop leaves
`j` at the first index greater than `i` with `s[j] != s[i]`, or at `n` if no
such index exists; therefore `s[i..j)` is one maximal run of length `j - i`,
and the outer loop advances `i` to `j` without skipping or double-counting
any position.

Base case: `i = 0`. The remaining suffix is the whole string, which is
partitioned into its maximal runs.

Inductive step: consider a run starting at `i`. Since `j` starts at `i + 1`
and increments only while the next character equals `s[i]`, every position in
`[i, j)` equals `s[i]`, and if `j < n` then `s[j] != s[i]`. Hence `[i, j)` is
maximal: it cannot be extended left (the previous run ended at `i`, or `i = 0`)
nor right. Appending `s[i]` and the decimal count `j - i` encodes it exactly.
Setting `i = j` leaves a suffix still partitioned into its maximal runs, so the
claim holds for the next iteration. Since `j > i` always, `i` strictly
increases and the loop terminates after at most `n` runs. Every output character
corresponds to exactly one input position plus its run count, so the encoded
string matches the definition of RLE.
:::

## Edge Cases and Common Mistakes

:::callout title="String basics pitfalls"
- **Empty string.** `n = 0` means no character token follows. The encoder
  loop must not index `s[0]`, and the output must still be a single newline.
- **Single-character string.** The inner lookahead sees `j = n` immediately;
  run length 1 still prints its count, giving `a1` rather than `a`.
- **Multi-digit counts.** Allocate room for any decimal count. The C buffer
  `2*n + 2` is always enough because `digits(c) <= c` for every positive run
  length `c`.
- **Terminating C strings.** After appending characters and digits to the C
  output buffer, write the trailing `'\0'` before calling `puts`.
- **Immutable concatenation.** In Python, repeated `result += piece` inside a
  loop over many runs is quadratic. Collect pieces in a list and join once.
- **Character indexing versus code points.** This lesson assumes ASCII
  lowercase letters where one byte equals one character. In UTF-8 strings with
  multi-byte characters, byte indices and character counts differ; handle
  encoding explicitly when the alphabet is not ASCII.
- **Whitespace in input.** The token-based protocol forbids spaces inside the
  string. If the real input can contain spaces, read an entire line instead
  and account for carriage returns.
:::

## Practice

Open the **Sheet** tab and filter by chapter `strings/string-basics` or tags
such as `string` and `two-pointers`.

- Implement run-length encoding in all four languages and confirm the seven
  cases in `tests.json`, including empty input, all-same characters, and the
  multi-digit `z12` output.
- Write the decoder: parse each character and its decimal count, and verify
  that encoding then decoding returns the original string on random inputs.
- Compute the length of the *compressed* string without building it, returning
  the sum of `1 + digits(run_length)` over all runs.
- Reverse the characters of a string in place using two pointers, then try
  reversing only the order of words while preserving characters within words.
- Check whether two strings are anagrams by sorting both or by building a
  character frequency table; compare the time and space costs of both.
