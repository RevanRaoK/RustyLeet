import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static int[] parent;
    private static int[] size;
    private static int components;

    private static int find(int x) {
        int root = x;
        while (parent[root] != root) {
            root = parent[root];
        }
        while (parent[x] != x) {
            int next = parent[x];
            parent[x] = root;
            x = next;
        }
        return root;
    }

    private static void unite(int a, int b) {
        int ra = find(a);
        int rb = find(b);
        if (ra == rb) {
            return;
        }
        if (size[ra] < size[rb] || (size[ra] == size[rb] && ra > rb)) {
            int tmp = ra;
            ra = rb;
            rb = tmp;
        }
        parent[rb] = ra;
        size[ra] += size[rb];
        components--;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
            new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String[] tokens = input.toString().trim().split("\\s+");
        if (tokens.length == 0 || tokens[0].isEmpty()) {
            return;
        }
        int n = Integer.parseInt(tokens[0]);
        int m = Integer.parseInt(tokens[1]);
        parent = new int[n];
        size = new int[n];
        for (int i = 0; i < n; i++) {
            parent[i] = i;
            size[i] = 1;
        }
        components = n;
        int pos = 2;
        for (int e = 0; e < m; e++) {
            int u = Integer.parseInt(tokens[pos]);
            int v = Integer.parseInt(tokens[pos + 1]);
            pos += 2;
            unite(u, v);
        }
        StringBuilder out = new StringBuilder();
        out.append("components: ").append(components).append('\n');
        out.append("roots:");
        for (int i = 0; i < n; i++) {
            out.append(' ').append(find(i));
        }
        out.append('\n');
        System.out.print(out);
    }
}
