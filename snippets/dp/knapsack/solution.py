import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if len(data) < 2:
        return
    n = int(data[0])
    capacity = int(data[1])
    dp = [0] * (capacity + 1)
    pos = 2
    for _ in range(n):
        weight = int(data[pos])
        value = int(data[pos + 1])
        pos += 2
        if weight < 0 or weight > capacity:
            continue
        for c in range(capacity, weight - 1, -1):
            candidate = dp[c - weight] + value
            if candidate > dp[c]:
                dp[c] = candidate
    sys.stdout.write(f"{dp[capacity]}\n")


if __name__ == "__main__":
    main()
