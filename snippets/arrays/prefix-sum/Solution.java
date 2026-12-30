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
        long[] prefix = new long[n + 1];
        for (int i = 0; i < n; i++) {
            prefix[i + 1] = prefix[i] + a[i];
        }
        int q = Integer.parseInt(tokens.get(pos++));
        StringBuilder out = new StringBuilder();
        for (int k = 0; k < q; k++) {
            int l = Integer.parseInt(tokens.get(pos++));
            int r = Integer.parseInt(tokens.get(pos++));
            out.append(prefix[r] - prefix[l]).append('\n');
        }
        System.out.print(out);
    }
}
