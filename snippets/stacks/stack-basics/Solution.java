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
        int q = Integer.parseInt(tokens[pos++]);
        long[] stack = new long[Math.max(1, q)];
        int size = 0;
        StringBuilder out = new StringBuilder();
        for (int step = 0; step < q; step++) {
            String op = tokens[pos++];
            if (op.equals("push")) {
                stack[size++] = Long.parseLong(tokens[pos++]);
            } else if (op.equals("pop")) {
                if (size == 0) {
                    out.append("empty\n");
                } else {
                    out.append(stack[--size]).append('\n');
                }
            } else if (op.equals("top")) {
                if (size == 0) {
                    out.append("empty\n");
                } else {
                    out.append(stack[size - 1]).append('\n');
                }
            } else if (op.equals("size")) {
                out.append(size).append('\n');
            }
        }
        for (int i = 0; i < size; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(stack[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
