import java.io.IOException;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static final int[] DR = {0, 1, 0, -1};
    private static final int[] DC = {1, 0, -1, 0};

    private static boolean dfs(int[][] grid, int rows, int cols, int r, int c,
                               boolean[][] visited, int[] pathR, int[] pathC,
                               int[] pathLen) {
        if (r == rows - 1 && c == cols - 1) {
            return true;
        }
        for (int d = 0; d < 4; d++) {
            int nr = r + DR[d];
            int nc = c + DC[d];
            if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
                continue;
            }
            if (grid[nr][nc] != 0 || visited[nr][nc]) {
                continue;
            }
            visited[nr][nc] = true;
            int depth = pathLen[0];
            pathR[depth] = nr;
            pathC[depth] = nc;
            pathLen[0] = depth + 1;
            if (dfs(grid, rows, cols, nr, nc, visited, pathR, pathC, pathLen)) {
                return true;
            }
            pathLen[0] = depth;
            visited[nr][nc] = false;
        }
        return false;
    }

    public static void main(String[] args) throws IOException {
        String text = new String(System.in.readAllBytes(), StandardCharsets.UTF_8).trim();
        if (text.isEmpty()) {
            return;
        }
        String[] tokens = text.split("\\s+");
        int rows = Integer.parseInt(tokens[0]);
        int cols = Integer.parseInt(tokens[1]);
        if (rows <= 0 || cols <= 0) {
            System.out.println("no path");
            return;
        }
        int[][] grid = new int[rows][cols];
        int pos = 2;
        for (int r = 0; r < rows; r++) {
            for (int c = 0; c < cols; c++) {
                grid[r][c] = Integer.parseInt(tokens[pos++]);
            }
        }
        if (grid[0][0] != 0 || grid[rows - 1][cols - 1] != 0) {
            System.out.println("no path");
            return;
        }
        boolean[][] visited = new boolean[rows][cols];
        int cells = rows * cols;
        int[] pathR = new int[cells];
        int[] pathC = new int[cells];
        int[] pathLen = {1};
        visited[0][0] = true;
        pathR[0] = 0;
        pathC[0] = 0;
        if (!dfs(grid, rows, cols, 0, 0, visited, pathR, pathC, pathLen)) {
            System.out.println("no path");
            return;
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < pathLen[0]; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append('(').append(pathR[i]).append(',').append(pathC[i]).append(')');
        }
        out.append('\n');
        System.out.print(out);
    }
}
