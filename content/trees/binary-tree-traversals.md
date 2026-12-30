---
title: Binary Tree Traversals
volume: trees
slug: trees/binary-tree-traversals
summary: Visit nodes in preorder, inorder, postorder, and level order.
est_minutes: 14
advanced: false
---

## Why Traversals Matter

A binary tree is a collection of nodes where each node points to at most two
children, usually named left and right. Unlike an array, there is no single
index order that makes every tree algorithm obvious. Traversal is how we turn
the linked shape into a sequence we can print, validate, copy, or feed into
another procedure.

Different visit orders answer different questions. Preorder hits a parent
before its children, which is handy for cloning a tree or writing it as a
serialized stream. Inorder visits the left subtree, then the node, then the
right subtree; on a binary search tree that produces sorted keys. Postorder
visits children before the parent, which fits bottom-up aggregation and safe
node deletion. Level order walks the tree row by row with a queue and exposes
depth and width directly. Four short rules, one small vocabulary, and a large
share of tree work becomes a matter of picking the right order.

## Visual: Walking a Small Tree

:::visualizer kind=tree_heap_trie title="Preorder traversal on a small tree"
:::

The trace builds the level-order example `4 2 6 1 3 null 7`, so the root `4`
has left child `2` and right child `6`, while `2` owns children `1` and `3`
and `6` has only a right child `7`. Each visit step makes the current node
active and keeps every already-visited node highlighted. The call enters `4`,
descends through `2`, reaches leaf `1`, returns, visits `3`, then finishes the
left subtree before moving to `6` and its right child `7`. Exit steps show the
moment a recursive call hands control back to its parent.

Watch the order in which active nodes appear: `4, 2, 1, 3, 6, 7`. That is
preorder, and it always finishes one whole subtree before touching the next.
Once the visit-before-children habit is clear, move the recording line between
the two recursive calls to get inorder, or after both calls to get postorder.

## Brute Force: Search Every Node Repeatedly

A naive way to walk a tree is to find each node by scanning the entire tree
from the root for every output position. For example, to emit the k-th value
in preorder you can repeatedly descend and return to the root, counting nodes
you pass until reaching k, then restart from scratch for the next position.
This works for any tree shape and is easy to describe, but it performs `O(n)`
work for each of the `n` output values, so the total time is `O(n^2)`.

The brute force is also wasteful in memory pressure and call count even when
the shape is balanced. Every restart forgets which branches have already been
explored, which is exactly the information a good traversal must preserve.

## Bottleneck: Forgetting Where the Walk Left Off

The repeated scans fail because a tree has no index arithmetic that jumps
straight to the next node. The only route between two nodes runs through
their lowest common ancestor. To visit every node once, the algorithm must
remember the descent path while children are still pending, or keep a frontier
of nodes discovered but not yet expanded.

For recursive depth-first traversals, the call stack supplies exactly that
memory. Entering a node is a call frame, finishing a child returns to a frame
that still knows the other child remains, and returning from a completed
subtree automatically hands the result back. For level order, a FIFO queue
replaces the stack: nodes enter in the order their parents are visited, so
every node at distance `d` leaves before any node at distance `d + 1`.

The other bottleneck to avoid is allocation. Building a fresh list at every
call or copying whole subtrees makes an otherwise linear walk quadratic or
memory hungry. Pass one mutable output container down the recursion and append
each visited value exactly once.

## Optimal: One Linear Pass Per Order

Each of the four standard traversals visits every node and each edge a
constant number of times, so all of them run in `O(n)` time and use `O(h)`
auxiliary space for recursion or queue storage, where `h` is the tree height.
On a balanced tree `h = O(log n)`; on a skewed tree `h` can be `n`, which is
worth remembering before writing recursion on hostile input.

```text
preorder(node):
    if node is null: return
    visit(node)
    preorder(node.left)
    preorder(node.right)

inorder(node):
    if node is null: return
    inorder(node.left)
    visit(node)
    inorder(node.right)

postorder(node):
    if node is null: return
    postorder(node.left)
    postorder(node.right)
    visit(node)
```

Level order needs a queue instead of recursion:

```text
queue = [root] if root exists
while queue is not empty:
    node = pop_front(queue)
    visit(node)
    push_back left child if it exists
    push_back right child if it exists
```

The only difference between the first three functions is where `visit(node)`
sits relative to the recursive calls. If you can remember one template, you
have all three.

## Code in Four Languages

The stdin protocol encodes a binary tree in level-order slots. The first token
is the number of slots `m`, followed by `m` whitespace-separated tokens, each
either a decimal integer or `null`. Slot `i > 0` belongs to parent
`(i - 1) / 2`; an odd slot is a left child and an even slot is a right child.
A non-null token whose parent slot is missing is ignored so malformed tails
cannot invent disconnected nodes. Output is four lines: preorder, inorder,
postorder, and level order. Values in each line are separated by a single
space; an empty tree prints four blank lines.

- **C++20** (`solution.cpp`): `std::vector` nodes with left and right child indices and
  portable standard headers only.
- **C17** (`solution.c`): `malloc`-owned arrays of nodes, explicit `left` and
  `right` fields, and complete cleanup on every exit path.
- **Python 3.12+** (`solution.py`): annotated lists and a byte-token check for
  `null`.
- **Java** (`Solution.java`): one `public class Solution` with `long[]`
  values and `left`/`right` index arrays.

All four share the same recursive visit order and use a simple array-backed
queue for level order:

C++20:

```cpp
static void preorder(const std::vector<Node>& nodes, int id,
                     std::vector<std::int64_t>& out) {
    if (id < 0) {
        return;
    }
    out.push_back(nodes[static_cast<std::size_t>(id)].value);
    preorder(nodes, nodes[static_cast<std::size_t>(id)].left, out);
    preorder(nodes, nodes[static_cast<std::size_t>(id)].right, out);
}
```

The fixed `left`/`right` fields keep the missing-left-child shape intact;
each language stores those two indices separately rather than appending
children into a shiftable list.

C17:

```c
static void preorder(const Node *nodes, int id, int64_t *out, size_t *len) {
    if (id < 0) {
        return;
    }
    out[(*len)++] = nodes[id].value;
    preorder(nodes, nodes[id].left, out, len);
    preorder(nodes, nodes[id].right, out, len);
}
```

Python 3.12+:

```python
def preorder(values: list[int], left: list[int], right: list[int], node: int, out: list[int]) -> None:
    if node < 0:
        return
    out.append(values[node])
    preorder(values, left, right, left[node], out)
    preorder(values, left, right, right[node], out)
```

Java:

```java
private static void preorder(long[] values, int[] left, int[] right,
                             int node, StringBuilder out) {
    if (node < 0) {
        return;
    }
    appendValue(out, values[node]);
    preorder(values, left, right, left[node], out);
    preorder(values, left, right, right[node], out);
}
```

## Dry Run: Level-Order Slots to Four Sequences

Take the input `7` followed by `4 2 6 1 3 5 7`. Every slot is populated and
the tree is the complete depth-2 binary tree rooted at `4`. The slots map as
follows: slot 0 is root `4`; slot 1 is left child `2`; slot 2 is right child
`6`; slots 3 and 4 are children `1` and `3` of `2`; slots 5 and 6 are children
`5` and `7` of `6`.

1. **Preorder.** Visit `4`, recurse left to `2`, visit `2`, go to `1` (leaf),
   then `3` (leaf), return to `4`, recurse right to `6`, visit `6`, then `5`
   and `7`. Result: `4 2 1 3 6 5 7`.
2. **Inorder.** Finish the left subtree of `4` first: `1`, `2`, `3`. Then
   visit `4`. Then the right subtree: `5`, `6`, `7`. Result:
   `1 2 3 4 5 6 7`.
3. **Postorder.** Left subtree first: `1`, `3`, then parent `2`; right subtree
   next: `5`, `7`, then parent `6`; finally root `4`. Result:
   `1 3 2 5 7 6 4`.
4. **Level order.** Queue starts with `[4]`. Processing `4` emits `4` and
   enqueues `2`, `6`; processing `2` emits `2` and enqueues `1`, `3`;
   processing `6` emits `6` and enqueues `5`, `7`; the leaves then emit in
   queue order. Result: `4 2 6 1 3 5 7`.

For the sparse input `8` followed by `5 3 8 null 4 null 9 null`, slot 3 is
`null`, so node `3` has no left child; slot 4 holds `4`, its right child.
The traversals skip the null slots and produce the four expected lines with
five values each. Empty input `0` creates no root, so all four lines are empty.

## Proof: Every Node Is Visited Exactly Once

:::proof title="Structural induction on the tree"
Claim: for any finite binary tree, `preorder` appends each node's value
exactly once, with every node before its descendants; the other orders satisfy
their analogous rules.

Base case: the empty tree has no nodes, so the call returns immediately and
appends nothing. A single node appends its value once and both child calls
return on empty trees.

Inductive step: suppose a node `v` has left subtree `L` and right subtree `R`,
both strictly smaller than the tree rooted at `v`. By induction, preorder on
`L` appends every node of `L` exactly once and preorder on `R` appends every
node of `R` exactly once. The root call appends `v` once before both calls.
The three sets of nodes are disjoint and together cover the whole tree, so
each node appears once; because `v` is appended first, it precedes every
descendant. Moving the append between the calls yields inorder, and moving it
after both yields postorder, with the same partition argument.

For level order, the queue contains each discovered node exactly once: the
root is enqueued once, and each node enqueues each of its children once when
dequeued. Since a tree has no cycles and every node has exactly one parent,
no node is enqueued twice. Every non-root node is eventually enqueued when its
parent is processed, and FIFO order processes all nodes at depth `d` before
any node at depth `d + 1`. Therefore level order emits every node once in
nondecreasing depth order.
:::

## Edge Cases and Common Mistakes

:::callout title="Traversal pitfalls"
- **Empty tree.** `m = 0` must still print four newline-terminated lines, not
  zero output and not a crash on a missing root.
- **Missing parent slot.** A non-null token whose parent slot is `null` is
  unreachable. Ignore it rather than attaching it to a wrong parent.
- **Value sentinel confusion.** A real value can be `-1` or `0`; use the
  literal token `null` for absent slots instead of a magic number.
- **Recursion depth on skewed input.** A chain of `n` nodes uses `n` stack
  frames. Acceptable for modest tests, but production code handling huge
  adversarial trees should switch to an explicit stack.
- **Forgetting the queue order.** Level order pushes left before right. Swap
  those pushes and the output mirrors each level's children.
- **Mixing up traversal names.** Preorder is node-left-right, inorder is
  left-node-right, postorder is left-right-node. The visit line moves; nothing
  else changes.
- **Spacing and empty lines.** Every line ends with `\n`, including a line
  with no values, and values are separated by single spaces with no trailing
  space.
:::

## Practice

Use the **Sheet** tab and filter by the chapter `trees/binary-tree-traversals`
to find problems that ask you to print or transform trees. After solving each
one, state which traversal order you used and why the other orders would be
awkward.

- Reconstruct a binary tree from preorder and inorder sequences, then verify
  your result by printing all four traversals.
- Write iterative versions of preorder, inorder, and postorder that use an
  explicit stack, and compare their output with the recursive snippets.
- Compute the right-side view of a tree by keeping only the last node at each
  level during a level-order scan.
- Serialize a tree with `null` tokens and parse it back into the same level
  slot format used by this chapter's snippets.
- Test the local runner with the empty, single-node, skewed, and sparse cases
  in `tests.json` and confirm every line matches byte for byte.
