import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

public class Solution {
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
        int[] from = new int[m];
        int[] to = new int[m];
        int[] degree = new int[n];
        int pos = 2;
        for (int e = 0; e < m; e++) {
            int u = Integer.parseInt(tokens[pos]);
            int v = Integer.parseInt(tokens[pos + 1]);
            pos += 2;
            from[e] = u;
            to[e] = v;
            degree[u]++;
            degree[v]++;
        }
        int[][] adj = new int[n][];
        for (int i = 0; i < n; i++) {
            adj[i] = new int[degree[i]];
        }
        int[] fill = new int[n];
        for (int e = 0; e < m; e++) {
            int u = from[e];
            int v = to[e];
            adj[u][fill[u]++] = v;
            adj[v][fill[v]++] = u;
        }
        for (int i = 0; i < n; i++) {
            Arrays.sort(adj[i]);
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < n; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(degree[i]);
        }
        out.append('\n');
        for (int i = 0; i < n; i++) {
            out.append(i).append(':');
            for (int neighbor : adj[i]) {
                out.append(' ').append(neighbor);
            }
            out.append('\n');
        }
        System.out.print(out);
    }
}
