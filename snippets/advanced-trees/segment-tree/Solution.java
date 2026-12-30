import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    private final int n;
    private final long[] sum;
    private final long[] minimum;

    public Solution(long[] values) {
        this.n = values.length;
        this.sum = new long[4 * n + 4];
        this.minimum = new long[4 * n + 4];
        if (n > 0) {
            build(1, 0, n - 1, values);
        }
    }

    private void build(int node, int l, int r, long[] values) {
        if (l == r) {
            sum[node] = values[l];
            minimum[node] = values[l];
            return;
        }
        int mid = l + (r - l) / 2;
        build(node * 2, l, mid, values);
        build(node * 2 + 1, mid + 1, r, values);
        pull(node);
    }

    private void pull(int node) {
        sum[node] = sum[node * 2] + sum[node * 2 + 1];
        minimum[node] = Math.min(minimum[node * 2], minimum[node * 2 + 1]);
    }

    private void update(int node, int l, int r, int index, long value) {
        if (l == r) {
            sum[node] = value;
            minimum[node] = value;
            return;
        }
        int mid = l + (r - l) / 2;
        if (index <= mid) {
            update(node * 2, l, mid, index, value);
        } else {
            update(node * 2 + 1, mid + 1, r, index, value);
        }
        pull(node);
    }

    private long querySum(int node, int l, int r, int ql, int qr) {
        if (ql <= l && r <= qr) {
            return sum[node];
        }
        int mid = l + (r - l) / 2;
        long result = 0;
        if (ql <= mid) {
            result += querySum(node * 2, l, mid, ql, qr);
        }
        if (qr > mid) {
            result += querySum(node * 2 + 1, mid + 1, r, ql, qr);
        }
        return result;
    }

    private long queryMin(int node, int l, int r, int ql, int qr) {
        if (ql <= l && r <= qr) {
            return minimum[node];
        }
        int mid = l + (r - l) / 2;
        long result = Long.MAX_VALUE;
        if (ql <= mid) {
            result = Math.min(result, queryMin(node * 2, l, mid, ql, qr));
        }
        if (qr > mid) {
            result = Math.min(result, queryMin(node * 2 + 1, mid + 1, r, ql, qr));
        }
        return result;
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
        Solution tree = new Solution(values);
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
                if (tree.n > 0 && a >= 0 && a < tree.n) {
                    tree.update(1, 0, tree.n - 1, a, b);
                }
            } else if (op.equals("S")) {
                long result = tree.n > 0
                        ? tree.querySum(1, 0, tree.n - 1, a, (int) b) : 0L;
                out.append(result).append('\n');
            } else if (op.equals("M")) {
                long result = tree.n > 0
                        ? tree.queryMin(1, 0, tree.n - 1, a, (int) b) : Long.MAX_VALUE;
                out.append(result).append('\n');
            }
        }
        System.out.print(out);
    }
}
