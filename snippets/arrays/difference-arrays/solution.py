import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    pos = 0
    n = int(data[pos])
    pos += 1
    values = [int(token) for token in data[pos:pos + n]]
    pos += n
    diff = [0] * (n + 1)
    if n > 0:
        diff[0] = values[0]
        for i in range(1, n):
            diff[i] = values[i] - values[i - 1]
    q = int(data[pos])
    pos += 1
    for _ in range(q):
        l = int(data[pos])
        r = int(data[pos + 1])
        delta = int(data[pos + 2])
        pos += 3
        diff[l] += delta
        diff[r] -= delta
    running = 0
    for i in range(n):
        running += diff[i]
        values[i] = running
    sys.stdout.write(" ".join(str(value) for value in values) + "\n")


if __name__ == "__main__":
    main()
