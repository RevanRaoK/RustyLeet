import sys


def search(grid: list[list[int]], rows: int, cols: int, r: int, c: int,
           visited: list[list[bool]], path: list[tuple[int, int]]) -> bool:
    if r == rows - 1 and c == cols - 1:
        return True
    for dr, dc in ((0, 1), (1, 0), (0, -1), (-1, 0)):
        nr = r + dr
        nc = c + dc
        if nr < 0 or nr >= rows or nc < 0 or nc >= cols:
            continue
        if grid[nr][nc] != 0 or visited[nr][nc]:
            continue
        visited[nr][nc] = True
        path.append((nr, nc))
        if search(grid, rows, cols, nr, nc, visited, path):
            return True
        path.pop()
        visited[nr][nc] = False
    return False


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if len(data) < 2:
        return
    rows = int(data[0])
    cols = int(data[1])
    if rows <= 0 or cols <= 0:
        sys.stdout.write("no path\n")
        return
    grid = [[int(data[2 + r * cols + c]) for c in range(cols)] for r in range(rows)]
    if grid[0][0] != 0 or grid[rows - 1][cols - 1] != 0:
        sys.stdout.write("no path\n")
        return
    visited = [[False] * cols for _ in range(rows)]
    visited[0][0] = True
    path: list[tuple[int, int]] = [(0, 0)]
    if not search(grid, rows, cols, 0, 0, visited, path):
        sys.stdout.write("no path\n")
        return
    sys.stdout.write(" ".join(f"({r},{c})" for r, c in path) + "\n")


if __name__ == "__main__":
    main()
