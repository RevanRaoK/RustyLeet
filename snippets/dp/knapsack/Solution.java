import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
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
        int n = Integer.parseInt(tokens[0]);
        int capacity = Integer.parseInt(tokens[1]);
        long[] dp = new long[capacity + 1];
        int pos = 2;
        for (int i = 0; i < n; i++) {
            long weight = Long.parseLong(tokens[pos++]);
            long value = Long.parseLong(tokens[pos++]);
            if (weight < 0 || weight > capacity) {
                continue;
            }
            int w = (int) weight;
            for (int c = capacity; c >= w; c--) {
                long candidate = dp[c - w] + value;
                if (candidate > dp[c]) {
                    dp[c] = candidate;
                }
            }
        }
        System.out.print(dp[capacity] + "\n");
    }
}
