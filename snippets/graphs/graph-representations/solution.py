import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    m = int(data[1])
    adj: list[list[int]] = [[] for _ in range(n)]
    pos = 2
    for _ in range(m):
        u = int(data[pos])
        v = int(data[pos + 1])
        pos += 2
        adj[u].append(v)
        adj[v].append(u)
    for row in adj:
        row.sort()
    lines = [" ".join(str(len(row)) for row in adj)]
    for i in range(n):
        if adj[i]:
            lines.append(f"{i}: " + " ".join(str(neighbor) for neighbor in adj[i]))
        else:
            lines.append(f"{i}:")
    sys.stdout.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
