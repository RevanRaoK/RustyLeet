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
        int pos = 0;
        int n = Integer.parseInt(tokens.get(pos++));
        long[] a = new long[n];
        for (int i = 0; i < n; i++) {
            a[i] = Long.parseLong(tokens.get(pos++));
        }
        long[] diff = new long[n + 1];
        if (n > 0) {
            diff[0] = a[0];
            for (int i = 1; i < n; i++) {
                diff[i] = a[i] - a[i - 1];
            }
        }
        int q = Integer.parseInt(tokens.get(pos++));
        for (int k = 0; k < q; k++) {
            int l = Integer.parseInt(tokens.get(pos++));
            int r = Integer.parseInt(tokens.get(pos++));
            long delta = Long.parseLong(tokens.get(pos++));
            diff[l] += delta;
            diff[r] -= delta;
        }
        long running = 0;
        for (int i = 0; i < n; i++) {
            running += diff[i];
            a[i] = running;
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < n; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(a[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
