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
        int write = 0;
        for (int i = 0; i < n; i++) {
            if (a[i] != target) {
                a[write] = a[i];
                write++;
            }
        }
        StringBuilder out = new StringBuilder();
        out.append(write).append('\n');
        for (int i = 0; i < write; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(a[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
