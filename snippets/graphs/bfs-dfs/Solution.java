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
        int source = Integer.parseInt(tokens[2]);
        int[] from = new int[m];
        int[] to = new int[m];
        int[] degree = new int[n];
        int pos = 3;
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
        int[] bfsOrder = new int[n];
        int[] queue = new int[n];
        int[] dist = new int[n];
        boolean[] bfsSeen = new boolean[n];
        for (int i = 0; i < n; i++) {
            dist[i] = -1;
        }
        int bfsCount = 0;
        int qHead = 0;
        int qTail = 0;
        queue[qTail++] = source;
        bfsSeen[source] = true;
        dist[source] = 0;
        while (qHead < qTail) {
            int u = queue[qHead++];
            bfsOrder[bfsCount++] = u;
            for (int v : adj[u]) {
                if (!bfsSeen[v]) {
                    bfsSeen[v] = true;
                    dist[v] = dist[u] + 1;
                    queue[qTail++] = v;
                }
            }
        }
        int[] dfsOrder = new int[n];
        int[] stack = new int[n];
        int[] nextIdx = new int[n];
        boolean[] dfsSeen = new boolean[n];
        int dfsCount = 0;
        int stackSize = 0;
        stack[stackSize++] = source;
        dfsSeen[source] = true;
        dfsOrder[dfsCount++] = source;
        while (stackSize > 0) {
            int u = stack[stackSize - 1];
            int[] row = adj[u];
            while (nextIdx[u] < row.length && dfsSeen[row[nextIdx[u]]]) {
                nextIdx[u]++;
            }
            if (nextIdx[u] < row.length) {
                int v = row[nextIdx[u]++];
                dfsSeen[v] = true;
                stack[stackSize++] = v;
                dfsOrder[dfsCount++] = v;
            } else {
                stackSize--;
            }
        }
        StringBuilder out = new StringBuilder();
        out.append("bfs:");
        for (int i = 0; i < bfsCount; i++) {
            out.append(' ').append(bfsOrder[i]);
        }
        out.append('\n');
        out.append("dfs:");
        for (int i = 0; i < dfsCount; i++) {
            out.append(' ').append(dfsOrder[i]);
        }
        out.append('\n');
        out.append("dist:");
        for (int i = 0; i < n; i++) {
            out.append(' ').append(dist[i]);
        }
        out.append('\n');
        System.out.print(out);
    }
}
