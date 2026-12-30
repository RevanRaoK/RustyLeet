---
title: Prefix Trie
volume: heaps-tries
slug: heaps-tries/prefix-trie
summary: Store words in a character tree for fast lookups and prefix queries.
est_minutes: 18
advanced: false
---

## Why Tries Exist

A hash set answers exact word lookups in expected `O(1)`, but it knows nothing
about shared beginnings. To list or count all words that start with `"ca"`,
a hash set must scan every stored word, costing `O(total characters)` per
query. A prefix trie instead stores characters along tree edges so every
common prefix is represented by one shared path.

Starting at the root, reading a word follows one child pointer per character.
A node marked terminal records that some inserted word ends there, so `"cat"`
and `"car"` diverge only at the last edge after sharing `c - a`. Prefix queries
simply stop at the end of the prefix; the subtree below that node contains
exactly the words with that prefix. Searching, inserting, and prefix counting
then cost `O(length of the query)` rather than depending on how many words are
stored.

## Visual: Sharing Branches in a Character Tree

:::visualizer kind=tree_heap_trie title="Insert words and count a prefix"
:::

The trace starts with an empty root and inserts `"cat"`, `"car"`, and `"dog"`.
Each inserted character either follows an existing edge or creates a new node.
The active node is the character just processed, highlighted nodes trace the
current word path, and each node's stored value is the number of distinct
words in its subtree. Inserting `"car"` reuses the `c` and `a` nodes and only
adds `r`; inserting `"dog"` branches directly from the root at `d`.

The final query follows prefix `"ca"` through the shared path and reads the
subtree count at node `a`, which is `2` because both `"cat"` and `"car"` pass
through it. Terminals sit at the `t` node of `"cat"` and the `r` node of
`"car"`; the `a` node itself is a prefix but not a word, which is why exact
lookup and prefix count are separate operations.

## Brute Force: Store a List and Filter

The simplest implementation keeps inserted words in a list. Exact lookup scans
the list comparing strings, and counting words with a prefix checks every word
with a startswith test. Both cost `O(n * L)` for `n` words of average length
`L` per query. Repeated duplicate insertion can also bloat the list unless you
search before appending.

For small dictionaries this is fine and few lines of code, but it repeatedly
re-reads characters that many words share. With thousands of words and prefix
queries, the total work scales with the whole dictionary instead of the query
length.

## Bottleneck: Rechecking Shared Characters

Every word beginning with `"inter"` repeats the same five character checks in
the brute force. Sharing those checks means storing the branching structure
once: each node represents a prefix, and its outgoing edges represent the next
character. A trie's node count grows with total inserted characters, not with
the product of words and lengths, and each operation touches only the
characters along one path.

Two details keep the operations fast. Use a fixed 26-slot child table for
lowercase ASCII letters to make each edge step constant time, and store a
subtree word count per node so prefix counting does not traverse the subtree.
When inserting an already present word, do not increment any counts; the trie
represents a set of distinct words, not a multiset.

## Optimal: Insert, Exact Query, and Prefix Count in Linear Query Time

Each operation takes `O(m)` time where `m` is the word or prefix length, plus
`O(1)` per character edge step. Space is `O(total distinct characters * 26)`
with fixed arrays, or `O(total distinct characters)` with sparse maps. For a
set of lowercase words fitting comfortably in memory, fixed arrays are simple
and cache-friendly.

```text
nodes = [Node(next[26] = -1, terminal = false, subtree = 0)]
insert(word):
    path = [0]; cur = 0
    for ch in word:
        c = ch - 'a'
        if nodes[cur].next[c] is empty:
            nodes[cur].next[c] = new Node
        cur = nodes[cur].next[c]
        path.append(cur)
    if nodes[cur].terminal: return          # duplicate: count unchanged
    nodes[cur].terminal = true
    for id in path:
        nodes[id].subtree += 1

contains(word):
    cur = 0
    for ch in word:
        cur = nodes[cur].next[ch - 'a']
        if missing: return false
    return nodes[cur].terminal

count_prefix(prefix):
    cur = 0
    for ch in prefix:
        cur = nodes[cur].next[ch - 'a']
        if missing: return 0
    return nodes[cur].subtree
```

The path list in `insert` lets us update subtree counts only after confirming
the word is new. If duplicates should be counted with multiplicity, increment
the counts on every insert instead and document that choice.

## Code in Four Languages

Input begins with `q`, followed by `q` operation tokens where each operation
takes one lowercase word argument:

- `I word`: insert `word`; inserting an existing word changes nothing.
- `Q word`: print `yes` if the exact word is stored, otherwise `no`.
- `C prefix`: print the number of distinct stored words starting with
  `prefix`, or `0` if the prefix is absent.

All words are assumed to contain lowercase ASCII letters `a` through `z`.

- **C++20** (`solution.cpp`): a `Trie` class with a `std::vector<Node>` where
  `Node` holds `std::array<int, 26>` and subtree metadata.
- **C17** (`solution.c`): a growable `Node` array with `realloc` checks, a
  temporary `malloc` path buffer freed on every branch, and complete cleanup.
- **Python 3.12+** (`solution.py`): lists of child lists, terminals, and
  subtree counts with annotated methods.
- **Java** (`Solution.java`): one `public class Solution` with resizable
  `int[][] next` rows and `Arrays.fill` initialization.

The insert loop is shared in shape across all four: traverse or create the
edge, remember the node index, then after checking the terminal flag update
every node on the path:

C++20:

```cpp
if (nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)] < 0) {
    int id = static_cast<int>(nodes.size());
    nodes.emplace_back();
    nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)] = id;
}
cur = nodes[static_cast<std::size_t>(cur)].next[static_cast<std::size_t>(c)];
path.push_back(cur);
```

C17:

```c
if (trie->nodes[cur].next[c] < 0) {
    int id = trie_add(trie);
    if (id < 0) {
        free(path);
        return;
    }
    trie->nodes[cur].next[c] = id;
}
cur = trie->nodes[cur].next[c];
path[i + 1] = cur;
```

Python 3.12+:

```python
nxt = self.next[cur][c]
if nxt < 0:
    nxt = self.add_node()
    self.next[cur][c] = nxt
cur = nxt
path.append(cur)
```

Java:

```java
if (next[cur][c] < 0) {
    next[cur][c] = addNode();
}
cur = next[cur][c];
path[i + 1] = cur;
```

## Dry Run: Insert `"cat"`, `"car"`, `"dog"`, Count `"ca"`

1. **Insert `"cat"`.** From root create `c`, then `a`, then `t`. Mark `t`
   terminal. Increment subtree counts on root, `c`, `a`, `t` to `1`.
2. **Insert `"car"`.** Follow existing `c` and `a`; create `r` under `a` and
   mark it terminal. Path is root, `c`, `a`, `r`; add one to each. Now root,
   `c`, and `a` have count `2`, while `t` and `r` each have count `1`.
3. **Insert `"dog"`.** Create `d` under root, then `o`, then `g`; mark `g`
   terminal. Root count becomes `3`; `d`, `o`, `g` each hold `1`.
4. **Count prefix `"ca"`.** Follow `c` from root, then `a`. The stored subtree
   count at `a` is `2`, so print `2`.
5. **Exact query `"ca"`.** The same walk ends at `a`, but `a` is not terminal,
   so exact lookup would print `no` even though two words have that prefix.
6. **Exact query `"cat"`.** Walk `c - a - t`; `t` is terminal, so print `yes`.
   Reinserting `"cat"` finds `t` already terminal and leaves counts unchanged.

## Proof: Trie Paths Correspond to Prefixes

:::proof title="Invariant on stored words and subtree counts"
Claim: after any sequence of insertions, walking the characters of a word `w`
from the root succeeds if and only if `w` is a prefix of a stored word, and
the terminal flag at the final node is true exactly when `w` itself is stored.
Moreover, each node's `subtree` value equals the number of distinct stored
words whose paths pass through that node.

Base case: initially no words are stored. The root exists with no children, no
word path can be followed, and every node's subtree count equals the number of
stored words passing through it, which is zero.

Insertion: let `w` be inserted. If `w` is already terminal at the end of its
path, the algorithm returns without changing the trie, so all claims remain
true. Otherwise, each character of `w` either follows an existing edge or
creates one new node. The resulting path from the root spells `w`, so `w`
becomes a prefix of a stored word; marking its final node terminal records that
`w` is now stored. Existing edges are not removed or redirected, so paths for
all previously stored words still exist and their terminal markers are
untouched. The inserted word is distinct from all old words, and its path
passes through exactly the nodes in `path`, each of which receives `+1`. No
other node's count changes, so the count invariant is preserved.

Exact lookup walks the characters of the query; an edge exists at every step
exactly when the query sequence is a prefix path in the trie. Returning the
terminal flag at the end therefore reports whether the full query is stored.
Prefix count follows the same walk; if any edge is missing, no stored word can
start with that prefix and the result is zero. Otherwise every stored word with
that prefix has a path passing through the reached node, and the count
invariant says the stored value is exactly their number.

Termination: each character consumes one query position and operations are
linear in query length. No cycles exist because every new node is a leaf
reachable by a longer string from the root.
:::

## Edge Cases and Common Mistakes

:::callout title="Trie pitfalls"
- **Prefix is not a word.** Walking `"ca"` reaches node `a`, but exact lookup
  must check the terminal flag; otherwise prefixes would falsely report `yes`.
- **Duplicate insertions.** Inserting the same word twice must not double the
  subtree counts if the trie represents a set. Decide the semantics and update
  counts consistently.
- **Counts not updated on existing path nodes.** When a new word shares a
  prefix, every node on its path including the root needs `+1`, not just newly
  created nodes.
- **Missing edge returns zero, not a crash.** Both exact lookup and prefix
  count must stop safely when a character has no child.
- **Reallocation invalidation in C.** Growing the node array can move memory;
  store indices rather than pointers and update parent links after the grow.
- **Character range.** Only lowercase `a` to `z` are mapped to indices `0` to
  `25`; validate or document input assumptions so out-of-range characters do
  not index outside the table.
- **Memory cleanup.** The C path buffer must be freed on duplicate and error
  paths too, and the node array freed once at exit.
:::

## Practice

Filter the **Sheet** tab by `heaps-tries/prefix-trie` for string-tree tasks.
Sketch the trie on paper before writing code.

- Implement `startswith(prefix)` and `list_words(prefix)` by walking to the
  prefix node and traversing its subtree lexicographically.
- Add deletion of a word by clearing its terminal flag and decrementing counts
  along its path; prune nodes only if their subtree count becomes zero.
- Count how many other words have a given word as a proper prefix using subtree
  counts minus the terminal flag.
- Replace the 26-slot table with a map for a generic alphabet and compare
  memory tradeoffs.
- Use a trie of bit strings to find the maximum XOR pair with a partner, or to
  implement a binary prefix search.
- Run all seven cases in `tests.json`, including empty trie queries, duplicate
  insertions, shared prefixes, single characters, and unsorted insert order.
