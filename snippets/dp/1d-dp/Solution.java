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
        long[] cost = new long[n + 1];
        for (int i = 1; i <= n; i++) {
            cost[i] = Long.parseLong(tokens[i]);
        }
        long[] dp = new long[n + 1];
        for (int i = 0; i <= n; i++) {
            dp[i] = INF;
        }
        dp[0] = 0;
        for (int i = 1; i <= n; i++) {
            if (cost[i] == -1) {
                continue;
            }
            long best = dp[i - 1];
            if (i >= 2 && dp[i - 2] < best) {
                best = dp[i - 2];
            }
            if (best != INF) {
                dp[i] = best + cost[i];
            }
        }
        if (dp[n] == INF) {
            System.out.print("IMPOSSIBLE\n");
        } else {
            System.out.print(dp[n] + "\n");
        }
    }
}
