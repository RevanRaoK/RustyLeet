import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static final long INF = 4_000_000_000_000_000_000L;

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String[] tokens = input.toString().trim().split("\\s+");
        if (tokens.length < 2 || tokens[0].isEmpty()) {
            return;
        }
        int rows = Integer.parseInt(tokens[0]);
        int cols = Integer.parseInt(tokens[1]);
        if (rows == 0 || cols == 0) {
            System.out.print("IMPOSSIBLE\n");
            return;
        }
        long[][] grid = new long[rows][cols];
        int index = 2;
        for (int i = 0; i < rows; i++) {
            for (int j = 0; j < cols; j++) {
                grid[i][j] = Long.parseLong(tokens[index++]);
            }
        }
        long[][] dp = new long[rows][cols];
        for (int i = 0; i < rows; i++) {
            for (int j = 0; j < cols; j++) {
                dp[i][j] = INF;
            }
        }
        for (int i = 0; i < rows; i++) {
            for (int j = 0; j < cols; j++) {
                if (grid[i][j] == -1) {
                    continue;
                }
                if (i == 0 && j == 0) {
                    dp[i][j] = grid[i][j];
                    continue;
                }
                long best = INF;
                if (i > 0) {
                    best = dp[i - 1][j];
                }
                if (j > 0 && dp[i][j - 1] < best) {
                    best = dp[i][j - 1];
                }
                if (best != INF) {
                    dp[i][j] = best + grid[i][j];
                }
            }
        }
        if (dp[rows - 1][cols - 1] == INF) {
            System.out.print("IMPOSSIBLE\n");
        } else {
            System.out.print(dp[rows - 1][cols - 1] + "\n");
        }
    }
}
