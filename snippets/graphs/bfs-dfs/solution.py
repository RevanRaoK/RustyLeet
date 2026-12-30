import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    m = int(data[1])
    source = int(data[2])
    adj: list[list[int]] = [[] for _ in range(n)]
    pos = 3
    for _ in range(m):
        u = int(data[pos])
        v = int(data[pos + 1])
        pos += 2
        adj[u].append(v)
        adj[v].append(u)
    for row in adj:
        row.sort()
    bfs_order: list[int] = []
    dist = [-1] * n
    bfs_seen = [False] * n
    queue: list[int] = [source]
    head = 0
    bfs_seen[source] = True
    dist[source] = 0
    while head < len(queue):
        u = queue[head]
        head += 1
        bfs_order.append(u)
        for v in adj[u]:
            if not bfs_seen[v]:
                bfs_seen[v] = True
                dist[v] = dist[u] + 1
                queue.append(v)
    dfs_order: list[int] = []
    dfs_seen = [False] * n
    next_idx = [0] * n
    stack: list[int] = [source]
    dfs_seen[source] = True
    dfs_order.append(source)
    while stack:
        u = stack[-1]
        row = adj[u]
        idx = next_idx[u]
        while idx < len(row) and dfs_seen[row[idx]]:
            idx += 1
        next_idx[u] = idx
        if idx < len(row):
            v = row[idx]
            next_idx[u] = idx + 1
            dfs_seen[v] = True
            stack.append(v)
            dfs_order.append(v)
        else:
            stack.pop()
    lines = [
        "bfs:" + "".join(f" {v}" for v in bfs_order),
        "dfs:" + "".join(f" {v}" for v in dfs_order),
        "dist:" + "".join(f" {d}" for d in dist),
    ]
    sys.stdout.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
