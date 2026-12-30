---
title: Stack Basics
volume: stacks
slug: stacks/stack-basics
summary: Push and pop a last-in-first-out structure and model nested operations.
est_minutes: 10
advanced: false
---

## Why Stacks Matter

A stack is the simplest ordered structure with a rule: the last item added is
the first item removed. That rule models an enormous number of processes.
Function calls suspend in last-in-first-out order, undo histories replay
backward, expression parsers remember pending operators, graph searches bet on
depth before breadth, and browsers keep back-navigation entries on a stack.

The power of the discipline is that one end is the only visible end. The
bottom item cannot be touched until everything above it is removed. This makes
the invariant easy to state and easy to verify: everything below the top is
frozen until the top elements leave. It also explains where the structure is a
bad choice. A stack cannot fetch an old request, serve a queue, or binary
search its contents.

This chapter implements a growable stack over an array, supports `push`, `pop`,
`top`, and `size`, and tracks how underflow behaves when the stack is empty.

## Visual: Push, Peek, and Pop

:::visualizer kind=array_1d title="Stack operations with the top at the right end"
:::

The array bars are the stack's contents from bottom to top. The `top` pointer
badge marks the index that will be read by `top` and removed by `pop`. Pushing
writes a new value immediately to the right and moves the badge one step; the
stack grows toward the right. Popping removes that rightmost value and moves
the badge left.

In the trace the stack starts empty, receives `5`, `8`, and `3`, peeks `3`,
pops `3`, pushes `7`, and pops `7`. The remaining contents are `5` at the
bottom and `8` at the top. Notice that a peek does not change the array at all,
while a pop shrinks it by exactly one element.

## Brute Force: Reuse an Array With an Index

The direct model is an array plus an integer count of live elements, often
called the top index or size. Every operation is a constant-time update:

```text
push(x): array[size] = x; size = size + 1
pop(): if size == 0: underflow
        size = size - 1; return array[size]
top(): if size == 0: underflow
        return array[size - 1]
size(): return size
```

There is little to optimize in the basic operations because they are already
`O(1)`. The real work is handling capacity, bounds, and the empty case without
corrupting the count or reading stale memory.

## Bottleneck: Fixed Capacity and Bounds

If the array has a fixed capacity `cap`, a push when `size == cap` overflows.
Ignoring the check writes out of bounds, which is undefined behavior in C and
C++ and throws in Java. Because the stdin protocol announces `q` operations in
advance, the snippets allocate room for `q` elements, which is the largest
possible stack during the run. In general code, you grow by doubling when the
buffer fills: allocate a buffer twice as large, copy the live prefix, and free
the old buffer. Amortized analysis shows a sequence of `m` pushes costs `O(m)`
copies in total because each resize at least doubles the capacity.

The other failure mode is underflow. Popping or peeking an empty stack must not
read `array[-1]`. Return a sentinel or an explicit error result, and never
decrement the size below zero.

## Optimal: O(1) Operations With a Clear Invariant

Maintain two values: an array `data` with capacity at least `q`, and a count
`size` such that `data[0 .. size)` are exactly the live stack elements in
insertion order. Then `push` writes at `size` and increments, `pop`
decrements and returns the old top, `top` reads index `size - 1`, and `size`
returns the count. Each operation touches at most one array slot, so the time
is `Theta(1)` and the space is `Theta(q)` for the worst-case stack height.

The invariant "live elements are a contiguous prefix of `data` in push order"
is the whole contract. It also explains why peeking is safe after checking
`size > 0` and why popping twice cannot resurrect an old value.

## Code in Four Languages

All four implementations read `q`, then `q` operations. The commands are
`push x`, `pop`, `top`, and `size`. `pop` and `top` print `empty` when there is
nothing to remove or read; `size` prints the current count; `push` prints
nothing. After all commands, the program prints the remaining stack from
bottom to top separated by single spaces, then a newline, so an empty final
stack prints a blank line.

- **C++20** (`solution.cpp`): `std::vector<std::int64_t>` with `push_back`,
  `pop_back`, `back`, and `size`.
- **C17** (`solution.c`): one `malloc` of `q` slots, a `size_t size` count,
  and one `free` at the end.
- **Python 3.12+** (`solution.py`): a list used strictly at its right end.
- **Java** (`Solution.java`): a `long[]` array with a top count so every
  command avoids boxing.

The push and pop shape in C17 and Java shows the index discipline:

C17:

```c
if (strcmp(op, "push") == 0) {
    stack[size++] = value;
} else if (strcmp(op, "pop") == 0) {
    if (size == 0) {
        printf("empty\n");
    } else {
        --size;
        printf("%" PRId64 "\n", stack[size]);
    }
}
```

Java:

```java
if (op.equals("push")) {
    stack[size++] = Long.parseLong(tokens[pos++]);
} else if (op.equals("pop")) {
    if (size == 0) {
        out.append("empty\n");
    } else {
        out.append(stack[--size]).append('\n');
    }
}
```

C++20 uses the vector's end as the top, and Python mirrors it with list append
and pop:

```cpp
if (op == "push") {
    std::int64_t value = 0;
    std::cin >> value;
    stack.push_back(value);
} else if (op == "pop") {
    if (stack.empty()) {
        std::cout << "empty\n";
    } else {
        std::int64_t value = stack.back();
        stack.pop_back();
        std::cout << value << '\n';
    }
}
```

```python
if op == b"push":
    stack.append(int(data[pos]))
    pos += 1
elif op == b"pop":
    if not stack:
        out.append("empty")
    else:
        out.append(str(stack.pop()))
```

## Dry Run: A Short Command Sequence

Process `push 5`, `push 8`, `push 3`, `top`, `pop`, `push 7`, `pop`:

1. `push 5`: write index 0, size becomes 1. Stack: `[5]`.
2. `push 8`: write index 1, size becomes 2. Stack: `[5, 8]`.
3. `push 3`: write index 2, size becomes 3. Stack: `[5, 8, 3]`.
4. `top`: size is positive, so read index 2 and print `3`. Size stays 3.
5. `pop`: decrement size to 2, then print index 2's value `3`. Stack:
   `[5, 8]`.
6. `push 7`: write index 2 (the slot just vacated), size becomes 3. Stack:
   `[5, 8, 7]`.
7. `pop`: decrement size to 2, print `7`. Stack: `[5, 8]`.
8. Final output: `5 8` followed by a newline.

For the underflow test `pop`, `pop`, `top`/`peek`-style commands on an empty
stack,
each query prints `empty` and leaves size at 0; the final line is blank.

## Proof: The Prefix Invariant

:::proof title="Why the count fully describes the stack"
Invariant: at every step, `size` is between `0` and the capacity, and the
contents of the stack from bottom to top are exactly `data[0]` through
`data[size - 1]`. No slot at index `>= size` is considered live.

Initialization: before any command, `size = 0`, so the live prefix is empty,
which matches an empty stack.

Push: the new value is written at index `size`, which is inside the allocated
capacity because at most `q` pushes can occur and `size < q` before a push.
Then `size` increases by one. The live prefix now includes the old elements
unchanged followed by the new value at the top, so the invariant holds.

Pop: if `size == 0` the program prints `empty` and changes nothing, so the
invariant holds. Otherwise the decrement makes the old top index `size - 1`
outside the new live prefix, and the printed value is the last element of the
old prefix. The remaining prefix is identical to the old prefix without its
last element, which is exactly the stack after removing the top.

Top (peek): if `size == 0` it reports `empty` without mutation. Otherwise it
reads `data[size - 1]`, which is the last element of the live prefix and hence
the top element, and does not change the stack.

Size: reports `size`, the length of the live prefix. By induction every command
preserves the invariant, so the final print loop reads exactly the live
elements in bottom-to-top order.
:::

## Edge Cases and Common Mistakes

:::callout title="Stack bugs that appear under pressure"
- **Popping or peeking empty.** Always check `size == 0` before reading
  `data[size - 1]`; in Java an unchecked access throws, and in C or C++ it is
  undefined behavior.
- **Using `size` as the top index instead of the count.** With a count, `push`
  writes at `size` then increments; mixing conventions off-by-one is the most
  common stack bug.
- **Allocating too little.** The capacity must be at least the maximum number
  of simultaneous pushes, not the total number of commands if pushes can
  repeat after pops.
- **Underflow decrementing below zero.** Print or return an error and keep
  `size` unchanged.
- **Deleting memory in pop.** Pop removes the logical element, not the backing
  array; free the whole array only at the end.
- **Trailing-output formatting.** The final line must print for every case,
  including an empty stack, and there must be no trailing space before the
  newline.
:::

## Practice

Filter the **Sheet** tab by `stacks/stack-basics` for warm-up stack problems,
then complete these drills:

- Re-run all six cases in `tests.json`, especially `empty_operations` and
  `single_push_bounds`, which exercise underflow output.
- Add a `clear` command that sets `size` to zero in O(1) and a `capacity`
  command that reports the allocated limit.
- Implement a two-stack queue using a single array by growing one stack from
  each end, and verify that the two stacks never overwrite each other.
- Write a stack that grows by doubling and test it with 1,000 pushes followed
  by 1,000 pops in the local runner.
- Explain why checking only `size > 0` is enough to make `top` and `pop` safe
  and why the same check is not enough for an arbitrary array index.
