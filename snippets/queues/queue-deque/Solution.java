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
        int capacity = q + 1;
        long[] data = new long[capacity];
        int head = 0;
        int length = 0;
        StringBuilder out = new StringBuilder();
        for (int step = 0; step < q; step++) {
            String op = tokens[pos++];
            if (op.equals("push_front")) {
                long value = Long.parseLong(tokens[pos++]);
                head = (head + capacity - 1) % capacity;
                data[head] = value;
                length++;
            } else if (op.equals("push_back")) {
                long value = Long.parseLong(tokens[pos++]);
                data[(head + length) % capacity] = value;
                length++;
            } else if (op.equals("pop_front")) {
                if (length == 0) {
                    out.append("empty\n");
                } else {
                    out.append(data[head]).append('\n');
                    head = (head + 1) % capacity;
                    length--;
                }
            } else if (op.equals("pop_back")) {
                if (length == 0) {
                    out.append("empty\n");
                } else {
                    length--;
                    out.append(data[(head + length) % capacity]).append('\n');
                }
            } else if (op.equals("front")) {
                if (length == 0) {
                    out.append("empty\n");
                } else {
                    out.append(data[head]).append('\n');
                }
            } else if (op.equals("back")) {
                if (length == 0) {
                    out.append("empty\n");
                } else {
                    out.append(data[(head + length - 1) % capacity]).append('\n');
                }
            } else if (op.equals("size")) {
                out.append(length).append('\n');
            }
        }
        for (int i = 0; i < length; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(data[(head + i) % capacity]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
