---
title: Hash Maps & Sets
volume: strings
slug: strings/hash-maps-sets
summary: Trade memory for expected constant-time membership, counting, and grouping.
est_minutes: 15
advanced: false
---

## Why Hash Maps and Sets Matter

Linear scans answer existence and frequency questions by checking every
element. That is fine once, but when an algorithm asks "have I seen this
before?" or "how many times has this appeared?" on every iteration, rescanning
turns an `O(n)` task into `O(n^2)`. A hash table stores keys in an array at an
index computed from the key itself, so lookup, insertion, deletion, and count
updates usually take constant time.

A **hash set** remembers which keys exist (membership only). A **hash map**
(also called dictionary or associative array) associates each key with a
value, such as a frequency, an index, or a group list. Both trade extra memory
for speed. They underpin two-pointer anagram checks, substring windows,
deduplication, graph adjacency lists, and the classic "two-sum" lookup.

Hash tables are probabilistic in performance: the *expected* time per operation
is `O(1)` under a good hash function and bounded load factor, but adversarial
keys can force collisions and degrade lookup to `O(n)`. This lesson also
shows when a direct-addressed frequency array is even better than a general
hash map — specifically when the key alphabet is small and known, like `a..z`.

## Visual: Counting With Buckets

:::visualizer kind=array_1d title="First non-repeating character in swiss"
:::

The trace finds the first character of `swiss` whose frequency is exactly one.
The upper row holds ASCII codes of the five characters: `s = 115`, `w = 119`,
`i = 105`, `s = 115`, `s = 115`. The `aux` strip is a 26-entry frequency
table for `a` through `z`; bucket index `k` counts the letter with code
`97 + k`. You can read `s`'s bucket (index 18) and `w`'s bucket (index 22)
climbing as the first pass advances.

The first five steps scan the string once and increment the matching bucket:
after them, bucket 18 (`s`) holds `3`, bucket 22 (`w`) holds `1`, and bucket 8
(`i`) holds `1`. The second pass then re-reads the string from the left and
checks each character's bucket. Index 0 (`s`) has count 3, so it is skipped.
Index 1 (`w`) has count 1, so the scan stops and returns `w`. Ten steps
total, with every position inspected at most twice.

## Brute Force: Nested Scans Without a Table

Without a hash table or bucket array, the direct method checks each character
by scanning the rest of the string for a duplicate:

```text
for i from 0 to n - 1:
    seen_elsewhere = false
    for j from 0 to n - 1:
        if i != j and s[j] == s[i]:
            seen_elsewhere = true
            break
    if not seen_elsewhere:
        return s[i]
return -1
```

This uses `O(1)` extra memory but `O(n^2)` time: for `n = 100,000` characters
with unique values, it performs roughly ten billion comparisons. A second
naive approach sorts the characters to group duplicates, costing `O(n log n)`
and losing original index information unless indices are carried along.

## Bottleneck: Repeated Membership Questions

The nested scan asks the same question again and again: "does character `c`
appear anywhere else?" Every character looks like a fresh unknown. A table
collapses all those questions into one lookup per character, after one
preprocessing pass that records counts. The reason a table is faster than
scanning is not magic — it converts the search key into an array index in
constant time instead of testing candidates one by one.

The same pattern resolves anagram detection, duplicate detection, majority
voting with counts, and grouping words by sorted signature. The general rule:
when you catch an algorithm revisiting earlier elements to test membership or
count occurrences, add a hash map or set and convert the inner scan into an
`O(1)` lookup.

## Optimal: Two Passes With a Frequency Table

Because the problem fully specifies the alphabet as lowercase English letters
(`a`..`z`), the ideal table is a 26-slot integer array — a perfect hash table
whose hash is simply `char - 'a'`.

1. **Count pass.** For each character `ch`, increment `counts[ch - 'a']`.
2. **Search pass.** Walk the string from index 0; if `counts[ch - 'a'] == 1`,
   return `ch` immediately. If the loop finishes, return `-1`.

Time is `O(n)` — each character is touched once in each pass, and each table
access is `O(1)`. Space is `O(1)` (26 integers) for this fixed alphabet.

For a general alphabet (Unicode, uppercase and digits, or arbitrary integers),
replace the fixed array with a real hash map:

```text
freq = new hash map (key -> count)
for each key in input:
    freq[key] = freq.get(key, 0) + 1
for each key in input:          # preserves original order
    if freq[key] == 1:
        return key
return no answer
```

Use a hash **set** when only membership matters:

```text
seen = new hash set
for each key in input:
    if seen.contains(key):
        return duplicate found
    seen.add(key)
```

Expected time stays `O(n)`, space becomes `O(min(n, distinct keys))`. To keep
the result deterministic, iterate over the original input order rather than
iterating over the map's internal bucket order, which varies across languages
and hash seeds.

## Code in Four Languages

The stdin contract is token-based: the first token is `n`, and when `n > 0`
the next token is a lowercase word of length `n`. Output is the first
non-repeating character on its own line, or `-1` if every character repeats or
the string is empty.

- **C++20** (`solution.cpp`): `std::array<int, 26> counts{}` for the fixed
  alphabet with portable headers; a `std::unordered_map<char, int>` could
  replace it for arbitrary alphabets.
- **C17** (`solution.c`): a stack `int counts[26] = {0}`, `malloc` for the
  input buffer, and `free` on every exit path.
- **Python 3.12+** (`solution.py`): a 26-element list indexed by code point;
  `dict` or `collections.Counter` is the general-alphabet counterpart.
- **Java** (`Solution.java`): `int[] counts = new int[26]` inside one `public
  class Solution`; `HashMap<Character, Integer>` or `HashSet` generalizes it.

The counting and lookup core:

C++20:

```cpp
std::array<int, 26> counts{};
for (char ch : s) {
    ++counts[static_cast<std::size_t>(ch - 'a')];
}
for (char ch : s) {
    if (counts[static_cast<std::size_t>(ch - 'a')] == 1) {
        std::cout << ch << '\n';
        return 0;
    }
}
std::cout << "-1\n";
```

C17:

```c
int counts[26] = {0};
for (size_t i = 0; i < n; ++i) {
    ++counts[(unsigned char)(s[i] - 'a')];
}
for (size_t i = 0; i < n; ++i) {
    if (counts[(unsigned char)(s[i] - 'a')] == 1) {
        printf("%c\n", s[i]);
        /* free and return */
    }
}
```

Python 3.12+:

```python
counts = [0] * 26
for ch in s:
    counts[ord(ch) - ord("a")] += 1
for ch in s:
    if counts[ord(ch) - ord("a")] == 1:
        sys.stdout.write(ch + "\n")
        return
```

Java:

```java
int[] counts = new int[26];
for (int i = 0; i < s.length(); i++) {
    counts[s.charAt(i) - 'a']++;
}
for (int i = 0; i < s.length(); i++) {
    if (counts[s.charAt(i) - 'a'] == 1) {
        System.out.println(s.charAt(i));
        return;
    }
}
```

## Dry Run: First Unique Character in `swiss`

Counts begin as 26 zeros.

1. `i = 0`, `s`: bucket `115 - 97 = 18` becomes `1`.
2. `i = 1`, `w`: bucket `119 - 97 = 22` becomes `1`.
3. `i = 2`, `i`: bucket `105 - 97 = 8` becomes `1`.
4. `i = 3`, `s`: bucket 18 becomes `2`.
5. `i = 4`, `s`: bucket 18 becomes `3`.

Now the second pass reads from the left:

1. `i = 0`, `s`: count `3 != 1`, skip.
2. `i = 1`, `w`: count `1`, return `w`.

Notice that `i` at index 2 also has count 1, but `w` appears earlier in the
original string, so the second pass must run over the string in order, not
over the frequency table. Iterating the table would produce `i` or `w` in
alphabetical bucket order, which is not the required answer.

## Proof: Correctness of the Two-Pass Frequency Method

:::proof title="Frequency invariant and earliest unique"
Claim: after the count pass, for every lowercase letter `c`,
`counts[c - 'a']` equals the number of occurrences of `c` in `s`. After the
search pass, if it returns a character `x`, then `x` has total count 1 and no
earlier character has count 1; if it returns `-1`, no character has count 1.

Count pass: each iteration over `s` increments exactly the bucket matching the
current character. By induction on the number of processed characters, each
bucket always equals the number of occurrences seen so far; after all `n`
characters, it equals the total frequency. Bucket indices stay in `0..25`
because every input character is in `a..z`.

Search pass: indices are visited in increasing order `0, 1, ..., n - 1`. The
first index `i` whose bucket equals 1 is returned. Any character at an earlier
index `k < i` was checked and had a bucket value other than 1 (since counts are
at least 1 for any character present in `s`, it must have been at least 2), so
it repeats. The returned character appears exactly once by the count-pass
claim. If no index has bucket 1, every character occurs at least twice, so no
unique character exists and `-1` is correct. When `n = 0`, both loops execute
zero times and the search returns `-1`, matching the contract.
:::

## Edge Cases and Common Mistakes

:::callout title="Hash-map and frequency pitfalls"
- **Reading a missing value as zero.** In languages with nullable map lookups
  (`dict.get`, `HashMap.get`, `unordered_map::operator[]`), forgetting to
  default missing keys to 0 either throws, returns null, or silently inserts a
  wrong entry. Use `get(key, 0)` or check membership.
- **Iterating map order.** Python `dict` preserves insertion order, but Java
  `HashMap` and C++ `unordered_map` do not guarantee deterministic iteration.
  When the answer depends on input order, scan the input again as this lesson
  does.
- **Assuming worst-case `O(1)`.** Hash tables give expected `O(1)`, not a
  guarantee. A malicious input that collides in the same bucket can force
  `O(n)` lookups; Java mitigates this by treeifying long buckets, and Python
  randomizes string hashes.
- **Using `==` on boxed Java keys.** `Integer` or `Character` comparisons with
  `==` compare references outside the cached small range. Use `.equals` or
  primitive arrays when the alphabet is small.
- **Forgetting to free in C.** There is no standard hash table in C17; if you
  implement open addressing manually, allocate and free every buffer on every
  return path. For fixed lowercase input, the 26-slot stack array is simpler
  and leak-free.
- **Off-by-one in bucket math.** `ch - 'a'` assumes lowercase ASCII letters.
  Uppercase or digits produce negative or out-of-range indices; normalize input
  or switch to a general dictionary.
- **Empty string.** `n = 0` means the string token is absent; output `-1` and
  a newline rather than attempting to read a character.
:::

## Practice

Open the **Sheet** tab and filter by chapter `strings/hash-maps-sets` or tags
such as `hash-map`, `hash-set`, and `counting`.

- Implement the first-unique-character scan in all four languages and run the
  seven cases in `tests.json`, including empty input and strings that repeat
  every letter.
- Replace the fixed 26-slot table with the language's general hash map and
  support digits, uppercase letters, and spaces as keys.
- Check whether two strings are anagrams using one frequency map: increment for
  the first string, decrement for the second, and verify all buckets return to
  zero.
- Find all duplicate values in an integer array with a hash set in `O(n)` time,
  then compare against sorting when the output must be sorted.
- Group words by their sorted character signature using a hash map from
  signature to list, and explain why sorting each word gives `O(n * m log m)`
  total work for total length `m`.
- Simulate a small open-addressing hash table with linear probing on paper:
  insert keys that collide, handle tombstones on delete, and check the load
  factor threshold for resizing.
