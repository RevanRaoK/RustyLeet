import sys


class Stats:
    __slots__ = ("total", "count", "height", "diameter")

    def __init__(self, total: int = 0, count: int = 0, height: int = -1, diameter: int = 0) -> None:
        self.total = total
        self.count = count
        self.height = height
        self.diameter = diameter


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


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    slots = int(tokens[0])
    values: list[int] = []
    left: list[int] = []
    right: list[int] = []
    slot_of = [-1] * slots
    root = -1
    for i in range(slots):
        token = tokens[1 + i]
        if token == b"null":
            continue
        if i > 0 and slot_of[(i - 1) // 2] == -1:
            continue
        node = len(values)
        values.append(int(token))
        left.append(-1)
        right.append(-1)
        slot_of[i] = node
        if i == 0:
            root = node
        else:
            parent = slot_of[(i - 1) // 2]
            if i % 2 == 1:
                left[parent] = node
            else:
                right[parent] = node
    stats = Stats()
    if root >= 0:
        stats = dfs(values, left, right, root)
    depth = stats.height + 1 if stats.count > 0 else 0
    sys.stdout.write(
        f"max_depth={depth} nodes={stats.count} sum={stats.total} diameter={stats.diameter}\n"
    )


if __name__ == "__main__":
    main()
