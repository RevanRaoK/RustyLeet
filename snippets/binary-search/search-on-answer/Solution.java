import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static boolean canShip(long[] weights, long days, long capacity) {
        long usedDays = 1;
        long load = 0;
        for (int i = 0; i < weights.length; i++) {
            if (load + weights[i] > capacity) {
                usedDays++;
                load = weights[i];
            } else {
                load += weights[i];
            }
        }
        return usedDays <= days;
    }

    private static long minCapacity(long[] weights, long days) {
        if (weights.length == 0) {
            return 0;
        }
        long lo = weights[0];
        long hi = 0;
        for (int i = 0; i < weights.length; i++) {
            if (weights[i] > lo) {
                lo = weights[i];
            }
            hi += weights[i];
        }
        while (lo < hi) {
            long mid = lo + (hi - lo) / 2;
            if (canShip(weights, days, mid)) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        return lo;
    }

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
        long days = Long.parseLong(tokens[1]);
        long[] weights = new long[n];
        for (int i = 0; i < n; i++) {
            weights[i] = Long.parseLong(tokens[i + 2]);
        }
        System.out.println(minCapacity(weights, days));
    }
}
