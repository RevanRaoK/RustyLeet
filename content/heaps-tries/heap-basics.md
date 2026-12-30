---
title: Heap Basics
volume: heaps-tries
slug: heaps-tries/heap-basics
summary: Maintain a binary heap and reason about sift-up, sift-down, and heapify.
est_minutes: 16
advanced: false
---

## Why Heaps Exist

A priority queue needs two operations to be fast: add a new item with a
priority, and remove the item with the best priority. Re-sorting an array after
every change is wasteful, and scanning for the minimum is linear. A binary heap
implements a priority queue with `O(log n)` insertion and removal while keeping
the minimum (or maximum) immediately accessible at the root.

The structure is a complete binary tree packed into a plain array. Index `i`
has children at `2 * i + 1` and `2 * i + 2` and parent at `(i - 1) / 2`. That
layout avoids pointers, keeps every level full except possibly the last, and
puts the tree height at `floor(log2 n)`. The heap property is local: each
parent compares no greater than its children in a min-heap, or no smaller in a
max-heap. Global order is deliberately absent; only the extreme value is
guaranteed, and that is enough for priority queues, scheduling, and graph
algorithms.

## Visual: Sift-Up and Sift-Down in Array Form

:::visualizer kind=tree_heap_trie title="Min-heap push and pop"
:::

The trace begins with an empty heap and pushes `5, 3, 8, 1, 9, 2`. Each push
first appends the new value at the next free array position, then compares it
with its parent and swaps upward while the child is smaller. Active marks the
index currently being repaired and compare highlights the parent-child pair
under inspection. Watch `1` climb two levels: it starts under `3`, swaps with
`3`, then swaps with `5` to reach the root.

After all pushes, popping removes the root minimum and moves the last array
value to index `0`. The same compare/active highlights walk down the tree,
swapping with the smaller child until every parent is at most both of its
children again. Because the tree shape is complete, no balancing rules are
needed; only the values move.

## Brute Force: Keep a Sorted Array

A sorted array supports finding and removing the minimum at the front in
`O(1)` (or `O(n)` after shifting elements left), but inserting a new priority
requires finding its position by binary search and shifting the suffix, which
is `O(n)`. Removing the front also shifts all remaining elements, another
`O(n)` operation. With `q` operations, the total is `O(q n)`.

A linked sorted list avoids shifting but binary search is impossible on a
linked structure, so insertion walks linearly to its slot. An unsorted array
has `O(1)` insertion by appending, while removing the minimum scans all `n`
elements. Neither simple arrangement gets both operations below linear time.

## Bottleneck: Maintaining Total Order for One Extreme

Sorted structures pay to maintain the exact rank of every element, yet a
priority queue only needs to identify the minimum. The heap relaxes total order
into a parent-child relation. A new value can violate the property only along
the path from its insertion leaf to the root, so one upward repair fixes the
whole tree. Removing the root replaces it with the last leaf, which can only
violate the property along a single downward path.

That local view gives logarithmic work per operation because the tree height
is logarithmic. Keeping the tree complete by filling array positions left to
right also keeps height minimal without rotations. The only subtlety is that
swapping a parent and child in the array is equivalent to swapping them in the
tree; indices encode the structure.

## Optimal: Binary Heap Operations

Insertion appends the value at index `n` and sifts up: while the index is not
the root and the parent is larger, swap and move to the parent. Deletion of
the minimum saves `data[0]`, moves the last array value into `0`, shrinks the
array, then sifts down: while a child exists, pick the smaller of the two
children and swap if it is smaller than the current value.

```text
push(x):
    data.append(x)
    i = data.size - 1
    while i > 0:
        parent = (i - 1) / 2
        if data[parent] <= data[i]: break
        swap(data[parent], data[i])
        i = parent

pop_min():
    if data.empty: fail
    result = data[0]
    last = data.pop_back()
    if data not empty:
        data[0] = last
        sift_down(0)
    return result

sift_down(i):
    loop:
        smallest = i
        left = 2*i + 1, right = 2*i + 2
        if left < size and data[left] < data[smallest]: smallest = left
        if right < size and data[right] < data[smallest]: smallest = right
        if smallest == i: break
        swap(data[i], data[smallest])
        i = smallest
```

Each operation touches at most one root-to-leaf path, so both cost `O(log n)`
with a constant number of comparisons per level. Peek is `O(1)`. Space is
`O(n)` for the array itself with no node objects. Building a heap from an
unsorted array by calling `sift_down` from the last internal node back to the
root costs `O(n)`, not `O(n log n)`, because shallow nodes are numerous and
deep nodes are few.

## Code in Four Languages

The stdin format starts with `q`, followed by `q` operation tokens:

- `P x`: push `x` into the min-heap.
- `O`: pop and print the minimum, or `empty` if the heap has no elements.
- `T`: print the minimum without removing it, or `empty`.
- `A`: print the internal heap array in index order separated by spaces, or
  `empty` when the heap is empty.

- **C++20** (`solution.cpp`): a `MinHeap` class wrapping `std::vector` with
  `push`, `pop`, and `print_array`.
- **C17** (`solution.c`): a growable `int64_t` array with `realloc` checks and
  explicit `heap_free`.
- **Python 3.12+** (`solution.py`): a list-backed class with `pop` returning
  `None` when empty.
- **Java** (`Solution.java`): one `public class Solution` with a resizable
  `long[]` and `Long` boxed return for empty pops.

The sift-up loop is the same in every language:

C++20:

```cpp
void push(std::int64_t value) {
    data.push_back(value);
    std::size_t i = data.size() - 1;
    while (i > 0) {
        std::size_t parent = (i - 1) / 2;
        if (data[parent] <= data[i]) {
            break;
        }
        std::swap(data[parent], data[i]);
        i = parent;
    }
}
```

C17:

```c
while (i > 0) {
    size_t parent = (i - 1) / 2;
    if (heap->data[parent] <= heap->data[i]) {
        break;
    }
    int64_t tmp = heap->data[parent];
    heap->data[parent] = heap->data[i];
    heap->data[i] = tmp;
    i = parent;
}
```

Python 3.12+:

```python
while i > 0:
    parent = (i - 1) // 2
    if self.data[parent] <= self.data[i]:
        break
    self.data[parent], self.data[i] = self.data[i], self.data[parent]
    i = parent
```

Java:

```java
while (i > 0) {
    int parent = (i - 1) / 2;
    if (data[parent] <= data[i]) {
        break;
    }
    long tmp = data[parent];
    data[parent] = data[i];
    data[i] = tmp;
    i = parent;
}
```

## Dry Run: Pushing `5, 3, 8, 1, 9, 2` Then Popping

1. Push `5`: `[5]`.
2. Push `3`: append at index 1, parent `5 > 3`, swap. Array `[3, 5]`.
3. Push `8`: append at index 2, parent `3 <= 8`, stop. Array `[3, 5, 8]`.
4. Push `1`: append at index 3, parent index 1 holds `5 > 1`, swap to get
   `[3, 1, 8, 5]`; index 1's parent is index 0 holding `3 > 1`, swap to get
   `[1, 3, 8, 5]`.
5. Push `9`: append index 4, parent index 1 holds `3 <= 9`, stop. Array
   `[1, 3, 8, 5, 9]`.
6. Push `2`: append index 5, parent index 2 holds `8 > 2`, swap to get
   `[1, 3, 2, 5, 9, 8]`; index 2's parent index 0 holds `1 <= 2`, stop.
7. Pop: minimum `1` leaves, last value `8` moves to index 0. Compare children
   `3` and `2`, smaller is `2` at index 2; `8 > 2` so swap: `[2, 3, 8, 5, 9]`.
   Continue at index 2, which has no children, stop.
8. Final heap array: `2 3 8 5 9`, with the next minimum `2` ready at the root.

## Proof: The Heap Property Is Restored

:::proof title="Invariant after sift-up and sift-down"
Claim: if the array satisfies the min-heap property before `push` or `pop`,
then it still does afterward, and `pop` returns the global minimum.

Sift-up: before appending `x`, every parent is at most its children. Appending
at the end gives a valid complete tree but may violate the property only on
the new edge to its parent; all other edges are unchanged. If `x` is smaller
than its parent, swapping exchanges their values. The parent's other child was
at least the old parent value, which is now at the lower position, so both new
child edges from the old parent side remain valid; the only possible violation
moves one level up. Repeating terminates at the root or when the parent is no
larger, restoring the invariant everywhere.

Sift-down: removing the minimum and placing the last value at the root may
violate the property only at the root, since all other parent-child edges are
unchanged and the last leaf position was removed. At index `i`, the smaller
child `c` is no larger than the other child. If `data[i] <= data[c]`, then
`data[i]` is at most both children and all edges below are already valid, so
stopping is safe. Otherwise swapping with `c` makes the new value at `i` at
most both children, and the only possible violation moves down to `c`. The
process terminates at a leaf or when no swap is needed.

Minimum: in a min-heap every child is at least its parent, so along any path
from the root values never decrease. Therefore `data[0]` is at most every
element, and popping it returns a global minimum. Duplicates are equal under
`<=`, so any one of several equal minima may be returned.
:::

## Edge Cases and Common Mistakes

:::callout title="Heap pitfalls"
- **Empty heap.** `O` and `T` must print `empty`; never index `data[0]` when
  the size is zero.
- **Popping the last element.** When the heap had size one, the array becomes
  empty; do not assign `data[0]` from a popped element.
- **Choosing the wrong child.** Sift-down must pick the smaller child, using
  two separate comparisons, not the left child unconditionally.
- **Off-by-one indexing.** Zero-based children are `2*i + 1` and `2*i + 2`;
  parent is `(i - 1) / 2` using integer division.
- **Strict versus non-strict comparison.** Using `data[left] <= data[i]` in
  sift-down can loop forever when values tie; compare the child against the
  current smallest with strict `<` and stop when `smallest == i`.
- **Shifting the whole array.** Do not erase from the front; swap with the
  last element and shrink. Array order other than the heap property is not
  semantically relevant, though `A` exposes the deterministic layout.
- **Overflow in comparisons.** Use signed 64-bit keys so negative priorities
  compare correctly.
:::

## Practice

Open the **Sheet** tab and filter by `heaps-tries/heap-basics`. Implement the
heap from scratch before using a standard library priority queue.

- Build a max-heap by reversing the comparison and verify `sift_down` from the
  last internal index to zero builds a valid heap in linear time.
- Add a `decrease_key(index, value)` operation that updates an element and
  sifts up or down depending on the change direction.
- Merge two sorted streams with a min-heap that stores `(value, stream_index)`
  pairs.
- Implement heap sort in place by swapping the maximum to the end and shrinking
  the heap, then compare with the library sort.
- Run all seven cases in `tests.json`, including empty operations, duplicate
  and negative keys, interleaved queries, and the 20-value array layout.
