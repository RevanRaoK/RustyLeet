import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

public class Solution {
    private int[][] next = new int[16][];
    private boolean[] terminal = new boolean[16];
    private int[] subtree = new int[16];
    private int count = 1;

    public Solution() {
        next[0] = new int[26];
        Arrays.fill(next[0], -1);
    }

    private void ensureCapacity(int needed) {
        if (needed <= next.length) {
            return;
        }
        int capacity = next.length * 2;
        while (capacity < needed) {
            capacity *= 2;
        }
        next = Arrays.copyOf(next, capacity);
        terminal = Arrays.copyOf(terminal, capacity);
        subtree = Arrays.copyOf(subtree, capacity);
    }

    private int addNode() {
        ensureCapacity(count + 1);
        int node = count++;
        next[node] = new int[26];
        Arrays.fill(next[node], -1);
        terminal[node] = false;
        subtree[node] = 0;
        return node;
    }

    private void insert(String word) {
        int[] path = new int[word.length() + 1];
        int cur = 0;
        path[0] = 0;
        for (int i = 0; i < word.length(); i++) {
            int c = word.charAt(i) - 'a';
            if (next[cur][c] < 0) {
                next[cur][c] = addNode();
            }
            cur = next[cur][c];
            path[i + 1] = cur;
        }
        if (terminal[cur]) {
            return;
        }
        terminal[cur] = true;
        for (int i = 0; i <= word.length(); i++) {
            subtree[path[i]]++;
        }
    }

    private boolean contains(String word) {
        int cur = 0;
        for (int i = 0; i < word.length(); i++) {
            int c = word.charAt(i) - 'a';
            int nxt = next[cur][c];
            if (nxt < 0) {
                return false;
            }
            cur = nxt;
        }
        return terminal[cur];
    }

    private int countPrefix(String prefix) {
        int cur = 0;
        for (int i = 0; i < prefix.length(); i++) {
            int c = prefix.charAt(i) - 'a';
            int nxt = next[cur][c];
            if (nxt < 0) {
                return 0;
            }
            cur = nxt;
        }
        return subtree[cur];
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
        Solution trie = new Solution();
        int q = Integer.parseInt(tokens.get(0));
        int idx = 1;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < q; i++) {
            String op = tokens.get(idx++);
            String word = tokens.get(idx++);
            if (op.equals("I")) {
                trie.insert(word);
            } else if (op.equals("Q")) {
                out.append(trie.contains(word) ? "yes\n" : "no\n");
            } else if (op.equals("C")) {
                out.append(trie.countPrefix(word)).append('\n');
            }
        }
        System.out.print(out);
    }
}
