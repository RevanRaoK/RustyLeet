---
title: Queue & Deque
volume: queues
slug: queues/queue-deque
summary: Manage first-in-first-out and double-ended sequences with O(1) ends.
est_minutes: 12
advanced: false
---

## Why Queues and Deques Matter

A queue enforces first-in-first-out order: the oldest item leaves first. That
is the right model for task schedulers, breadth-first search frontiers, print
spools, message buffers, and streaming windows. A deque (double-ended queue)
generalizes the idea by allowing insertion and removal at both ends, so it can
act as a queue, a stack, or a sliding window of recent events.

Implementing either structure with a plain array and `pop(0)` at the front is a
trap. Removing the first element shifts every remaining element left, turning
an `O(1)` operation into `O(n)`. The fix is to stop thinking of the buffer as a
list that starts at index 0 and start thinking of it as a ring: elements live
in a fixed-capacity array, and a moving head index marks where the logical
front currently sits. Adding or removing at either end only moves an index and
wraps it modulo the capacity.

## Visual: A Deque Growing at Both Ends

:::visualizer kind=array_1d title="Deque operations on a ring buffer shown in logical order"
:::

The array always shows the deque from front to back, not the raw ring slots.
The `front` badge marks index 0 and the `back` badge marks the last element.
Notice that push operations appear at the right end for `push_back` and at the
left end for `push_front`, while pops remove from the corresponding end.

The trace performs `push_back 2`, `push_front 1`, `push_back 3`, `pop_front`
(removing 1), `push_back 4`, `back` (reading 4), `pop_back` (removing 4), and
`front` (reading 2), ending with `2 3`. Although the visualizer shifts the
display to keep logical order contiguous, the implementation never shifts
elements: it only updates the head index and the length modulo the ring size.

## Brute Force: Array With Shifts

The simplest implementation stores elements in a Python-style list or a C
array with a count. Pushing at the back appends at index `length`. Pushing at
the front inserts at index 0, shifting the existing `length` elements one slot
right. Popping the front returns index 0 and shifts the survivors left.

```text
push_front(x):
    for i from length down to 1: data[i] = data[i - 1]
    data[0] = x; length += 1
    // O(length) time
```

The logic is transparent and never wraps, but a workload that alternates
`push_front` and `pop_front` copies the entire array on every command, giving
`O(q^2)` total time for `q` operations. In C, shifting also risks overwriting
live slots if the destination offsets are off by one.

## Bottleneck: Moving Every Element Instead of Moving a Boundary

The important observation is that there is no need to keep the physical front
at array index 0. If the live elements occupy ring positions
`head, head + 1, ..., head + length - 1` modulo capacity, then:

- `push_back` writes at `(head + length) % capacity`, then increments length.
- `push_front` decrements `head` modulo capacity, writes there, then increments
  length.
- `pop_front` reads `data[head]`, advances `head`, then decrements length.
- `pop_back` decrements length, then reads `data[(head + length) % capacity]`.

Only when `head` decreases from 0 does it wrap to `capacity - 1`; the
percent operation handles that in one step. Every update is constant time and
no element is copied. The empty/full distinction is carried by `length`: the
ring can become full only if capacity is at most the maximum number of pending
items.

## Optimal: Ring Buffer in O(1) per End

The stdin protocol gives `q` commands up front, so the number of live elements
can never exceed `q`. Allocating `q + 1` slots guarantees that a push never
runs out of room and that the modulo arithmetic always has a positive modulus
even when `q = 0`.

Operations on a non-empty deque are `O(1)`; empty queries return `empty` and
leave the state unchanged. The total time is `O(q + output size)` and space is
`O(q)`. If the number of pending elements is not known in advance, grow by
doubling or use a linked list of fixed-size blocks; standard libraries such as
`std::deque` and Java's `ArrayDeque` implement similar chunked ring strategies.

A logical-order walk for printing or iterating is:

```text
for i in 0 .. length - 1:
    value = data[(head + i) % capacity]
```

## Code in Four Languages

All four programs read `q`, then `q` commands: `push_front x`, `push_back x`,
`pop_front`, `pop_back`, `front`, `back`, and `size`. `pop_front` and
`pop_back` print the removed value or `empty`; `front` and `back` print the
endpoint value or `empty`; `size` prints the current count; push commands print
nothing. After all commands the remaining deque is printed from front to back
separated by spaces, followed by a newline.

- **C++20** (`solution.cpp`): a `std::vector<std::int64_t>` ring with
  `head` and `length`.
- **C17** (`solution.c`): one `malloc` of `q + 1` slots, a `head`/`length`
  pair, and one `free`.
- **Python 3.12+** (`solution.py`): a list used as the ring buffer with index
  arithmetic rather than insert or pop at zero.
- **Java** (`Solution.java`): a `long[]` ring buffer with the same `head` and
  `length` fields.

The ring updates in C++20 and Java:

C++20:

```cpp
} else if (op == "push_back") {
    std::int64_t value = 0;
    std::cin >> value;
    data[(head + length) % capacity] = value;
    ++length;
} else if (op == "pop_front") {
    if (length == 0) {
        std::cout << "empty\n";
    } else {
        std::int64_t value = data[head];
        head = (head + 1) % capacity;
        --length;
        std::cout << value << '\n';
    }
}
```

Java:

```java
} else if (op.equals("push_back")) {
    long value = Long.parseLong(tokens[pos++]);
    data[(head + length) % capacity] = value;
    length++;
} else if (op.equals("pop_front")) {
    if (length == 0) {
        out.append("empty\n");
    } else {
        out.append(data[head]).append('\n');
        head = (head + 1) % capacity;
        length--;
    }
}
```

C17 and Python mirror the same modular updates:

```c
head = (head + capacity - 1) % capacity;
data[head] = value;
++length;
/* push_back */
data[(head + length) % capacity] = value;
++length;
/* pop_back */
--length;
printf("%" PRId64 "\n", data[(head + length) % capacity]);
```

```python
head = (head + capacity - 1) % capacity
buffer[head] = value
length += 1
# push_back
buffer[(head + length) % capacity] = value
length += 1
# pop_back
length -= 1
out.append(str(buffer[(head + length) % capacity]))
```

## Dry Run: Mixing Both Ends

Commands: `push_back 2`, `push_front 1`, `push_back 3`, `pop_front`,
`push_back 4`, `back`, `pop_back`, `front`.

1. `push_back 2`: deque `[2]`.
2. `push_front 1`: deque `[1, 2]`.
3. `push_back 3`: deque `[1, 2, 3]`.
4. `pop_front`: removes and prints `1`; deque `[2, 3]`.
5. `push_back 4`: deque `[2, 3, 4]`.
6. `back`: prints `4`; deque unchanged `[2, 3, 4]`.
7. `pop_back`: removes and prints `4`; deque `[2, 3]`.
8. `front`: prints `2`; deque unchanged `[2, 3]`.
9. Final line: `2 3`.

If the backing capacity were 8, suppose `head` started at 0. After `push_front`
head is 7 with `1` at slot 7, `2` at slot 0, `3` at slot 1. `pop_front`
advances head to 0, so the live list continues at slots 0, 1, then `4` lands at
slot 2. No element moved; only `head` changed.

## Proof: Ring Buffer Index Arithmetic

:::proof title="Logical index maps to a ring slot without collisions"
Assume the capacity is `q + 1`, where `q` is the total number of commands, so
the number of live elements `length` is always at most `q < capacity`. Define
the logical element `k` for `0 <= k < length` as residing at physical index
`(head + k) mod capacity`.

Initialization: `head = 0`, `length = 0`, so there are no logical elements and
the mapping is vacuously valid.

Push back: the new element is written at physical index
`(head + length) mod capacity`, which corresponds to logical index `length`
under the mapping. Then length increases by one; the old logical elements keep
the same physical locations. Since length was at most `q` before the push and
capacity is `q + 1`, the write is inside the array.

Push front: `head` moves to `(head + capacity - 1) mod capacity`. After this
change, old logical element `k` is at physical `(new_head + (k + 1)) mod
capacity = (old_head + k) mod capacity`, unchanged, and the newly written
element at `new_head` is logical index 0. Then length increases by one.

Pop front: when length > 0, the element at logical 0 is read from
`data[head]`, then `head` advances by one. Old logical element `k` for
`k >= 1` now maps to `(new_head + k - 1) mod capacity = (old_head + k) mod
capacity`, so the remaining logical order is unchanged and length decreases
by one.

Pop back: length decreases by one first, then the removed element is read from
`(head + new_length) mod capacity`, which was logical index `new_length` under
the old mapping, the last element. All earlier elements keep their indices.

Queries read logical index 0 for `front` and `length - 1` for `back` only when
length is positive. Because distinct logical indices `k` in `[0, length)` map
to distinct physical slots when `length <= capacity`, no live element is ever
overwritten. The modulo is always defined because capacity is at least 1.
:::

## Edge Cases and Common Mistakes

:::callout title="Deque and ring-buffer pitfalls"
- **Modulo wrap on push_front.** Subtracting 1 from `head = 0` must wrap to
  `capacity - 1`; use `(head + capacity - 1) % capacity` instead of `head - 1`.
- **Popping from an empty deque.** Check `length > 0` before reading or
  modifying `head`; otherwise `head` and `length` can drift out of sync.
- **Using shift-based insertion.** `insert(0, x)` or `pop(0)` on a dynamic array
  copies the whole contents every time. Use head/length indices.
- **Capacity off by one.** Since length can reach `q` if every command pushes,
  allocate at least `q + 1` slots or check fullness before every push.
- **Back index after decrement.** In `pop_back`, decrement `length` before
  reading `(head + length) % capacity`; reading before decrement returns the
  last element but needs a separate `- 1` elsewhere.
- **Empty final output.** The final line still prints when the deque is empty,
  as a single newline with no trailing space.
:::

## Practice

Use the **Sheet** filter `queues/queue-deque` for warm-ups, then complete:

- Run all six cases in `tests.json`, covering empty operations, underflow,
  duplicates, and alternating front/back removals.
- Implement the same command protocol using a doubly linked list with sentinel
  head and tail nodes and compare constant factors against the ring buffer.
- Add a `rotate k` command that moves `k` front elements to the back in O(k)
  time without resizing the ring buffer.
- Implement a fixed-size deque that overwrites the oldest element when full,
  then use it to keep the last `k` events in a stream.
- Explain out loud why every end operation touches a constant number of indices
  and why the logical iterator must use `(head + i) % capacity`.
