import sys

INF = 4_000_000_000_000_000_000


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    cost = [0] + [int(token) for token in data[1:1 + n]]
    dp = [INF] * (n + 1)
    dp[0] = 0
    for i in range(1, n + 1):
        if cost[i] == -1:
            continue
        best = dp[i - 1]
        if i >= 2 and dp[i - 2] < best:
            best = dp[i - 2]
        if best != INF:
            dp[i] = best + cost[i]
    if dp[n] == INF:
        sys.stdout.write("IMPOSSIBLE\n")
    else:
        sys.stdout.write(f"{dp[n]}\n")


if __name__ == "__main__":
    main()
