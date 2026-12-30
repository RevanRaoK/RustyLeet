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
        long limit = Long.parseLong(tokens.get(n + 1));
        int left = 0;
        long total = 0;
        int bestLen = 0;
        int bestLeft = 0;
        for (int right = 0; right < n; right++) {
            total += a[right];
            while (total > limit && left <= right) {
                total -= a[left];
                left++;
            }
            int length = (left <= right) ? right - left + 1 : 0;
            if (length > bestLen) {
                bestLen = length;
                bestLeft = left;
            }
        }
        System.out.println(bestLen + " " + bestLeft);
    }
}
