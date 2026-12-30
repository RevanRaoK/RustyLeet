---
title: BFS Level Order
volume: trees
slug: trees/bfs-level-order
summary: Process a tree layer by layer to answer depth and breadth questions.
est_minutes: 14
advanced: false
---

## Why Level Order Exists

Depth-first traversal dives to the bottom of one branch before touching its
sibling. That is ideal for subtree aggregates, but some questions are naturally
horizontal: which values sit at depth three, what does each row look like, what
is the tree's minimum depth, or which node is visible from the right side.
Breadth-first search answers those by exploring one layer at a time.

A queue turns the tree's branching shape into a wave. Every node at distance
`d` from the root is dequeued before any node at distance `d + 1`. The key
implementation trick is to snapshot the queue size at the start of each round:
that number is exactly the width of the current level, so the loop can process
that many nodes while appending their children for the next round.

## Visual: A Queue Wave Across Three Levels

:::visualizer kind=tree_heap_trie title="Level-order traversal on a balanced tree"
:::

The trace uses the tree encoded by `8 4 12 2 6 10 14 5`. Slot `0` is root
`8`, slots `1` and `2` are `4` and `12`, their children `2, 6` and `10, 14`
fill the next level, and slot `7` adds `5` as the left child of slot `3`
(`2`). Highlighted nodes are already processed; the active node is the one
leaving the queue right now.

The first level-start step records a width of `1`, so processing the root
queues `4` and `12`. Level `1` has width `2` and queues the four depth-two
nodes. Level `2` has width `4`, and node `2` queues `5` while the rest add
nothing. Finally level `3` contains only `5`. Pause after each level-start
step and note how the width matches the number of active visits that follow.

## Brute Force: Find Nodes at Each Depth Separately

A straightforward way to print levels is to choose a depth `d` and traverse
the whole tree with DFS, printing only nodes whose depth equals `d`. Repeat
that for every depth from zero to the tree height. Each pass is `O(n)`, and
there can be `O(n)` levels on a skewed tree, so the total time is `O(n^2)`.

This approach also needs the height first or a loose upper bound such as `n`.
It works and is easy to test against small examples, but every pass revisits
the same upper nodes just to discard them, and on a chain the output is one
node per full traversal.

## Bottleneck: Repeatedly Walking Past Earlier Levels

The wasted work comes from rediscovering the same nodes for every depth. Once
a node at depth `k` has been processed, its descendants are the only things
left to schedule; revisiting the root for each level discards the traversal
progress already made. A DFS that maintains a separate bucket per depth avoids
the repeated passes, but it needs one list per level and a way to preserve
left-to-right ordering within each bucket.

A FIFO queue solves both problems with one structure. Nodes are discovered in
the exact left-to-right order they should be printed, and the queue naturally
holds the frontier between processed and unprocessed nodes. To isolate one
level, record the frontier size before processing it; children appended during
the round sit behind that boundary and wait for the next round.

## Optimal: Queue With Level Boundaries

Level order runs in `O(n)` time because each node enters and leaves the queue
exactly once. Space is `O(w)` for the queue, where `w` is the maximum width of
the tree; on the last level of a balanced tree that is about `n / 2`, so the
worst-case space is `O(n)`.

```text
if root is null:
    print "levels=0"
    return
queue = [root]
levels = []
head = 0
while head < queue.size():
    width = queue.size() - head
    current = []
    repeat width times:
        node = queue[head]
        head += 1
        current.append(node.value)
        if node.left: queue.append(node.left)
        if node.right: queue.append(node.right)
    levels.append(current)
print "levels=" + levels.size()
for depth, level in levels:
    print "level " + depth + ":" followed by each value
```

An index `head` avoids costly front removals from an array-backed queue.
When the queue uses a linked deque, record `queue.size()` before the round
instead, because popping changes the size during the loop.

## Code in Four Languages

Input is the same level-order slot encoding used by the other tree chapters:
first `m`, then `m` tokens, each an integer or `null`. A non-null slot `i`
attaches to parent `(i - 1) / 2` as a left child when `i` is odd and a right
child when `i` is even; tokens with a missing parent are ignored. Output starts
with `levels=<count>` on its own line. Then each level prints one line of the
form `level <depth>:` followed by a space and each value in that level. An
empty tree prints only `levels=0`.

- **C++20** (`solution.cpp`): a `std::vector` queue with a `head` index and
  nested level vectors.
- **C17** (`solution.c`): `malloc`-owned node, order, and width arrays released
  before every return.
- **Python 3.12+** (`solution.py`): annotated lists and slice-like `head`
  stepping without copying the queue.
- **Java** (`Solution.java`): a fixed `int[]` queue sized to the node count.

All four count the width before expanding any node of the round:

C++20:

```cpp
std::size_t width = queue.size() - head;
for (std::size_t k = 0; k < width; ++k) {
    int cur = queue[head++];
    level.push_back(nodes[static_cast<std::size_t>(cur)].value);
    if (nodes[static_cast<std::size_t>(cur)].left >= 0) {
        queue.push_back(nodes[static_cast<std::size_t>(cur)].left);
    }
    if (nodes[static_cast<std::size_t>(cur)].right >= 0) {
        queue.push_back(nodes[static_cast<std::size_t>(cur)].right);
    }
}
```

C17:

```c
while (head < tail) {
    size_t width = tail - head;
    widths[level_count++] = width;
    for (size_t k = 0; k < width; ++k) {
        int cur = order[head++];
        if (nodes[cur].left >= 0) {
            order[tail++] = nodes[cur].left;
        }
        if (nodes[cur].right >= 0) {
            order[tail++] = nodes[cur].right;
        }
    }
}
```

Python 3.12+:

```python
while head < len(queue):
    width = len(queue) - head
    level: list[int] = []
    for _ in range(width):
        cur = queue[head]
        head += 1
        level.append(values[cur])
        if left[cur] >= 0:
            queue.append(left[cur])
        if right[cur] >= 0:
            queue.append(right[cur])
    levels.append(level)
```

Java:

```java
while (head < tail) {
    int width = tail - head;
    List<Long> level = new ArrayList<>();
    for (int k = 0; k < width; k++) {
        int cur = queue[head++];
        level.add(values[cur]);
        if (left[cur] >= 0) {
            queue[tail++] = left[cur];
        }
        if (right[cur] >= 0) {
            queue[tail++] = right[cur];
        }
    }
    levels.add(level);
}
```

## Dry Run: Complete Tree With One Extra Leaf

Consider the input tokens `8` and `8 4 12 2 6 10 14 5`. Slot 7 is `5`, the
right child of slot 5's? Check the parent rule: slot 7 has parent `(7 - 1) / 2
= 3`, and slot 3 holds `2`. Since 7 is odd, `5` becomes the left child of `2`,
not a child of `6`. The parsed tree is therefore:

- Level 0: `8`
- Level 1: `4 12`
- Level 2: `2 6 10 14`
- Level 3: `5`

Tracing the queue:

1. Start `queue = [8]`, `head = 0`. Width is `1`. Pop `8`, emit `8`, append
   `4` then `12`. Queue becomes `[4, 12]`.
2. Width is `2`. Pop `4`, emit `4`, append `2`, `6`. Pop `12`, emit `12`,
   append `10`, `14`. Queue becomes `[2, 6, 10, 14]`.
3. Width is `4`. Pop `2`, emit `2`, append its left child `5`; `6`, `10`,
   `14` have no children. Queue becomes `[5]`.
4. Width is `1`. Pop `5`, emit `5`, append nothing. Queue is empty.
5. Output is `levels=4`, then `level 0: 8`, `level 1: 4 12`,
   `level 2: 2 6 10 14`, and `level 3: 5`.

The snapshot width is what prevents `5` from leaking into the same printed
line as its parent `2`.

## Proof: BFS Visits Each Node Once in Depth Order

:::proof title="Queue invariant by induction on levels"
Claim: after processing `d` levels, the queue contains exactly the nodes at
depth `d + 1` in left-to-right order, and all nodes at depths `0..d` have been
emitted exactly once.

Base case: initially the queue holds only the root at depth `0` with width
`1`. Processing that single round emits the root and enqueues its left child
before its right child, so the queue holds exactly the depth-one nodes in
left-to-right order.

Inductive step: suppose the queue begins a round with exactly the nodes at
depth `d` in left-to-right order. The `width` captured before the loop equals
the queue length minus `head`, so the loop runs once for each depth-`d` node
and never touches nodes appended during the round. Each processed node is
emitted once and appends its left then right child. A tree node has exactly
one parent, so children are appended once, all at depth `d + 1`, and in the
order of their parents and child sides, which is left-to-right. After the
round, the queue's unprocessed suffix is precisely the depth `d + 1` nodes.

Termination holds because every round removes at least one node and there are
finitely many nodes. When the queue empties, every node has been emitted once
and levels appear in nondecreasing depth order.
:::

## Edge Cases and Common Mistakes

:::callout title="Level-order pitfalls"
- **Empty tree.** Print `levels=0` and no level lines; do not enter the queue
  loop with a missing root.
- **Capturing size too late.** If you read the queue length inside the loop
  after appending children, the round never ends or pulls grandchildren into
  the current level. Snapshot width first.
- **Right-to-left order.** Enqueue left child before right child; reversing
  them prints mirrored rows.
- **Using a stack instead of a queue.** A stack produces depth-first order and
  ruins the level grouping.
- **Sparse slots.** Slot `i` has parent `(i - 1) / 2`; a token whose parent
  slot is `null` is dropped, and odd slots are always left children.
- **Large skew.** The queue stays small on a chain, but recursion-free BFS is
  still a safe choice when height is huge and stack space is limited.
- **Output format.** The colon after each level label has no trailing space
  before the first value; the space is inserted only when printing a value.
:::

## Practice

Filter the **Sheet** tab by `trees/bfs-level-order` for layer-oriented tree
tasks. For each problem, decide first whether you need level boundaries or
just ordinary breadth-first order.

- Compute the right-side view by keeping the last value seen at each level.
- Find the minimum depth to a leaf: stop as soon as the first level containing
  a leaf is processed.
- Print each level in reverse order without reversing the whole output by
  collecting one temporary buffer per round.
- Connect nodes on the same level with a next pointer, using the queue's width
  to know when a row ends.
- Check the four languages against all seven cases in `tests.json`, including
  the empty tree and the uneven wide tree.
