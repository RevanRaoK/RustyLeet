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

    public static void main(String[] args) throws IOException {
        List<String> tokens = readTokens();
        if (tokens.isEmpty()) {
            return;
        }
        int slots = Integer.parseInt(tokens.get(0));
        long[] values = new long[slots];
        int[] left = new int[slots];
        int[] right = new int[slots];
        int[] slotOf = new int[slots];
        for (int i = 0; i < slots; i++) {
            left[i] = -1;
            right[i] = -1;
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
        List<List<Long>> levels = new ArrayList<>();
        if (root >= 0) {
            int[] queue = new int[count];
            int head = 0;
            int tail = 0;
            queue[tail++] = root;
            while (head < tail) {
                int width = tail - head;
                List<Long> level = new ArrayList<>();
                for (int k = 0; k < width; k++) {
                    int cur = queue[head++];
                    level.add(values[cur]);
                    if (left[cur] >= 0) {
                        queue[tail++] = left[cur];
                    }
                    if (right[cur] >= 0) {
                        queue[tail++] = right[cur];
                    }
                }
                levels.add(level);
            }
        }
        StringBuilder out = new StringBuilder();
        out.append("levels=").append(levels.size()).append('\n');
        for (int d = 0; d < levels.size(); d++) {
            out.append("level ").append(d).append(':');
            for (long value : levels.get(d)) {
                out.append(' ').append(value);
            }
            out.append('\n');
        }
        System.out.print(out);
    }
}
