---
title: Fast & Slow Cycle
volume: linked-list
slug: linked-list/fast-slow-cycle
summary: Use two-step pointers to find middle nodes, cycles, and entry points.
est_minutes: 16
advanced: false
---

## Why Two Speeds Beat Extra Memory

A singly linked list only moves forward. When you need to know whether a chain
loops back on itself, or where its middle node sits, one pointer alone gives
you no way to compare a position against the end. A hash set of visited node
addresses works, but it costs `O(n)` memory and allocates on every step.

The fast-and-slow technique runs two pointers at different speeds along the
same chain. If the list ends, the faster pointer reaches null first and says
so. If the list contains a cycle, the faster pointer laps the slower one inside
the loop until they collide. Because the faster pointer catches up by one node
per step, the collision is guaranteed and can be analyzed deterministically.
Once they meet, a second short walk finds the exact node where the cycle
begins, and the same idea locates the middle of an acyclic list.

## Visual: Catching Up Inside a Cycle

:::visualizer kind=linear_node title="Floyd's two-pointer cycle detection"
:::

The example builds `3 -> 6 -> 9 -> 12 -> 15` and wires the tail of node `15`
back to the second node `6`, so the cycle is `6 -> 9 -> 12 -> 15 -> 6`. The
dashed return edge is the visual cue that the chain never reaches null.

Initially both `slow` and `fast` sit at the head `3`. Each round `slow` moves
one link and `fast` moves two. After two rounds `slow` is at `9` and `fast` is
at `15`; after four rounds both land on `15`, so a cycle exists. The algorithm
then resets `slow` to the head while leaving `fast` at the meeting node, and
advances both one link per round. They coincide at node `6`, index `1`: the
entry point of the cycle.

## Brute Force: Visit Set or Length Count

The direct defense is to remember every node seen so far. Walk from the head,
and before stepping to `next`, check whether the current node is already in a
set. If yes, this is the cycle entry; if the walk reaches null, there is no
cycle. The same stored list can answer the middle-node question by counting
the length first.

```text
seen = empty set
curr = head
while curr != null:
    if curr in seen: return entry curr
    add curr to seen
    curr = curr.next
return no cycle
```

This is `O(n)` time and correct, but it stores up to `n` node references.
In languages without cheap pointer hashing, keying by node value can even be
wrong when duplicate values point at different nodes. A cycle also makes naive
loops infinite, so any length-counting brute force must detect repetition
first.

## Bottleneck: Memory and Locality

The visited set grows with the list and does not help with the simpler
question "where is the middle?" The key observation is that relative speed
encodes the length difference. If `fast` moves two links for every one link
of `slow`, then after `t` rounds `fast` has covered twice the distance of
`slow`. In an acyclic list, when `fast` reaches the end, `slow` is near the
middle. In a cyclic list, the distance between them inside the cycle shrinks
by one each round, so they must meet within one cycle length.

The proof that the second phase finds the entry is the elegant part. Suppose
the distance from the head to the cycle entry is `a`, and the meeting point is
`b` steps past the entry around a cycle of length `c`. At the meeting, `slow`
has traveled `a + b`. The faster pointer has also reached the same node, so
its distance is `a + b + m * c` for some integer `m`; since it moved twice as
far, `2(a + b) = a + b + m * c`, which gives `a + b = m * c`. That means
`a = m * c - b`, so advancing `a` more steps from the meeting point lands
exactly on the entry. Resetting one pointer to the head and moving both at
speed one covers those `a` steps together and meets at the entry.

## Optimal: Floyd's Tortoise and Hare

The complete algorithm has two phases.

```text
slow = head; fast = head
while fast != null and fast.next != null:
    slow = slow.next
    fast = fast.next.next
    if slow == fast: break
if fast == null or fast.next == null:
    return no cycle
slow = head
while slow != fast:
    slow = slow.next
    fast = fast.next
return slow as entry
```

Time is `O(n)` and extra space is `O(1)`. The null checks must be written
before dereferencing `fast.next`: testing `fast.next != null` protects the
second hop `fast.next.next`. Once a meeting is found, resetting `slow` to the
head and stepping both pointers by one finds the entry. To report the entry's
index rather than its pointer, walk a fresh counter from the head until it
reaches the entry node.

The same machinery finds the middle of an acyclic chain: advance `slow` by one
and `fast` by two until `fast` is null or `fast.next` is null; `slow` then
points at the middle (the second middle node for even lengths with this loop
condition). It also powers palindrome checks, cycle-length calculation, and
linked-list merge intersection checks.

## Code in Four Languages

The stdin contract is: `n`, then `n` integer values, then `pos`. When `pos` is
in `[0, n)`, the last node's next pointer is linked to the node at index
`pos`; otherwise (`-1` or any out-of-range value) the list stays acyclic. The
program prints `no cycle` or `cycle at <index>` with a trailing newline, where
`<index>` is the zero-based position of the first node in the cycle.

- **C++20** (`solution.cpp`): a `std::vector<Node>` allocated once at size `n`;
  addresses remain stable, so `next` can be a raw pointer and teardown is
  automatic.
- **C17** (`solution.c`): index nodes with `-1` as null and a single `free`.
- **Python 3.12+** (`solution.py`): `Node` objects linked after reading the
  values, with `nodes[link]` providing the cycle target.
- **Java** (`Solution.java`): an array of `Node` references linked by index and
  the same two-phase pointers.

The detection loop in C++20 and Python:

C++20:

```cpp
Node* slow = head;
Node* fast = head;
bool found = false;
while (fast != nullptr && fast->next != nullptr) {
    slow = slow->next;
    fast = fast->next->next;
    if (slow == fast) {
        found = true;
        break;
    }
}
```

Python 3.12+:

```python
slow = head
fast = head
found = False
while fast is not None and fast.next is not None:
    slow = slow.next
    fast = fast.next.next
    if slow is fast:
        found = True
        break
```

C17 uses indices and must check both the fast index and its `next` before the
two-hop move:

```c
while (fast != -1 && nodes[fast].next != -1) {
    slow = nodes[slow].next;
    int64_t middle = nodes[fast].next;
    fast = nodes[middle].next;
    if (slow == fast) {
        found = true;
        break;
    }
}
```

Java uses object references and the same two-phase pointers:

```java
Node slow = head;
Node fast = head;
boolean found = false;
while (fast != null && fast.next != null) {
    slow = slow.next;
    fast = fast.next.next;
    if (slow == fast) {
        found = true;
        break;
    }
}
```

## Dry Run: Cycle Entry in a Five-Node Chain

List values `[3, 6, 9, 12, 15]`, `pos = 1`. Edges are `3 -> 6 -> 9 -> 12 ->
15 -> 6`.

1. **Start.** `slow = 3`, `fast = 3`. Both are non-null and `3.next = 6`.
2. **Round 1.** `slow` moves to `6`; `fast` jumps `3 -> 6 -> 9`. Not equal.
3. **Round 2.** `slow` moves to `9`; `fast` jumps `9 -> 12 -> 15`. Not equal.
4. **Round 3.** `slow` moves to `12`; `fast` jumps `15 -> 6 -> 9`. Not equal.
5. **Round 4.** `slow` moves to `15`; `fast` jumps `9 -> 12 -> 15`. Equal, so
   a cycle is confirmed and the meeting node is `15`.
6. **Reset.** `slow = head = 3`, while `fast` stays on `15`.
7. **Entry walk.** `slow` moves `3 -> 6`; `fast` moves `15 -> 6`. They are
   equal, so the entry node is `6`, at index `1`.
8. **Output.** `cycle at 1`.

Try the no-cycle case `[1, 2, 3, 4, 5, 6]` with `pos = -1`: after three
rounds `fast` becomes null, the loop ends with `found = false`, and the output
is `no cycle`. If a single node points to itself, the first round sends both
pointers back to that same node, so the entry index is `0`.

## Proof: Why the Two Phases Find the Entry

:::proof title="Floyd's cycle detection theorem"
Claim: if the list is acyclic, the first loop terminates with `fast` null or
with `fast.next` null and reports no cycle. If the list has a cycle, the first
loop terminates with `slow == fast`, and the second phase finds the cycle's
entry node.

Part 1: In an acyclic list, `fast` advances two nodes per round while `slow`
advances one. The list has finite length, so `fast` eventually reaches the
last node or null. The loop condition rejects either null case immediately,
and no pointer comparison is ever skipped. Since acyclic lists cannot loop
forever, the algorithm reports no cycle correctly.

Part 2: Suppose the tail links into the list, creating a single cycle. Once
`fast` enters the cycle it can never leave, and `slow` enters at most one round
later. Inside the cycle, label nodes by their distance from the entry in the
direction of `next`. Each round increases `slow`'s distance by 1 and `fast`'s
by 2 modulo the cycle length `c`, so the difference `fast - slow` increases by
1 modulo `c` each round. A sequence adding 1 modulo `c` hits 0 within `c`
rounds, so the pointers coincide.

Let the entry be `a` links from the head and let the first meeting happen at
distance `b` from the entry. `slow` has traveled `a + b` links. At the same
moment `fast` has traveled `2(a + b)` links in total, which equals `a + b`
plus some whole number `m` of full laps around the cycle: `2(a + b) = a + b +
m * c`. Hence `a + b = m * c`, or `a = m * c - b`.

In phase two, `slow` starts at the head, `a` steps from the entry, and `fast`
starts at the meeting node. Moving `fast` `a` steps from the meeting point
moves it `a + b = m * c` steps around the cycle from the entry, which is the
entry itself. Thus after exactly `a` rounds both pointers reach the entry,
and because they move one step at a time they first become equal there. The
entry index reported by counting links from the head to that node is therefore
correct.
:::

## Edge Cases and Common Mistakes

:::callout title="Pitfalls in two-pointer cycle code"
- **Dereferencing null on the second hop.** Check `fast != null` and
  `fast.next != null` before `fast = fast.next.next`. In index code, check
  both `fast != -1` and `nodes[fast].next != -1`.
- **Comparing values instead of nodes.** Duplicate values can appear at
  different positions, so compare node identity (pointer or index), never
  payloads.
- **Forgetting the empty list.** With `head == null`, the loop never runs and
  the answer is `no cycle`.
- **Self-cycle.** A single node whose `next` points to itself meets on the
  first round; the entry index is 0.
- **Out-of-range link index.** Treat `pos < 0` or `pos >= n` as no cycle so
  the construction cannot create a dangling reference.
- **Returning the meeting node as the entry.** In general the meeting point is
  different from the entry; only the second phase locates the entry.
- **Middle-node parity.** With the loop above, an even-length list leaves
  `slow` on the second middle node. Decide whether you need the first or second
  middle and adjust the stopping condition accordingly.
- **Cycle length.** From a meeting point, walk around with one pointer until
  it returns to that node to count the cycle length without extra memory.
:::

## Practice

Use the **Sheet** tab filter `linked-list/fast-slow-cycle` for cycle, middle,
and intersection exercises. Then test your understanding:

- Run the eight cases in `tests.json`, including empty input, a self-cycle, a
  two-node cycle, and duplicate payloads.
- Modify the snippet to print the cycle length as well as the entry index.
- Use the same two-speed walk to return the middle node's value on acyclic
  input; verify both odd and even lengths.
- Detect whether two singly linked lists share a tail node by measuring their
  lengths first, advancing the longer pointer, then walking together.
- Rewrite the C17 version to use a `bool seen[]` array as a brute force and
  compare its time and memory on a 100,000-node chain with the Floyd version.
