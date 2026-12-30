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
            int cmp = Long.compare(starts[a], starts[b]);
            if (cmp != 0) {
                return cmp;
            }
            cmp = Long.compare(ends[a], ends[b]);
            return cmp != 0 ? cmp : Integer.compare(a, b);
        });
        long[] mergedStarts = new long[n];
        long[] mergedEnds = new long[n];
        int count = 0;
        for (int i = 0; i < n; i++) {
            int idx = order[i];
            if (count > 0 && starts[idx] <= mergedEnds[count - 1]) {
                if (ends[idx] > mergedEnds[count - 1]) {
                    mergedEnds[count - 1] = ends[idx];
                }
            } else {
                mergedStarts[count] = starts[idx];
                mergedEnds[count] = ends[idx];
                count++;
            }
        }
        StringBuilder out = new StringBuilder();
        out.append(count).append('\n');
        for (int i = 0; i < count; i++) {
            out.append(mergedStarts[i]).append(' ').append(mergedEnds[i]).append('\n');
        }
        System.out.print(out);
    }
}
