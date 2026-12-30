import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.PriorityQueue;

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
        int[] outdegree = new int[n];
        int[] indegree = new int[n];
        int pos = 2;
        for (int e = 0; e < m; e++) {
            int u = Integer.parseInt(tokens[pos]);
            int v = Integer.parseInt(tokens[pos + 1]);
            pos += 2;
            from[e] = u;
            to[e] = v;
            outdegree[u]++;
            indegree[v]++;
        }
        int[][] adj = new int[n][];
        for (int i = 0; i < n; i++) {
            adj[i] = new int[outdegree[i]];
        }
        int[] fill = new int[n];
        for (int e = 0; e < m; e++) {
            int u = from[e];
            int v = to[e];
            adj[u][fill[u]++] = v;
        }
        for (int i = 0; i < n; i++) {
            Arrays.sort(adj[i]);
        }
        PriorityQueue<Integer> ready = new PriorityQueue<>();
        for (int i = 0; i < n; i++) {
            if (indegree[i] == 0) {
                ready.add(i);
            }
        }
        int[] order = new int[n];
        int count = 0;
        while (!ready.isEmpty()) {
            int u = ready.poll();
            order[count++] = u;
            for (int v : adj[u]) {
                indegree[v]--;
                if (indegree[v] == 0) {
                    ready.add(v);
                }
            }
        }
        if (count != n) {
            System.out.println("cycle");
            return;
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < count; i++) {
            if (i > 0) {
                out.append(' ');
            }
            out.append(order[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
