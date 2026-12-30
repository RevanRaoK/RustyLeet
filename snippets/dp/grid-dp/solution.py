import sys

INF = 4_000_000_000_000_000_000


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if len(data) < 2:
        return
    rows = int(data[0])
    cols = int(data[1])
    if rows == 0 or cols == 0:
        sys.stdout.write("IMPOSSIBLE\n")
        return
    tokens = data[2:2 + rows * cols]
    grid = [[int(tokens[i * cols + j]) for j in range(cols)] for i in range(rows)]
    dp = [[INF] * cols for _ in range(rows)]
    for i in range(rows):
        for j in range(cols):
            if grid[i][j] == -1:
                continue
            if i == 0 and j == 0:
                dp[i][j] = grid[i][j]
                continue
            best = INF
            if i > 0:
                best = dp[i - 1][j]
            if j > 0 and dp[i][j - 1] < best:
                best = dp[i][j - 1]
            if best != INF:
                dp[i][j] = best + grid[i][j]
    if dp[rows - 1][cols - 1] == INF:
        sys.stdout.write("IMPOSSIBLE\n")
    else:
        sys.stdout.write(f"{dp[rows - 1][cols - 1]}\n")


if __name__ == "__main__":
    main()
