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
        final long[] starts = new long[n];
        final long[] ends = new long[n];
        Integer[] order = new Integer[n];
        int pos = 1;
        for (int i = 0; i < n; i++) {
            starts[i] = Long.parseLong(tokens[pos]);
            ends[i] = Long.parseLong(tokens[pos + 1]);
            pos += 2;
            order[i] = i;
        }
        Arrays.sort(order, (a, b) -> {
            int cmp = Long.compare(ends[a], ends[b]);
            if (cmp != 0) {
                return cmp;
            }
            cmp = Long.compare(starts[a], starts[b]);
            return cmp != 0 ? cmp : Integer.compare(a, b);
        });
        int[] chosen = new int[n];
        int count = 0;
        boolean hasLast = false;
        long lastEnd = 0;
        for (int i = 0; i < n; i++) {
            int idx = order[i];
            if (!hasLast || starts[idx] >= lastEnd) {
                chosen[count++] = idx;
                lastEnd = ends[idx];
                hasLast = true;
            }
        }
        StringBuilder out = new StringBuilder();
        out.append(count).append('\n');
        for (int i = 0; i < count; i++) {
            int idx = chosen[i];
            out.append(starts[idx]).append(' ').append(ends[idx]).append('\n');
        }
        System.out.print(out);
    }
}
