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
        if (tokens.length == 0 || tokens[0].isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens[0]);
        long[][] cost = new long[n][n];
        int pos = 1;
        for (int i = 0; i < n; i++) {
            for (int j = 0; j < n; j++) {
                cost[i][j] = Long.parseLong(tokens[pos++]);
            }
        }
        int total = 1 << n;
        long[] dp = new long[total];
        for (int mask = 0; mask < total; mask++) {
            dp[mask] = INF;
        }
        dp[0] = 0;
        for (int mask = 0; mask < total; mask++) {
            if (dp[mask] == INF) {
                continue;
            }
            int slot = Integer.bitCount(mask);
            if (slot >= n) {
                continue;
            }
            for (int job = 0; job < n; job++) {
                if ((mask & (1 << job)) != 0) {
                    continue;
                }
                long c = cost[job][slot];
                if (c < 0) {
                    continue;
                }
                int next = mask | (1 << job);
                long candidate = dp[mask] + c;
                if (candidate < dp[next]) {
                    dp[next] = candidate;
                }
            }
        }
        if (dp[total - 1] == INF) {
            System.out.print("IMPOSSIBLE\n");
        } else {
            System.out.print(dp[total - 1] + "\n");
        }
    }
}
