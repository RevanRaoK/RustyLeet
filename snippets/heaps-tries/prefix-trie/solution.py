import sys


class Trie:
    def __init__(self) -> None:
        self.next: list[list[int]] = [[-1] * 26]
        self.terminal: list[bool] = [False]
        self.subtree: list[int] = [0]

    def add_node(self) -> int:
        node = len(self.next)
        self.next.append([-1] * 26)
        self.terminal.append(False)
        self.subtree.append(0)
        return node

    def insert(self, word: str) -> None:
        path = [0]
        cur = 0
        for ch in word:
            c = ord(ch) - 97
            nxt = self.next[cur][c]
            if nxt < 0:
                nxt = self.add_node()
                self.next[cur][c] = nxt
            cur = nxt
            path.append(cur)
        if self.terminal[cur]:
            return
        self.terminal[cur] = True
        for node in path:
            self.subtree[node] += 1

    def contains(self, word: str) -> bool:
        cur = 0
        for ch in word:
            c = ord(ch) - 97
            nxt = self.next[cur][c]
            if nxt < 0:
                return False
            cur = nxt
        return self.terminal[cur]

    def count_prefix(self, prefix: str) -> int:
        cur = 0
        for ch in prefix:
            c = ord(ch) - 97
            nxt = self.next[cur][c]
            if nxt < 0:
                return 0
            cur = nxt
        return self.subtree[cur]


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    q = int(tokens[0])
    idx = 1
    trie = Trie()
    out: list[str] = []
    for _ in range(q):
        op = tokens[idx].decode()
        word = tokens[idx + 1].decode()
        idx += 2
        if op == "I":
            trie.insert(word)
        elif op == "Q":
            out.append("yes" if trie.contains(word) else "no")
        elif op == "C":
            out.append(str(trie.count_prefix(word)))
    sys.stdout.write("".join(line + "\n" for line in out))


if __name__ == "__main__":
    main()
