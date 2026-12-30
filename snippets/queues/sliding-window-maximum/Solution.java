import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder raw = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            raw.append(line).append(' ');
        }
        String trimmed = raw.toString().trim();
        if (trimmed.isEmpty()) {
            return;
        }
        String[] tokens = trimmed.split("\\s+");
        int pos = 0;
        int n = Integer.parseInt(tokens[pos++]);
        long[] values = new long[n];
        for (int i = 0; i < n; i++) {
            values[i] = Long.parseLong(tokens[pos++]);
        }
        long k = pos < tokens.length ? Long.parseLong(tokens[pos]) : 0;
        StringBuilder out = new StringBuilder();
        if (k > 0 && k <= n) {
            int window = (int) k;
            int[] deque = new int[n];
            int head = 0;
            int tail = 0;
            boolean first = true;
            for (int i = 0; i < n; i++) {
                while (tail > head && i - deque[head] >= window) {
                    head++;
                }
                while (tail > head && values[deque[tail - 1]] <= values[i]) {
                    tail--;
                }
                deque[tail++] = i;
                if (i + 1 >= window) {
                    if (!first) {
                        out.append(' ');
                    }
                    out.append(values[deque[head]]);
                    first = false;
                }
            }
        }
        out.append('\n');
        System.out.print(out);
    }
}
