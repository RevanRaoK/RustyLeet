import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static long powerMod(long base, long exp, long mod) {
        if (exp == 0) {
            return 1 % mod;
        }
        long half = powerMod(base, exp / 2, mod);
        long result = (half * half) % mod;
        if (exp % 2 != 0) {
            result = (result * (base % mod)) % mod;
        }
        return result;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String trimmed = input.toString().trim();
        if (trimmed.isEmpty()) {
            return;
        }
        String[] tokens = trimmed.split("\\s+");
        long base = Long.parseLong(tokens[0]);
        long exp = Long.parseLong(tokens[1]);
        long mod = Long.parseLong(tokens[2]);
        if (mod <= 0) {
            mod = 1;
        }
        if (base < 0) {
            base %= mod;
            if (base < 0) {
                base += mod;
            }
        }
        System.out.println(powerMod(base, exp, mod));
    }
}
