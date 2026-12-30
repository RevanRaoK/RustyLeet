import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    values = [int(token) for token in data[1:1 + n]]
    k = int(data[1 + n])
    if k <= 0 or k > n:
        sys.stdout.write("none\n")
        return
    current = 0
    for i in range(k):
        current += values[i]
    best = current
    for right in range(k, n):
        current += values[right] - values[right - k]
        if current > best:
            best = current
    sys.stdout.write(f"{best}\n")


if __name__ == "__main__":
    main()
