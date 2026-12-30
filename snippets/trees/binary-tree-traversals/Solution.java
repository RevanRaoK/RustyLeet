import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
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

    private static void preorder(long[] values, int[] left, int[] right, int node, StringBuilder out) {
        if (node < 0) {
            return;
        }
        appendValue(out, values[node]);
        preorder(values, left, right, left[node], out);
        preorder(values, left, right, right[node], out);
    }

    private static void inorder(long[] values, int[] left, int[] right, int node, StringBuilder out) {
        if (node < 0) {
            return;
        }
        inorder(values, left, right, left[node], out);
        appendValue(out, values[node]);
        inorder(values, left, right, right[node], out);
    }

    private static void postorder(long[] values, int[] left, int[] right, int node, StringBuilder out) {
        if (node < 0) {
            return;
        }
        postorder(values, left, right, left[node], out);
        postorder(values, left, right, right[node], out);
        appendValue(out, values[node]);
    }

    private static void appendValue(StringBuilder out, long value) {
        if (out.length() > 0) {
            out.append(' ');
        }
        out.append(value);
    }

    public static void main(String[] args) throws IOException {
        List<String> tokens = readTokens();
        if (tokens.isEmpty()) {
            return;
        }
        int slots = Integer.parseInt(tokens.get(0));
        long[] values = new long[slots];
        int[] left = new int[slots];
        int[] right = new int[slots];
        for (int i = 0; i < slots; i++) {
            left[i] = -1;
            right[i] = -1;
        }
        int[] slotOf = new int[slots];
        for (int i = 0; i < slots; i++) {
            slotOf[i] = -1;
        }
        int root = -1;
        int count = 0;
        for (int i = 0; i < slots; i++) {
            String token = tokens.get(i + 1);
            if (token.equals("null")) {
                continue;
            }
            if (i > 0 && slotOf[(i - 1) / 2] == -1) {
                continue;
            }
            int node = count++;
            values[node] = Long.parseLong(token);
            slotOf[i] = node;
            if (i == 0) {
                root = node;
            } else {
                int parent = slotOf[(i - 1) / 2];
                if (i % 2 == 1) {
                    left[parent] = node;
                } else {
                    right[parent] = node;
                }
            }
        }
        StringBuilder pre = new StringBuilder();
        StringBuilder in = new StringBuilder();
        StringBuilder post = new StringBuilder();
        StringBuilder level = new StringBuilder();
        if (root >= 0) {
            preorder(values, left, right, root, pre);
            inorder(values, left, right, root, in);
            postorder(values, left, right, root, post);
            int[] queue = new int[count];
            int head = 0;
            int tail = 0;
            queue[tail++] = root;
            while (head < tail) {
                int cur = queue[head++];
                appendValue(level, values[cur]);
                if (left[cur] >= 0) {
                    queue[tail++] = left[cur];
                }
                if (right[cur] >= 0) {
                    queue[tail++] = right[cur];
                }
            }
        }
        System.out.print(pre + "\n" + in + "\n" + post + "\n" + level + "\n");
    }
}
