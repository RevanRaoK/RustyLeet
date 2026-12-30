import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    private static final class Stats {
        long total;
        long count;
        int height = -1;
        int diameter;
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

    private static Stats dfs(long[] values, int[] left, int[] right, int node) {
        Stats result = new Stats();
        if (node < 0) {
            return result;
        }
        Stats lstat = dfs(values, left, right, left[node]);
        Stats rstat = dfs(values, left, right, right[node]);
        result.total = values[node] + lstat.total + rstat.total;
        result.count = 1 + lstat.count + rstat.count;
        int larm = lstat.count > 0 ? lstat.height + 1 : 0;
        int rarm = rstat.count > 0 ? rstat.height + 1 : 0;
        result.height = Math.max(larm, rarm);
        result.diameter = Math.max(Math.max(lstat.diameter, rstat.diameter), larm + rarm);
        return result;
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
        Stats stats = new Stats();
        if (root >= 0) {
            stats = dfs(values, left, right, root);
        }
        int depth = stats.count > 0 ? stats.height + 1 : 0;
        System.out.print("max_depth=" + depth + " nodes=" + stats.count
                + " sum=" + stats.total + " diameter=" + stats.diameter + "\n");
    }
}
