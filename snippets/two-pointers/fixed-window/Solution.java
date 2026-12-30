import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        List<String> tokens = new ArrayList<>();
        String line;
        while ((line = reader.readLine()) != null) {
            for (String token : line.trim().split("\\s+")) {
                if (!token.isEmpty()) {
                    tokens.add(token);
                }
            }
        }
        if (tokens.isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens.get(0));
        long[] a = new long[n];
        for (int i = 0; i < n; i++) {
            a[i] = Long.parseLong(tokens.get(i + 1));
        }
        long k = Long.parseLong(tokens.get(n + 1));
        if (k <= 0 || k > n) {
            System.out.println("none");
            return;
        }
        int width = (int) k;
        long current = 0;
        for (int i = 0; i < width; i++) {
            current += a[i];
        }
        long best = current;
        for (int right = width; right < n; right++) {
            current += a[right] - a[right - width];
            if (current > best) {
                best = current;
            }
        }
        System.out.println(best);
    }
}
