import heapq
import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    m = int(data[1])
    adj: list[list[int]] = [[] for _ in range(n)]
    indegree = [0] * n
    pos = 2
    for _ in range(m):
        u = int(data[pos])
        v = int(data[pos + 1])
        pos += 2
        adj[u].append(v)
        indegree[v] += 1
    for row in adj:
        row.sort()
    ready = [i for i in range(n) if indegree[i] == 0]
    heapq.heapify(ready)
    order: list[int] = []
    while ready:
        u = heapq.heappop(ready)
        order.append(u)
        for v in adj[u]:
            indegree[v] -= 1
            if indegree[v] == 0:
                heapq.heappush(ready, v)
    if len(order) != n:
        sys.stdout.write("cycle\n")
        return
    sys.stdout.write(" ".join(str(v) for v in order) + "\n")


if __name__ == "__main__":
    main()
