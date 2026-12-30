import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
            new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String[] tokens = input.toString().trim().split("\\s+");
        if (tokens.length == 0 || tokens[0].isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens[0]);
        long[] durations = new long[n];
        for (int i = 0; i < n; i++) {
            durations[i] = Long.parseLong(tokens[i + 1]);
        }
        Integer[] order = new Integer[n];
        for (int i = 0; i < n; i++) {
            order[i] = i;
        }
        Arrays.sort(order, (a, b) -> {
            int cmp = Long.compare(durations[a], durations[b]);
            return cmp != 0 ? cmp : Integer.compare(a, b);
        });
        long total = 0;
        long elapsed = 0;
        for (int i = 0; i < n; i++) {
            elapsed += durations[order[i]];
            total += elapsed;
        }
        StringBuilder out = new StringBuilder();
        out.append(total).append('\n');
        for (int i = 0; i < n; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(order[i] + 1);
        }
        out.append('\n');
        System.out.print(out);
    }
}
