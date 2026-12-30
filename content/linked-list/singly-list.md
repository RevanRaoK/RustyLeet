---
title: Singly Linked List
volume: linked-list
slug: linked-list/singly-list
summary: Build, traverse, and splice one-way node chains using pointer updates.
est_minutes: 12
advanced: false
---

## Why Singly Linked Lists Exist

An array stores its elements in one uninterrupted block, so inserting or
deleting near the front forces every later element to shift. A singly linked
list trades contiguous storage for a chain of small nodes: each node holds one
value and one link to the node that follows it. The list is nothing more than
a handle to the first node, called the head. Once you hold a node, stepping
forward costs one pointer read, and rewiring a single link can insert or remove
a node without moving any other value.

That flexibility has a price. You cannot jump to index `k` in constant time
because the machine has no way to compute the address of node `k` from the
head. Any operation that names a position must walk from the head until the
position arrives. Linked lists are a good fit when you repeatedly splice known
locations, model queues or adjacency chains, or need stable node addresses
that survive relinking. They are a poor fit when you need random access or
cache-friendly sequential scans.

This chapter builds a one-way chain with explicit nodes and then uses three
operations to keep the mechanics honest: searching and deleting a value,
inserting before an index, and reversing the whole chain. Every operation is a
small lesson in pointer discipline.

## Visual: Following and Splicing a Chain

:::visualizer kind=linear_node title="Traversing, deleting, and inserting in a singly linked list"
:::

The trace starts with the chain `n0(4) -> n1(7) -> n2(1) -> n3(9) -> null`.
Node boxes carry a value and a `next` readout; pointer chips under the boxes
show where `head`, `prev`, `curr`, and `new` currently point. A dashed edge
would mean the tail links back into the chain, which does not happen here.

Step through the first walk to see `curr` slide from node to node until it
becomes null. Then the delete phase searches for 7: `curr` stops on `n1`,
`prev` sits on `n0`, and the unlink step moves `n0.next` past the removed node
to `n2`. The insert phase walks two links to reach index 2, creates `n4(5)`,
points it at `n3`, and links `n2` to `n4`. The final traversal reads
`4 1 5 9`.

## Brute Force: Rebuild With Arrays

If you are allowed to ignore the linked structure, every operation is easy on
an array. Copy the chain into a vector, perform the delete or insert with a
loop that shifts the suffix, and rebuild a fresh chain from the vector.

```text
values = traverse(head)
for each delete value x:
    find first index with values[i] == x and shift left
for insert (pos, value):
    shift right from pos and write value
head = rebuild(values)
```

The output is correct, and the code is hard to get wrong. The catch is that
each edit copies or shifts `O(n)` entries, and rebuilding allocates a fresh
node for every element even when one link could have done the job. For a
sequence of `q` edits the total cost becomes `O(n + q * n)`, which turns a
linear workload quadratic.

## Bottleneck: Walking Is Required, Copying Is Not

In a singly linked list, finding a position or value still costs `O(n)`
because there are no backward links and no index arithmetic. That search cost
is intrinsic. What the array rebuild adds on top is unnecessary: after the
walk finds the node, only two links change. Deleting a node `curr` needs the
node before it, `prev`, and the line `prev.next = curr.next` (or `head =
curr.next` when deleting the head). Inserting a new node before `curr` needs
`prev`, then `new.next = curr` followed by `prev.next = new`.

The only subtlety is keeping `prev` one step behind `curr` during the search.
Start both at the boundary: `prev = null`, `curr = head`. Each time `curr`
does not match, set `prev = curr` and `curr = curr.next`. When the loop stops,
`prev` is either null, meaning the edit happens at the head, or it is exactly
the node whose `next` link must be rewritten. That single invariant removes
almost every special case.

## Optimal: Splice Locally in One Pass

Traversal is linear and touches each node once. Deletion and insertion each
perform a single forward scan to locate the cut point, then `O(1)` pointer
updates. Reversal walks the chain once and flips each link as it goes, using
three pointers: `prev` (the already-reversed prefix), `curr` (the node being
moved), and `next` (saved before overwriting `curr.next`). Space is `O(1)` on
top of the nodes themselves.

```text
insert(pos, value):
    prev = null; curr = head; index = 0
    while curr != null and index < pos:
        prev = curr; curr = curr.next; index += 1
    node = Node(value, next=curr)
    if prev == null: head = node
    else: prev.next = node
```

Notice how the same search skeleton works when `pos` is zero (insert at head)
and when `pos` exceeds the length (append at the end, because `curr` becomes
null and the new node points at null). Deletion uses the same walk with a value
comparison instead of an index comparison. Reversal needs no `prev` search at
all; the walk itself builds the reversed prefix.

## Code in Four Languages

All four programs share one stdin/stdout contract. The first token is `n`,
followed by `n` integer values, then `q`, then `q` operations. Each operation
is one of `d x` (delete the first occurrence of `x`), `i p v` (insert `v`
before zero-based index `p`, appending when `p` is at least the length), or `r`
(reverse the whole chain). Every operation without a match is a no-op. Output
is the final values separated by single spaces, followed by a newline; an empty
list prints just the newline.

- **C++20** (`solution.cpp`): nodes live on the heap and are owned by a
  `std::vector<std::unique_ptr<Node>>`, so links are raw pointers but teardown
  is automatic and leak-free.
- **C17** (`solution.c`): nodes are packed into an index-addressed array sized
  `n + q`, with `-1` as the null link and one `free` at the end.
- **Python 3.12+** (`solution.py`): a small `Node` class with `__slots__` and
  plain object references.
- **Java** (`Solution.java`): a private static `Node` class and the same
  pointer rewiring.

The insertion core is identical in shape across the four implementations:

C++20:

```cpp
Node* prev = nullptr;
Node* curr = head;
std::int64_t index = 0;
while (curr != nullptr && index < pos) {
    prev = curr;
    curr = curr->next;
    ++index;
}
Node* node = make_node(value, curr);
if (prev == nullptr) {
    head = node;
} else {
    prev->next = node;
}
```

C17:

```c
int64_t prev = -1;
int64_t curr = head;
int64_t index = 0;
while (curr != -1 && index < pos) {
    prev = curr;
    curr = nodes[curr].next;
    ++index;
}
nodes[fresh].value = value;
nodes[fresh].next = curr;
if (prev == -1) {
    head = (int64_t)fresh;
} else {
    nodes[prev].next = (int64_t)fresh;
}
```

Python 3.12+:

```python
prev = None
curr = head
index = 0
while curr is not None and index < target:
    prev = curr
    curr = curr.next
    index += 1
node = Node(value, curr)
if prev is None:
    head = node
else:
    prev.next = node
```

Java:

```java
Node prev = null;
Node curr = head;
long index = 0;
while (curr != null && index < target) {
    prev = curr;
    curr = curr.next;
    index++;
}
Node node = new Node(value, curr);
if (prev == null) {
    head = node;
} else {
    prev.next = node;
}
```

## Dry Run: Delete 7, Then Insert 5 Before Index 2

Start with `4 -> 7 -> 1 -> 9`.

1. **Search for 7.** `prev = null`, `curr = 4`. Since `4 != 7`, advance:
   `prev = 4`, `curr = 7`. The value matches, so the loop stops.
2. **Unlink 7.** `prev` is not null, so execute `prev.next = curr.next`, which
   sets the `4` node's next to the `1` node. The chain is now `4 -> 1 -> 9`.
   Node `7` is unreachable; in the C++ program its owner remains in the pool
   until program exit, and in the index-based C program it is simply ignored.
3. **Insert 5 before index 2.** Walk from the head: at index 0 `curr` is `4`;
   advance to index 1 where `curr` is `1`; advance to index 2 where `curr` is
   `9`. Now `prev` is the `1` node and `curr` is the `9` node.
4. **Splice.** Allocate a node holding 5 whose next pointer is `curr` (the `9`
   node). Point `prev.next` (the `1` node) at the new node. The chain reads
   `4 -> 1 -> 5 -> 9`.
5. **Final walk.** Starting at `head`, print each value and follow `next`
   until null: `4 1 5 9`.

The reversal operation, exercised in the tests, follows the same pattern in
one pass: save `next = curr.next`, set `curr.next = prev`, move `prev = curr`,
then move `curr = next`. After the loop `head = prev`.

## Proof: The Splice Invariant

:::proof title="Why prev stays just behind curr"
Claim: at the start of every iteration of the search loop, all nodes before
`curr` in the chain have been checked and `prev` is the node immediately before
`curr`, or `null` when `curr` is the head. The loop stops when `curr` is the
first node matching the target or becomes `null`.

Base case: before the first iteration, `curr = head` and `prev = null`. No node
precedes the head, so the invariant holds.

Step: if `curr` is not null and does not match, the code sets `prev = curr`
and `curr = curr.next`. The old `curr` is now the immediate predecessor of the
new `curr`, and all earlier nodes remain checked. If the loop stops because
`curr` is null, every node was checked and none matched. Otherwise `curr` is
the first match and `prev` is its predecessor.

Deletion rewires `prev.next` to `curr.next` (or updates `head` if `prev` is
null), which removes exactly `curr` and keeps every other node connected in the
same order. Insertion computes `curr` as the first node at index `pos` or null
when `pos` reaches the end. Creating the new node with `next = curr` and
linking it from `prev` places it exactly before `curr`, preserving the nodes
before it and after it. Reversal's own invariant is that nodes before `curr`
have been reversed into the chain headed by `prev` and `prev.next` was the old
first node, so each flip extends the reversed prefix by one node; when `curr`
is null the whole list is reversed.
:::

## Edge Cases and Common Mistakes

:::callout title="Pointer traps to check before submitting"
- **Losing the rest of the list.** In reversal, overwrite `curr.next` only
  after saving `next = curr.next`; otherwise the forward chain is lost.
- **Deleting the head.** `prev` is null, so `prev.next` cannot be used. Branch
  on `prev == null` and update `head`.
- **Deleting a missing value.** The search ends with `curr == null`; do not
  unlink anything in that case.
- **Inserting at or past the end.** The walk stops with `curr == null` and
  `prev` pointing at the last node, so the same splice appends correctly.
- **Inserting into an empty list.** `prev` stays null and `curr` is null, so
  the new node becomes both head and tail.
- **Using tail pointers carelessly.** If you maintain a tail for appends,
  deleting the tail or reversing can invalidate it. Update or drop it at each
  mutation.
- **Memory ownership.** In C++, do not `delete` a node that is still reachable
  or double-free pooled nodes; in C, free the node array once at the end and
  never free individual nodes inside the loop.
:::

## Practice

Open the **Sheet** tab and filter by the `linked-list/singly-list` chapter for
drills on traversal, deletion, and insertion. Before checking the snippets,
try these exercises on paper and in the local runner:

- Implement `d`, `i`, and `r` from memory in C++20 and C17, then compare the
  final chain for the seven cases in `tests.json`.
- Add a `delete_at pos` command to all four languages and verify it reuses the
  same `prev`-behind-`curr` invariant.
- Write a function that removes every node whose value is even in one pass,
  reusing the removed head case properly.
- Count the nodes during one traversal and use the count to detect whether a
  later delete target exists before walking again.
- Explain out loud why inserting at position `0` and at position `100` in a
  three-node list both work without a separate branch.
