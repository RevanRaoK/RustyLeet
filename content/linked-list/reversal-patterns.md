---
title: Reversal Patterns
volume: linked-list
slug: linked-list/reversal-patterns
summary: Reverse full lists, sublists, and groups by rewiring links in place.
est_minutes: 16
advanced: false
---

## Why Reversal Patterns Matter

Reversing a linked list is the smallest complete exercise in pointer
manipulation: no values move, no nodes are copied, and yet every link must be
rewritten without losing the unvisited suffix. Once the three-pointer reversal
is comfortable, a family of patterns follows: reverse the whole list, reverse a
contiguous sublist between two positions, reverse alternating groups, and
reverse fixed-size groups while leaving a short remainder untouched.

These patterns appear directly in data-structure plumbing and interview
problems, but they also teach a transferable skill: when the answer is a new
ordering of the same nodes, redesign the links instead of allocating a second
container. Doing so keeps the cost at one pass and constant extra space.

## Visual: Reversing Groups of Two

:::visualizer kind=linear_node title="Reversing pairs in a five-node list"
:::

The example starts with `1 -> 2 -> 3 -> 4 -> 5` and a group size `k = 2`.
The first scan counts the length, which tells the algorithm that two complete
groups of two can be reversed and one node will remain.

Watch the `prev`, `curr`, and `next` pointers during each group. For the pair
`n0(1), n1(2)`, the first inner step sets `n0.next` to null, and the second
points `n1.next` back to `n0`. Then `n1` becomes the new group head and the old
group head `n0` is reconnected to the next group's first node. The second pair
`n2(3), n3(4)` repeats the same rewiring. When only one node is left, the loop
stops and `n4(5)` keeps its original position, giving `2 1 4 3 5`.

## Brute Force: Copy Values Into Arrays

The straightforward approach is to flatten the list into a vector, permute the
values in place, and write the values back into the existing nodes.

```text
values = []
walk head and append each node value
for each full group of k starting at start:
    reverse values[start .. start + k - 1] with two pointers
walk nodes again and overwrite each node with the next value
```

This avoids pointer mistakes and takes `O(n)` time. If you allocate fresh nodes
instead of overwriting values, it also changes the node identities, which can
break callers that keep references to specific nodes. The work is still linear,
but the extra pass and the extra storage are avoidable, and overwriting values
is illegal when the node payload is heavy or shared.

## Bottleneck: Copying When Rewiring Is Enough

The brute-force storage cost comes from treating the list as an array even
though the transformation only changes who follows whom. The tricky part is
not the reversal itself but the boundaries: after reversing a group, the
previous group's tail must point at the new group head, and the old group head
(now the tail) must point at whatever comes next.

A dummy node placed before the head removes the special case for the first
group. Let `group_prev` start at the dummy node. For each full group, take
`first = group_prev.next`, reverse exactly `k` nodes starting from `first`,
then perform two assignments:

```text
group_prev.next = new_head   // attach the reversed group
first.next = curr            // attach the next group or the short remainder
group_prev = first           // the old head is now this group's tail
```

The variable `curr` is the node right after the reversed group when the inner
loop finishes. Setting `first.next = curr` is the step many implementations
forget; without it the tail of the reversed group points at null and the rest
of the list disappears.

## Optimal: One-Pass In-Place Reversal

Reversing a full list uses the standard three-pointer loop:

```text
prev = null
curr = head
while curr != null:
    next = curr.next
    curr.next = prev
    prev = curr
    curr = next
head = prev
```

For fixed-size groups, add a pass to count the length (or track remaining
nodes) and run the loop only while at least `k` nodes remain. Each node is
visited at most twice: once for counting and once for rewriting links. Time is
`O(n)`, space is `O(1)`, and the trailing nodes shorter than `k` are never
touched.

A sublist reversal from position `left` to `right` uses the same idea. Walk
`left - 1` steps to find the node before the sublist, reverse `right - left + 1`
links, and reconnect both ends. With a dummy before the head, the left edge is
no longer a special case.

## Code in Four Languages

All four snippets read `n`, then `n` values, then `k`. They reverse every full
group of `k` consecutive nodes in place, leave a final group shorter than `k`
unchanged, treat `k <= 1` as a no-op, and print the resulting values separated
by spaces with a trailing newline. An empty list prints only the newline.

- **C++20** (`solution.cpp`): heap nodes owned by a `std::vector<std::unique_ptr<Node>>`,
  with a stack dummy node used only for linking.
- **C17** (`solution.c`): an index-based node array; `-1` encodes null and the
  dummy is represented by `group_prev == -1`.
- **Python 3.12+** (`solution.py`): `Node` objects with a temporary `Node`
  dummy at the front.
- **Java** (`Solution.java`): a private `Node` class with the same dummy-head
  loop and splices.

The group-reversal body in C++20 and C17 shows the two reconnects directly:

C++20:

```cpp
while (remaining >= k) {
    Node* first = group_prev->next;
    Node* prev = nullptr;
    Node* curr = first;
    for (std::int64_t count = 0; count < k; ++count) {
        Node* next = curr->next;
        curr->next = prev;
        prev = curr;
        curr = next;
    }
    group_prev->next = prev;
    first->next = curr;
    group_prev = first;
    remaining -= k;
}
```

C17:

```c
while (remaining >= k) {
    int64_t first = (group_prev == -1) ? head : nodes[group_prev].next;
    int64_t prev = -1;
    int64_t curr = first;
    for (int64_t count = 0; count < k; ++count) {
        int64_t next = nodes[curr].next;
        nodes[curr].next = prev;
        prev = curr;
        curr = next;
    }
    if (group_prev == -1) {
        head = prev;
    } else {
        nodes[group_prev].next = prev;
    }
    nodes[first].next = curr;
    group_prev = first;
    remaining -= k;
}
```

Python 3.12+:

```python
while remaining >= k:
    first = group_prev.next
    prev = None
    curr = first
    for _ in range(k):
        nxt = curr.next
        curr.next = prev
        prev = curr
        curr = nxt
    group_prev.next = prev
    first.next = curr
    group_prev = first
    remaining -= k
```

Java:

```java
while (remaining >= k) {
    Node first = groupPrev.next;
    Node prev = null;
    Node curr = first;
    for (int count = 0; count < k; count++) {
        Node next = curr.next;
        curr.next = prev;
        prev = curr;
        curr = next;
    }
    groupPrev.next = prev;
    first.next = curr;
    groupPrev = first;
    remaining -= k;
}
```

## Dry Run: Groups of Two on Five Nodes

Input: `1 -> 2 -> 3 -> 4 -> 5`, `k = 2`.

1. **Count.** Length is 5. Two full groups fit; the last node is a remainder.
2. **First group.** `group_prev` is the dummy, `first = 1`, `prev = null`,
   `curr = 1`.
   - Count 0: `next = 2`; `1.next = null`; `prev = 1`; `curr = 2`.
   - Count 1: `next = 3`; `2.next = 1`; `prev = 2`; `curr = 3`.
   Now `group_prev.next = 2` and `first.next = 3` (node `1` points to `3`).
   Set `group_prev = first` (node `1`). The prefix is `2 -> 1 -> 3 -> 4 -> 5`.
3. **Second group.** `first = group_prev.next = 3`. Reverse `3` and `4`:
   `3.next = null`, then `4.next = 3`, with `curr = 5`. Attach
   `1.next = 4` and set `3.next = 5`. Set `group_prev = 3`. The list is
   `2 -> 1 -> 4 -> 3 -> 5`.
4. **Stop.** Remaining count is `5 - 4 = 1`, smaller than `k = 2`. Node `5`
   already follows `3` from the reconnect step, so it stays untouched.
5. **Output.** `2 1 4 3 5`.

Check the `k > n` case: the loop condition `remaining >= k` is false
immediately, so the original list passes through unchanged. When `k == n`,
one group covers the whole list and the result is the full reversal.

## Proof: Group Reversal Correctness

:::proof title="Loop invariant for in-place k-group reversal"
Claim: before each iteration of the outer loop, all nodes before
`group_prev.next` have been arranged as complete reversed groups of `k`, and
the node after `group_prev` (or null) starts the untouched suffix of length
`remaining`.

Base case: `group_prev` is the dummy and `remaining` is the whole list
length, so the prefix is empty and the invariant holds.

Step: when `remaining >= k`, `first` is the first node of the untouched
suffix. The inner loop performs exactly `k` iterations. Its invariant is that
`prev` heads the reversed portion of the first `count` nodes and `curr` points
to the next unreversed node; saving `next` before overwriting `curr.next`
preserves the path to the rest of the list. After `k` iterations, `prev` is
the original `k`-th node and `curr` is the first node of the suffix after the
group. Assigning `group_prev.next = prev` attaches the reversed group to the
already-processed prefix. Assigning `first.next = curr` joins the old head,
which is now the group's tail, to the remaining suffix. Setting
`group_prev = first` makes the new tail the boundary for the next iteration,
and subtracting `k` from `remaining` keeps the invariant true.

Termination: each iteration reduces `remaining` by a positive `k`, so the loop
ends. At termination fewer than `k` nodes lie after `group_prev.next`. They
were never rewired and remain attached in their original order through the
reconnect performed in the previous iteration (or through the dummy initially).
Thus every full group is reversed, the remainder keeps its order, and no node
is copied or leaked.
:::

## Edge Cases and Common Mistakes

:::callout title="Boundary checks for reversal"
- **Forgetting the chain to the next group.** After reversing a group, the old
  head is the new tail and must point at `curr`; otherwise the rest of the list
  is lost.
- **Reading `curr.next` after reversing it.** Always save `next` before
  overwriting `curr.next`.
- **Handling the first group specially.** Use a dummy node or a null
  `group_prev` so `head` updates do not need a separate path.
- **Partial final group.** Decide explicitly whether a remainder shorter than
  `k` stays in place or is reversed. The snippets here leave it unchanged.
- **`k <= 1`.** `k = 1` reverses nothing, and a non-positive `k` must not loop
  forever; guard the whole loop with `k > 1`.
- **Empty and single-node lists.** They should flow through the same checks and
  print a blank line or the single value without dereferencing null.
- **Sublist reversal indexes.** For an inclusive range `[left, right]`,
  reverse `right - left + 1` nodes and reconnect the predecessor of `left` to
  the new sublist head, then the new sublist tail to the node after `right`.
:::

:::advanced
## K-Group Reversal Analysis

The iterative k-group version is a good place to study how many passes and
pointers an in-place rearrangement really needs. The count pass touches every
node once. The rewrite pass touches each node in a complete group once and the
remainder not at all. At most `2n` node visits occur, so the running time is
`Theta(n)` regardless of `k`, and the only extra state is a handful of
pointers (the dummy node and loop indices), giving `Theta(1)` auxiliary space.

A recursive formulation splits the list into groups and reverses each group by
recursing after the group or before it. That still costs `O(n)` time but uses
`O(n / k)` stack frames, which can overflow for huge lists when `k` is small.
The iterative version avoids that entirely.

When the remainder must also be reversed (instead of left in original order),
do not reverse it during the main loop. After the loop ends, `group_prev` is
the tail of the last full group, so the remaining suffix is simply
`group_prev.next`; reverse that suffix with the standard three-pointer pass
and reconnect `group_prev.next`. The total work stays linear.

Sublist reversal is the same primitive with two boundaries. To reverse the
nodes at indices `l` through `r` inclusive:

1. Walk `l` steps from a dummy to locate `before = predecessor of node l`.
2. Set `sublist_head = before.next`.
3. Reverse `r - l + 1` links starting at `sublist_head`, stopping with `curr`
   pointing at the node after the sublist.
4. Point `before.next` at the reversed head `prev`, and point
   `sublist_head.next` at `curr`.

A useful debugging habit is to draw three boxes before every group rewrite:
the previous group's tail, the new group head, and the next group start. If
those three links are correct, the interior of the group is already correct
because the inner loop's invariant guarantees it.

Alternative variants worth knowing include reversing only the first `k` nodes
(one inner loop, no counting), reversing pairs by recursively reversing the
rest first, and swapping payloads instead of links (simple but `O(n)` data
writes and breaks node identity). In an interview, state which variant you are
implementing, whether the remainder reverses, and what happens for `k <= 1`.
:::

## Practice

Browse the **Sheet** tab for `linked-list/reversal-patterns` to find problems
that combine reversal with sublists, palindromes, and pairwise swaps. Then
drill these:

- Rewrite all four snippets so the trailing partial group is also reversed,
  and add a test with length 7 and `k = 3`.
- Implement sublist reversal `[l, r]` in C17 index nodes and verify the head
  and tail boundaries when `l = 0` and when `r = n - 1`.
- Trace the eight cases in `tests.json`, including `k = 1`, `k` greater than
  the length, and duplicate values.
- Reverse a list in pairs recursively and compare stack usage against the
  iterative version on a 100,000-node list.
- Use one pass to check whether a list is a palindrome by reversing the second
  half and comparing, then restore the links before returning.
