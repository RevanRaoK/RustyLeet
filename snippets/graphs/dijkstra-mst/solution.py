import heapq
import sys


class DisjointSet:
    def __init__(self, n: int) -> None:
        self.parent = list(range(n))
        self.size = [1] * n

    def find(self, x: int) -> int:
        root = x
        while self.parent[root] != root:
            root = self.parent[root]
        while self.parent[x] != x:
            nxt = self.parent[x]
            self.parent[x] = root
            x = nxt
        return root

    def unite(self, a: int, b: int) -> bool:
        ra = self.find(a)
        rb = self.find(b)
        if ra == rb:
            return False
        if self.size[ra] < self.size[rb] or (self.size[ra] == self.size[rb] and ra > rb):
            ra, rb = rb, ra
        self.parent[rb] = ra
        self.size[ra] += self.size[rb]
        return True


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    m = int(data[1])
    source = int(data[2])
    adj: list[list[tuple[int, int]]] = [[] for _ in range(n)]
    edges: list[tuple[int, int, int, int]] = []
    pos = 3
    for index in range(m):
        u = int(data[pos])
        v = int(data[pos + 1])
        w = int(data[pos + 2])
        pos += 3
        adj[u].append((v, w))
        adj[v].append((u, w))
        edges.append((u, v, w, index))
    for row in adj:
        row.sort()
    inf = 10**30
    dist = [inf] * n
    dist[source] = 0
    heap: list[tuple[int, int]] = [(0, source)]
    while heap:
        d, u = heapq.heappop(heap)
        if d != dist[u]:
            continue
        for v, w in adj[u]:
            nd = d + w
            if nd < dist[v]:
                dist[v] = nd
                heapq.heappush(heap, (nd, v))
    edges.sort(key=lambda e: (e[2], min(e[0], e[1]), max(e[0], e[1]), e[3]))
    dsu = DisjointSet(n)
    mst_cost = 0
    used = 0
    for u, v, w, _index in edges:
        if dsu.unite(u, v):
            mst_cost += w
            used += 1
            if used == n - 1:
                break
    connected = n <= 1 or used == n - 1
    dist_text = " ".join(str(-1 if value == inf else value) for value in dist)
    sys.stdout.write(f"dist: {dist_text}\n")
    if connected:
        sys.stdout.write(f"mst: {mst_cost}\n")
    else:
        sys.stdout.write("mst: disconnected\n")


if __name__ == "__main__":
    main()
