import sys


class SegmentTree:
    def __init__(self, values: list[int]) -> None:
        self.n = len(values)
        self.sum = [0] * (4 * self.n + 4)
        self.minimum = [0] * (4 * self.n + 4)
        if self.n > 0:
            self._build(1, 0, self.n - 1, values)

    def _build(self, node: int, l: int, r: int, values: list[int]) -> None:
        if l == r:
            self.sum[node] = values[l]
            self.minimum[node] = values[l]
            return
        mid = l + (r - l) // 2
        self._build(node * 2, l, mid, values)
        self._build(node * 2 + 1, mid + 1, r, values)
        self._pull(node)

    def _pull(self, node: int) -> None:
        self.sum[node] = self.sum[node * 2] + self.sum[node * 2 + 1]
        self.minimum[node] = min(self.minimum[node * 2], self.minimum[node * 2 + 1])

    def update(self, index: int, value: int) -> None:
        if self.n <= 0 or index < 0 or index >= self.n:
            return
        self._update(1, 0, self.n - 1, index, value)

    def _update(self, node: int, l: int, r: int, index: int, value: int) -> None:
        if l == r:
            self.sum[node] = value
            self.minimum[node] = value
            return
        mid = l + (r - l) // 2
        if index <= mid:
            self._update(node * 2, l, mid, index, value)
        else:
            self._update(node * 2 + 1, mid + 1, r, index, value)
        self._pull(node)

    def query_sum(self, left: int, right: int) -> int:
        if self.n <= 0:
            return 0
        return self._query_sum(1, 0, self.n - 1, left, right)

    def _query_sum(self, node: int, l: int, r: int, ql: int, qr: int) -> int:
        if ql <= l and r <= qr:
            return self.sum[node]
        mid = l + (r - l) // 2
        result = 0
        if ql <= mid:
            result += self._query_sum(node * 2, l, mid, ql, qr)
        if qr > mid:
            result += self._query_sum(node * 2 + 1, mid + 1, r, ql, qr)
        return result

    def query_min(self, left: int, right: int) -> int:
        if self.n <= 0:
            return (1 << 63) - 1
        return self._query_min(1, 0, self.n - 1, left, right)

    def _query_min(self, node: int, l: int, r: int, ql: int, qr: int) -> int:
        if ql <= l and r <= qr:
            return self.minimum[node]
        mid = l + (r - l) // 2
        result: int | None = None
        if ql <= mid:
            result = self._query_min(node * 2, l, mid, ql, qr)
        if qr > mid:
            right = self._query_min(node * 2 + 1, mid + 1, r, ql, qr)
            result = right if result is None else min(result, right)
        assert result is not None
        return result


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    n = int(tokens[0])
    values = [int(t) for t in tokens[1:1 + n]]
    tree = SegmentTree(values)
    idx = 1 + n
    if idx >= len(tokens):
        return
    q = int(tokens[idx])
    idx += 1
    out: list[str] = []
    for _ in range(q):
        op = tokens[idx].decode()
        a = int(tokens[idx + 1])
        b = int(tokens[idx + 2])
        idx += 3
        if op == "U":
            tree.update(a, b)
        elif op == "S":
            out.append(str(tree.query_sum(a, b)))
        elif op == "M":
            out.append(str(tree.query_min(a, b)))
    sys.stdout.write("".join(line + "\n" for line in out))


if __name__ == "__main__":
    main()
