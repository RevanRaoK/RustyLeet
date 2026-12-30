import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static long solve(long n) {
        if (n <= 1) {
            return 0;
        }
        long left = n / 2;
        long right = n - left;
        return solve(left) + solve(right) + n;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        String line = reader.readLine();
        if (line == null || line.trim().isEmpty()) {
            return;
        }
        long n = Long.parseLong(line.trim().split("\\s+")[0]);
        if (n < 0) {
            n = 0;
        }
        System.out.println(solve(n));
    }
}
