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
        String line = reader.readLine();
        if (line == null || line.trim().isEmpty()) {
            return;
        }
        String[] tokens = line.trim().split("\\s+");
        long a = Math.abs(Long.parseLong(tokens[0]));
        long b = Math.abs(Long.parseLong(tokens[1]));
        long g = gcd(a, b);
        long l = (g == 0) ? 0 : (a / g) * b;
        System.out.println(g + " " + l);
    }
}
