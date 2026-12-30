import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    private final int n;
    private final long[] bit;

    public Solution(long[] values) {
        this.n = values.length;
        this.bit = new long[n + 1];
        for (int i = 1; i <= n; i++) {
            bit[i] += values[i - 1];
            int parent = i + (i & -i);
            if (parent <= n) {
                bit[parent] += bit[i];
            }
        }
    }

    private void add(int index, long delta) {
        for (int i = index + 1; i <= n; i += i & -i) {
            bit[i] += delta;
        }
    }

    private long prefixSum(int count) {
        long result = 0;
        for (int i = count; i > 0; i -= i & -i) {
            result += bit[i];
        }
        return result;
    }

    private long rangeSum(int left, int right) {
        return prefixSum(right + 1) - prefixSum(left);
    }

    private static List<String> readTokens() throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        List<String> tokens = new ArrayList<>();
        String line;
        while ((line = reader.readLine()) != null) {
            for (String part : line.trim().split("\\s+")) {
                if (!part.isEmpty()) {
                    tokens.add(part);
                }
            }
        }
        return tokens;
    }

    public static void main(String[] args) throws IOException {
        List<String> tokens = readTokens();
        if (tokens.isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens.get(0));
        long[] values = new long[n];
        for (int i = 0; i < n; i++) {
            values[i] = Long.parseLong(tokens.get(1 + i));
        }
        Solution fenwick = new Solution(values);
        int idx = 1 + n;
        if (idx >= tokens.size()) {
            return;
        }
        int q = Integer.parseInt(tokens.get(idx++));
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < q; i++) {
            String op = tokens.get(idx++);
            int a = Integer.parseInt(tokens.get(idx++));
            long b = Long.parseLong(tokens.get(idx++));
            if (op.equals("U")) {
                fenwick.add(a, b);
            } else if (op.equals("S")) {
                out.append(fenwick.rangeSum(a, (int) b)).append('\n');
            }
        }
        System.out.print(out);
    }
}
