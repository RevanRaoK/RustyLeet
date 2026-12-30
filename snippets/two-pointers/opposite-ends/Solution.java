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
        long target = Long.parseLong(tokens.get(n + 1));
        int l = 0;
        int r = n;
        while (l + 1 < r) {
            int right = r - 1;
            long sum = a[l] + a[right];
            if (sum == target) {
                System.out.println(l + " " + right);
                return;
            }
            if (sum < target) {
                l++;
            } else {
                r--;
            }
        }
        System.out.println(-1);
    }
}
