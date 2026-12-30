import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    private long[] values = new long[16];
    private int[] left = new int[16];
    private int[] right = new int[16];
    private int count;
    private int root = -1;

    private void ensureCapacity(int needed) {
        if (needed <= values.length) {
            return;
        }
        int next = values.length * 2;
        while (next < needed) {
            next *= 2;
        }
        long[] nv = new long[next];
        int[] nl = new int[next];
        int[] nr = new int[next];
        System.arraycopy(values, 0, nv, 0, count);
        System.arraycopy(left, 0, nl, 0, count);
        System.arraycopy(right, 0, nr, 0, count);
        values = nv;
        left = nl;
        right = nr;
    }

    private int add(long value) {
        ensureCapacity(count + 1);
        int node = count++;
        values[node] = value;
        left[node] = -1;
        right[node] = -1;
        return node;
    }

    private void insert(long value) {
        if (root < 0) {
            root = add(value);
            return;
        }
        int cur = root;
        while (true) {
            long current = values[cur];
            if (value == current) {
                return;
            }
            if (value < current) {
                if (left[cur] < 0) {
                    int id = add(value);
                    left[cur] = id;
                    return;
                }
                cur = left[cur];
            } else {
                if (right[cur] < 0) {
                    int id = add(value);
                    right[cur] = id;
                    return;
                }
                cur = right[cur];
            }
        }
    }

    private int find(long value) {
        int cur = root;
        while (cur >= 0) {
            if (value == values[cur]) {
                return cur;
            }
            cur = value < values[cur] ? left[cur] : right[cur];
        }
        return -1;
    }

    private void erase(long value) {
        int parent = -1;
        int cur = root;
        while (cur >= 0 && values[cur] != value) {
            parent = cur;
            cur = value < values[cur] ? left[cur] : right[cur];
        }
        if (cur < 0) {
            return;
        }
        if (left[cur] >= 0 && right[cur] >= 0) {
            int succParent = cur;
            int succ = right[cur];
            while (left[succ] >= 0) {
                succParent = succ;
                succ = left[succ];
            }
            values[cur] = values[succ];
            int replacement = right[succ];
            if (succParent == cur) {
                right[succParent] = replacement;
            } else {
                left[succParent] = replacement;
            }
            return;
        }
        int child = left[cur] >= 0 ? left[cur] : right[cur];
        if (parent < 0) {
            root = child;
        } else if (left[parent] == cur) {
            left[parent] = child;
        } else {
            right[parent] = child;
        }
    }

    private String inorder() {
        if (root < 0) {
            return "empty";
        }
        List<Long> out = new ArrayList<>();
        int[] stack = new int[count];
        int top = 0;
        int cur = root;
        while (cur >= 0 || top > 0) {
            while (cur >= 0) {
                stack[top++] = cur;
                cur = left[cur];
            }
            cur = stack[--top];
            out.add(values[cur]);
            cur = right[cur];
        }
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < out.size(); i++) {
            if (i > 0) {
                sb.append(' ');
            }
            sb.append(out.get(i));
        }
        return sb.toString();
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
        Solution tree = new Solution();
        int q = Integer.parseInt(tokens.get(0));
        int idx = 1;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < q; i++) {
            String op = tokens.get(idx++);
            if (op.equals("P")) {
                out.append(tree.inorder()).append('\n');
            } else if (op.equals("S")) {
                long x = Long.parseLong(tokens.get(idx++));
                out.append(tree.find(x) >= 0 ? "yes\n" : "no\n");
            } else if (op.equals("I")) {
                long x = Long.parseLong(tokens.get(idx++));
                tree.insert(x);
            } else if (op.equals("D")) {
                long x = Long.parseLong(tokens.get(idx++));
                tree.erase(x);
            }
        }
        System.out.print(out);
    }
}
