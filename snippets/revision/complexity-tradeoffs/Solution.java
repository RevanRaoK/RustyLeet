import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class Solution {
    private static long[] memo;

    private static long fib(int n) {
        if (n <= 1) {
            return n;
        }
        if (memo[n] != -1) {
            return memo[n];
        }
        long value = fib(n - 1) + fib(n - 2);
        memo[n] = value;
        return value;
    }

    public static void main(String[] args) throws IOException {
        String text = new String(System.in.readAllBytes(), StandardCharsets.UTF_8).trim();
        if (text.isEmpty()) {
            return;
        }
        int n = Integer.parseInt(text.split("\\s+")[0]);
        memo = new long[Math.max(n + 1, 2)];
        Arrays.fill(memo, -1);
        System.out.println(fib(n));
    }
}
