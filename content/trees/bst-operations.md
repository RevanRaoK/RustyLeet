---
title: BST Operations
volume: trees
slug: trees/bst-operations
summary: Insert, delete, search, and validate binary search tree ordering invariants.
est_minutes: 16
advanced: false
---

## Why Binary Search Trees Exist

A sorted array answers lookups in `O(log n)`, but inserting into its middle
requires shifting half the elements. A linked list inserts in constant time
once you find a position, but search is linear. A binary search tree keeps the
sorted-order promise while preserving pointer-based insertion and deletion:
for every node, all keys in its left subtree are smaller and all keys in its
right subtree are larger.

That invariant turns search into binary search on a tree. At each node one
comparison chooses a single child, so a lookup follows one root-to-leaf path
instead of inspecting every node. Insert walks the same path and attaches the
new key at the first empty child slot. Delete is the interesting one because
removing an internal node must preserve both the ordering and the connectivity
of its subtrees.

## Visual: Growing and Pruning a BST

:::visualizer kind=tree_heap_trie title="Insert, search, duplicate, and delete on a BST"
:::

The trace starts from an empty tree and inserts `50, 30, 70, 20, 40, 60`.
After those steps the root `50` has left child `30` (with children `20` and
`40`) and right child `70` (with left child `60`). The active node shows where
the latest operation stopped, and the compare highlights mark the parent and
new child on an insertion or the endpoints of a search.

Next comes a successful search for `40`, then an unsuccessful search for `45`
that stops at the node whose missing child would hold it. Inserting `30` again
demonstrates the duplicate policy: the existing key is found and nothing
changes. Finally deleting `30` shows the two-child case. Its in-order
successor is the smallest key in its right subtree, namely `40`; `40` moves up
into that position and the old slot is unlinked. The final in-order order is
`20 40 50 60 70`.

## Brute Force: Keep an Unsorted Bag and Scan

The simplest container for dynamic keys is an unsorted list. Search and delete
both scan every element, costing `O(n)` per operation, while insertion can
append at the end in `O(1)`. If each delete removes by shifting, it can also
cost `O(n)`. Across `q` operations the worst case is `O(q n)` and printing in
sorted order requires a separate `O(n log n)` sort.

This is acceptable for tiny collections and easy to get right, but it ignores
the order that repeated comparisons reveal. Every scan re-answers questions
that the structure could have answered from one comparison path.

## Bottleneck: Maintaining Sorted Order Under Edits

A sorted array fixes search but makes insertion and deletion expensive because
contiguous memory requires shifting. A balanced search structure would solve
that, but building one introduces rotation bookkeeping. A plain binary search
tree is the middle ground: search, insert, and delete all follow a single path
whose length is the tree height.

The catch is that height depends on insertion order. Inserting already sorted
keys into an unbalanced BST produces a chain of height `n - 1`, so all
operations degrade to `O(n)`. Even so, the BST is the foundational shape; the
advanced section explains how balanced variants bound the height without
changing the ordering invariant. For a plain BST, average height on random
insertions is `O(log n)`, best case is `O(log n)`, and worst case is `O(n)`.

Deletion is where invariants most often break. A node has three cases:
no child, one child, or two children. For zero children the parent's link
becomes empty; for one child the link skips straight to that child; for two
children one subtree must supply a replacement key that is larger than every
left key and smaller than every right key. The in-order successor, the
leftmost node of the right subtree, satisfies both bounds. Copy its key into
the target node, then delete the successor from its old location, which has no
left child and therefore reduces to the easy one-child case.

## Optimal: Path-Stepping Operations With `O(h)` Cost

Search, insert, and delete all run in `O(h)` time and `O(1)` extra space,
where `h` is the tree height. In-order traversal runs in `O(n)` with an
explicit stack of height at most `h`.

```text
insert(x):
    if root is null: root = new node
    cur = root
    loop:
        if x == cur.key: return          # duplicate policy: ignore
        if x < cur.key:
            if cur.left is null: cur.left = new node; return
            cur = cur.left
        else:
            if cur.right is null: cur.right = new node; return
            cur = cur.right

delete(x):
    locate node cur with parent p
    if cur has two children:
        succ = leftmost node in cur.right
        cur.key = succ.key
        unlink succ from its parent using succ.right
    else:
        child = existing child or null
        replace p's link to cur with child (or root if p is null)
```

The duplicate policy is a deliberate choice. Ignoring equal keys keeps every
key unique, which makes search and successor semantics unambiguous. Some
applications instead store a count per key or route duplicates consistently
to one side; whichever you pick, keep it consistent across insert, delete, and
search.

## Code in Four Languages

The stdin format starts with the operation count `q`. Each of the next `q`
lines, or whitespace-separated tokens, is one of:

- `I x`: insert `x`; duplicates are ignored.
- `D x`: delete `x` if present; deleting a two-child node uses its in-order
  successor.
- `S x`: print `yes` if `x` is present, otherwise `no`.
- `P`: print the in-order keys separated by single spaces, or `empty` when the
  tree has no nodes.

- **C++20** (`solution.cpp`): a `Bst` class over `std::vector<Node>` with
  left/right indices and a `std::vector` traversal stack.
- **C17** (`solution.c`): a growable `Node` array owned by `Bst`, freed once at
  the end, with `malloc`/`realloc` checks and `PRId64` formatting.
- **Python 3.12+** (`solution.py`): parallel `values`, `left`, and `right`
  lists with annotated methods.
- **Java** (`Solution.java`): one `public class Solution` with resizable
  primitive arrays and an `int[]` traversal stack.

All four implement the same in-order successor deletion. The core of deletion
in C++20:

```cpp
int succ_parent = cur;
int succ = nodes[cur].right;
while (nodes[succ].left >= 0) {
    succ_parent = succ;
    succ = nodes[succ].left;
}
nodes[cur].value = nodes[succ].value;
int replacement = nodes[succ].right;
if (succ_parent == cur) {
    nodes[succ_parent].right = replacement;
} else {
    nodes[succ_parent].left = replacement;
}
```

C17:

```c
int succ_parent = cur;
int succ = tree->nodes[cur].right;
while (tree->nodes[succ].left >= 0) {
    succ_parent = succ;
    succ = tree->nodes[succ].left;
}
tree->nodes[cur].value = tree->nodes[succ].value;
int replacement = tree->nodes[succ].right;
if (succ_parent == cur) {
    tree->nodes[succ_parent].right = replacement;
} else {
    tree->nodes[succ_parent].left = replacement;
}
```

Python 3.12+:

```python
succ_parent = cur
succ = self.right[cur]
while self.left[succ] >= 0:
    succ_parent = succ
    succ = self.left[succ]
self.values[cur] = self.values[succ]
replacement = self.right[succ]
if succ_parent == cur:
    self.right[succ_parent] = replacement
else:
    self.left[succ_parent] = replacement
```

Java:

```java
int succParent = cur;
int succ = right[cur];
while (left[succ] >= 0) {
    succParent = succ;
    succ = left[succ];
}
values[cur] = values[succ];
int replacement = right[succ];
if (succParent == cur) {
    right[succParent] = replacement;
} else {
    left[succParent] = replacement;
}
```

## Dry Run: Inserting Then Deleting Two-Children `30`

Start empty and insert `50, 30, 70, 20, 40, 60`.

1. `50` becomes the root.
2. `30 < 50` goes left to an empty slot; `30` becomes left child.
3. `70 > 50` becomes right child of `50`.
4. `20 < 50`, then `20 < 30`, becomes left child of `30`.
5. `40 < 50`, `40 > 30`, becomes right child of `30`.
6. `60 > 50`, then `60 < 70`, becomes left child of `70`.

Searching `40`: compare with `50` (go left), `30` (go right), find `40`.
Searching `45`: `45 < 50`, `45 > 30`, `45 > 40`, then the right child of `40`
is empty, so report `no`. Inserting `30` again compares equal at the existing
`30` node and leaves the tree untouched.

Deleting `30`: the node has both `20` and `40` as children. Walk to the
successor: start at `30.right = 40`, which has no left child, so `40` is the
successor. Copy `40` into the node that held `30`, then replace that node's
right pointer with the successor's right child, which is empty. The left child
`20` stays attached. The resulting in-order walk is `20 40 50 60 70`.

## Proof: The BST Invariant Survives Every Operation

:::proof title="Induction on operations"
Claim: after every operation, for every node `v`, every key in `v`'s left
subtree is less than `v.key`, every key in `v`'s right subtree is greater than
`v.key`, and duplicate keys are absent.

Base case: the empty tree satisfies the ordering condition vacuously.

Insertion: walking from the root follows the same comparison rule as search.
The new key is attached at an empty child slot of a parent `p` on the search
path. If it was attached on the left of `p`, then `x < p.key`; for every
ancestor where the path went left or right, `x` lies in the correct bounding
interval by transitivity of `<`. All other edges are unchanged, so old
invariants hold. If the key already exists, the tree is unchanged.

Deletion: for zero or one child, the parent link skips to the existing child.
That child subtree already lies entirely on the correct side of every ancestor,
so reconnecting it preserves the invariant. For two children, let `s` be the
leftmost node in the right subtree of the target `t`. All keys in `t.left`
are below `t.key < s.key`, and all other keys in `t.right` are greater than or
equal to `s.key` and, because keys are unique, strictly greater. Replacing
`t.key` with `s.key` therefore keeps it between the two subtrees. Node `s` has
no left child, so unlinking it and promoting its right child is the one-child
case, which preserves order in the right subtree.

Every one of the four implementations shares this logic, so every in-order
walk returns keys in strictly increasing order.
:::

## Edge Cases and Common Mistakes

:::callout title="BST pitfalls"
- **Duplicate policy drift.** Insert ignores equal keys, so delete and search
  treat keys as unique. Mixing in a count or placing duplicates inconsistently
  breaks successor reasoning.
- **Deleting a two-child root.** The parent pointer is absent for the root;
  copying the successor key into the root avoids changing the root link.
- **Successor has a right child.** The leftmost node of the right subtree can
  still own a right subtree; attach that subtree to the successor's parent
  before dropping the successor.
- **Parent-link direction.** When unlinking, check whether the parent's left
  or right pointer pointed to the removed node, including the special case
  where the successor is the target's direct right child.
- **Empty tree printing.** `P` must print `empty`, not a blank line, and
  search/delete on an empty tree must not dereference `root`.
- **Skewed input.** Sorted insertions create a chain; recursive traversals can
  overflow the stack. The snippets use iterative loops and an explicit stack.
- **Signed comparisons.** Use 64-bit signed values consistently; keys may be
  negative and formatting must use the right signed specifier in C.
:::

:::advanced
## Balanced BST Variants

A plain BST has no mechanism to stop adversarial insertion order from building
a chain. Self-balancing trees add local restructuring rules that keep height
`O(log n)` without changing the binary search ordering invariant.

An **AVL tree** stores the height of each node and requires the heights of its
two child subtrees to differ by at most one. After an insertion or deletion,
walk back up from the modified node and apply single or double rotations to
the first unbalanced ancestor. A rotation preserves in-order sequence while
reducing height, and the height balance guarantees lookups stay logarithmic.

A **red-black tree** instead colors nodes red or black and enforces rules such
as equal black height on every root-to-leaf path and no red node with a red
child. It allows slightly looser balance than an AVL tree but needs fewer
rotations on updates, which is why many standard library ordered maps use it.
Both structures store `O(n)` nodes and guarantee `O(log n)` search, insert,
and delete in the worst case.

For many interview and offline problems, a simpler sorted array plus binary
search or a heap suffices. Reach for a balanced tree when you need ordered
predecessor/successor queries, dynamic rank, or range scans under frequent
inserts and deletes. In Rust, `BTreeMap` and `BTreeSet` provide a balanced
ordered map in the standard library; in C++ that role belongs to `std::map`
and `std::set`. Knowing how rotations maintain balance helps you reason about
them, but the interface matters more: sorted order plus logarithmic height.
:::

## Practice

Filter the **Sheet** tab by `trees/bst-operations` for insertion, deletion, and
validation tasks. Write the three deletion cases on paper before coding.

- Validate whether an arbitrary binary tree is a BST by passing lower and upper
  bounds down the recursion rather than comparing only parent and child.
- Implement k-th smallest and floor/ceiling queries by carrying subtree sizes
  or walking the search path with a running comparison.
- Delete a key using its in-order predecessor instead of its successor and
  confirm the in-order output is identical.
- Count how many distinct insertion orders produce the same BST shape.
- Run the seven cases in `tests.json`, covering the empty tree, duplicates,
  leaf, one-child, two-child, and root deletions, and verify all four
  languages byte for byte.
