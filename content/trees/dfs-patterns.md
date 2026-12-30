---
title: DFS Patterns
volume: trees
slug: trees/dfs-patterns
summary: Pass state down and return aggregates up to solve path and subtree problems.
est_minutes: 16
advanced: false
---

## Why Depth-First Patterns Matter

Many tree questions are phrased locally but depend on whole subtrees: how tall
is this branch, what is the sum below that node, what is the longest path
between any two nodes, does a root-to-leaf path hit a target? All of them yield
to one recursive habit: send context downward as arguments, compute a summary
on the way back up, and combine child summaries at the parent.

This two-way traffic is the heart of depth-first search on trees. Top-down
state might be the current depth, a running path sum, or a list of ancestors.
Bottom-up state is whatever the parent needs from a finished subtree: its
height, count, total, or best path seen inside it. Once you separate those two
directions, tree recursion stops feeling like guesswork and starts reading like
a fold over a branching structure.

## Visual: Down With Depth, Up With Aggregates

:::visualizer kind=tree_heap_trie title="DFS returning subtree statistics"
:::

The trace runs on the tree encoded by `5 3 8 1 4 null 9`, with root `5`, left
child `3` carrying `1` and `4`, and right child `8` carrying a right child `9`.
Each descent step carries a depth value down the call chain and marks the
current node active. Each return step shows the height, sum, count, and
diameter computed from the two child results and highlights the completed
subtree nodes.

Watch node `3` return height `1` and diameter `2` because its two children `1`
and `4` form a path of two edges through it. Node `8` returns height `1` with
diameter `1`, since only its right child `9` exists. The root combines those
reports and finds the longest path `1 - 3 - 5 - 8 - 9` of four edges.

## Brute Force: Recompute From Scratch for Every Node

A direct but slow approach answers each aggregate query by launching a fresh
walk. To find the height of every node, call a separate subtree-height routine
on each node; to find the diameter, try every pair of nodes and trace the path
between them; to compute subtree sums, traverse the subtree of each node from
its root. Each of those performs `O(n)` work per node and becomes `O(n^2)` on a
chain, while checking all node pairs can reach `O(n^3)` if path finding is
naive.

The brute force obscures useful structure. A subtree's height and sum do not
depend on how many times we ask; they are fixed properties that can be shared
between the node, its parent, and any ancestor.

## Bottleneck: Repeating Identical Subtree Work

The bottleneck is duplicated computation across ancestors. Node `x`'s height
is one more than the larger child height; its sum is its value plus both child
sums. Computing that for `x` already computes the child answers, yet the brute
force throws them away and computes them again when the parent asks. On a
skewed tree the same leaf is revisited once per ancestor, and on a balanced
tree each level repeats work proportional to the subtree below it.

A second trap is global mutable state that is never restored. A path list that
appends on the way down must remove its last element on the way back up, or
sibling branches see stale ancestors. Treating down-state as read-only
arguments and up-state as returned values avoids that class of bug entirely.

## Optimal: One Postorder Pass With Returned Records

A single recursive DFS visits each node once. Each call returns a small record
combining the child records with the node's own value. The recurrence is `T(n)
= T(left) + T(right) + O(1)`, which is `O(n)` time and `O(h)` stack space.

```text
dfs(node, depth):
    if node is null:
        return empty aggregate with height = -1
    left = dfs(node.left, depth + 1)
    right = dfs(node.right, depth + 1)
    height = 1 + max(left.height, right.height)
    sum = node.value + left.sum + right.sum
    count = 1 + left.count + right.count
    arm_l = left.count > 0 ? left.height + 1 : 0
    arm_r = right.count > 0 ? right.height + 1 : 0
    diameter = max(left.diameter, right.diameter, arm_l + arm_r)
    return record(height, sum, count, diameter)
```

The arm values are edges from the current node to the deepest node in each
child subtree, or zero when that child is missing. Their sum is the longest
path that passes through the current node. Maxing that with the best paths
already found inside the children gives the subtree diameter. Passing `depth`
down is optional for these aggregates, but the same argument slot carries
path sums, ancestor collections, or allowed bounds in other problems.

Iterative postorder is possible with an explicit stack and a visited marker,
but the recursive version maps directly onto the structural definition and is
the right place to start.

## Code in Four Languages

The stdin format matches the traversal chapter: a slot count `m`, then `m`
tokens where each token is an integer or `null`. Slots follow level order with
parent `(i - 1) / 2`; odd slots are left children and even slots are right
children. The program prints one line:

`max_depth=<levels> nodes=<count> sum=<i64> diameter=<edges>`

An empty tree prints zero for every field. `max_depth` is the number of levels
from root to deepest node, `diameter` counts edges on the longest path, and
all sums use 64-bit integers.

Each implementation keeps the tree in flat arrays plus a `dfs` function that
returns a record:

- **C++20** (`solution.cpp`): `std::vector<Node>` and a `Stats` struct with
  `std::int64_t` aggregates; portable headers only.
- **C17** (`solution.c`): `malloc` arrays, manual cleanup, `PRId64` output.
- **Python 3.12+** (`solution.py`): a typed `Stats` class with `__slots__`.
- **Java** (`Solution.java`): one `public class Solution` with a private
  `Stats` holder and `long` sums.

C++20:

```cpp
static Stats dfs(const std::vector<Node>& nodes, int id) {
    Stats result;
    if (id < 0) {
        return result;
    }
    const Node& node = nodes[static_cast<std::size_t>(id)];
    Stats left = dfs(nodes, node.left);
    Stats right = dfs(nodes, node.right);
    result.sum = node.value + left.sum + right.sum;
    result.count = 1 + left.count + right.count;
    int left_arm = left.count > 0 ? left.height + 1 : 0;
    int right_arm = right.count > 0 ? right.height + 1 : 0;
    result.height = std::max(left_arm, right_arm);
    result.diameter = std::max(left.diameter, right.diameter);
    result.diameter = std::max(result.diameter, left_arm + right_arm);
    return result;
}
```

C17:

```c
static Stats dfs(const Node *nodes, int id) {
    Stats result = {0, 0, -1, 0};
    if (id < 0) {
        return result;
    }
    Stats left = dfs(nodes, nodes[id].left);
    Stats right = dfs(nodes, nodes[id].right);
    result.sum = nodes[id].value + left.sum + right.sum;
    result.count = 1 + left.count + right.count;
    int left_arm = left.count > 0 ? left.height + 1 : 0;
    int right_arm = right.count > 0 ? right.height + 1 : 0;
    result.height = left_arm > right_arm ? left_arm : right_arm;
    result.diameter = left.diameter > right.diameter ? left.diameter : right.diameter;
    int through = left_arm + right_arm;
    if (through > result.diameter) {
        result.diameter = through;
    }
    return result;
}
```

Python 3.12+:

```python
def dfs(values: list[int], left: list[int], right: list[int], node: int) -> Stats:
    if node < 0:
        return Stats()
    lstat = dfs(values, left, right, left[node])
    rstat = dfs(values, left, right, right[node])
    result = Stats()
    result.total = values[node] + lstat.total + rstat.total
    result.count = 1 + lstat.count + rstat.count
    larm = lstat.height + 1 if lstat.count > 0 else 0
    rarm = rstat.height + 1 if rstat.count > 0 else 0
    result.height = max(larm, rarm)
    result.diameter = max(lstat.diameter, rstat.diameter, larm + rarm)
    return result
```

Java:

```java
private static Stats dfs(long[] values, int[] left, int[] right, int node) {
    Stats result = new Stats();
    if (node < 0) {
        return result;
    }
    Stats lstat = dfs(values, left, right, left[node]);
    Stats rstat = dfs(values, left, right, right[node]);
    result.total = values[node] + lstat.total + rstat.total;
    result.count = 1 + lstat.count + rstat.count;
    int larm = lstat.count > 0 ? lstat.height + 1 : 0;
    int rarm = rstat.count > 0 ? rstat.height + 1 : 0;
    result.height = Math.max(larm, rarm);
    result.diameter = Math.max(Math.max(lstat.diameter, rstat.diameter), larm + rarm);
    return result;
}
```

## Dry Run: Tree `5 3 8 1 4 null 9`

The token list has seven slots. Slot 0 is root `5`; slots 1 and 2 are children
`3` and `8`; slots 3 and 4 are children `1` and `4` of `3`; slot 5 is the
missing left child of `8`; slot 6 is right child `9` of `8`.

1. **Node `1` (depth 2).** Both children are missing. Height `0`, sum `1`,
   count `1`, diameter `0`.
2. **Node `4` (depth 2).** Same shape: height `0`, sum `4`, count `1`,
   diameter `0`.
3. **Node `3` (depth 1).** Left arm `1`, right arm `1`; height `1`; sum
   `3 + 1 + 4 = 8`; count `3`; diameter `max(0, 0, 1 + 1) = 2`.
4. **Node `9` (depth 2).** Leaf: height `0`, sum `9`, count `1`, diameter `0`.
5. **Node `8` (depth 1).** Left missing, right child has height `0`, so arms
   are `0` and `1`; height `1`, sum `8 + 9 = 17`, count `2`, diameter `1`.
6. **Root `5` (depth 0).** Left arm `1 + 1 = 2`, right arm `1 + 1 = 2`;
   height `2`; sum `5 + 8 + 17 = 30`; count `1 + 3 + 2 = 6`; diameter
   `max(2, 1, 2 + 2) = 4`.
7. **Final line.** `max_depth=3 nodes=6 sum=30 diameter=4`. The three levels
   are `{5}`, `{3, 8}`, and `{1, 4, 9}`.

## Proof: The Returned Record Matches the Subtree

:::proof title="Structural induction on the subtree"
Claim: for every node `v`, the record returned by `dfs(v)` reports the correct
height, node count, sum, and diameter of the subtree rooted at `v`.

Base case: `v` is missing, represented by an id below zero. The call returns
an empty record with count zero, sum zero, height `-1`, and diameter zero,
which describes an empty tree.

Inductive step: assume the claims hold for both child subtrees `L` and `R`.
The subtree of `v` consists of `v` plus `L` and `R`, disjoint. Therefore its
count is `1 + count(L) + count(R)` and its sum is `value(v) + sum(L) +
sum(R)`. The longest downward path from `v` enters either `L` or `R`, so its
length in edges is the larger of `height(L) + 1` (or zero if absent) and the
analogous right arm; that is exactly `height(v)`. Any path inside the subtree
either stays wholly inside `L`, stays wholly inside `R`, or passes through `v`.
The first two are bounded by the returned child diameters; the third joins the
deepest arm of `L` to the deepest arm of `R`, giving `arm_l + arm_r`. Taking
the maximum covers all paths, so `diameter(v)` is correct.

The recursion terminates because each child subtree has strictly fewer nodes
than its parent. A root call therefore returns the exact statistics of the
whole tree, and the empty-tree case follows from the base record.
:::

## Edge Cases and Common Mistakes

:::callout title="DFS pitfalls"
- **Empty tree.** Print zeros for all fields; never dereference a missing
  root, and keep the empty height `-1` internal so a leaf reports height `0`.
- **Diameter through the root.** Do not take only the larger child diameter;
  the best path may join the deepest left and right arms through the current
  node.
- **One-sided trees.** A chain has diameter equal to its depth in edges minus
  one; the missing arm contributes `0`, not `-1`.
- **Overflow in sums.** Accumulate in `int64_t`/`long`; Python integers are
  arbitrary precision, but C, C++, and Java need explicit 64-bit types.
- **Forgetting to restore path state.** If you pass a mutable path list down,
  remove the node before returning to the parent or siblings inherit it.
- **Recursion limit.** A skewed tree of many thousands of nodes can overflow
  the call stack in compiled languages; use an explicit stack when input size
  is unbounded.
- **Ignoring orphan slots.** A non-null token whose parent slot is missing is
  dropped, matching the traversal chapter's parsing rule.
:::

## Practice

Open the **Sheet** tab and filter by `trees/dfs-patterns` to find problems about
subtree aggregates and root-to-leaf paths. Before coding, write down what
state travels downward and what record travels upward.

- Compute the maximum root-to-leaf path sum, passing the accumulated sum down
  and returning the best complete path up.
- Find the lowest node whose subtree sum matches a target, returning both the
  sum and the selected node id in one record.
- Check whether the tree is height-balanced at every node by returning height
  and a balance flag together.
- Count good nodes where no ancestor has a larger value by passing the current
  maximum downward.
- Run the seven cases in `tests.json`, including the empty tree, single node,
  skewed chain, and negative values, and compare all four languages.
