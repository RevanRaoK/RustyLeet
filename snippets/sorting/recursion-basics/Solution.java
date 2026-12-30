import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static long gcd(long a, long b) {
        if (b == 0) {
            return a;
        }
        return gcd(b, a % b);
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
        if (tokens.length < 2 || tokens[0].isEmpty()) {
            return;
        }
        long a = Long.parseLong(tokens[0]);
        long b = Long.parseLong(tokens[1]);
        if (a < 0 || b < 0) {
            System.exit(1);
        }
        System.out.println(gcd(a, b));
    }
}
