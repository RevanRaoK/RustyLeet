import sys

INF = 4_000_000_000_000_000_000


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    cost = [
        [int(data[1 + i * n + j]) for j in range(n)]
        for i in range(n)
    ]
    total = 1 << n
    dp = [INF] * total
    dp[0] = 0
    for mask in range(total):
        if dp[mask] == INF:
            continue
        slot = mask.bit_count()
        if slot >= n:
            continue
        for job in range(n):
            if mask & (1 << job):
                continue
            c = cost[job][slot]
            if c < 0:
                continue
            nxt = mask | (1 << job)
            candidate = dp[mask] + c
            if candidate < dp[nxt]:
                dp[nxt] = candidate
    answer = dp[total - 1]
    if answer == INF:
        sys.stdout.write("IMPOSSIBLE\n")
    else:
        sys.stdout.write(f"{answer}\n")


if __name__ == "__main__":
    main()
