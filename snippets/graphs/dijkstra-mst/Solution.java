import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.PriorityQueue;

public class Solution {
    private static int[] parent;
    private static int[] size;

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

    private static boolean unite(int a, int b) {
        int ra = find(a);
        int rb = find(b);
        if (ra == rb) {
            return false;
        }
        if (size[ra] < size[rb] || (size[ra] == size[rb] && ra > rb)) {
            int tmp = ra;
            ra = rb;
            rb = tmp;
        }
        parent[rb] = ra;
        size[ra] += size[rb];
        return true;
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
        int source = Integer.parseInt(tokens[2]);
        int[] eu = new int[m];
        int[] ev = new int[m];
        long[] ew = new long[m];
        int[] degree = new int[n];
        int pos = 3;
        for (int e = 0; e < m; e++) {
            int u = Integer.parseInt(tokens[pos]);
            int v = Integer.parseInt(tokens[pos + 1]);
            long w = Long.parseLong(tokens[pos + 2]);
            pos += 3;
            eu[e] = u;
            ev[e] = v;
            ew[e] = w;
            degree[u]++;
            degree[v]++;
        }
        int[][] adjTo = new int[n][];
        long[][] adjW = new long[n][];
        for (int i = 0; i < n; i++) {
            adjTo[i] = new int[degree[i]];
            adjW[i] = new long[degree[i]];
        }
        int[] fill = new int[n];
        for (int e = 0; e < m; e++) {
            int u = eu[e];
            int v = ev[e];
            long w = ew[e];
            adjTo[u][fill[u]] = v;
            adjW[u][fill[u]] = w;
            fill[u]++;
            adjTo[v][fill[v]] = u;
            adjW[v][fill[v]] = w;
            fill[v]++;
        }
        final long INF = Long.MAX_VALUE / 4;
        long[] dist = new long[n];
        Arrays.fill(dist, INF);
        dist[source] = 0;
        PriorityQueue<long[]> heap = new PriorityQueue<>((a, b) -> {
            int cmp = Long.compare(a[0], b[0]);
            return cmp != 0 ? cmp : Long.compare(a[1], b[1]);
        });
        heap.add(new long[] {0, source});
        while (!heap.isEmpty()) {
            long[] top = heap.poll();
            long d = top[0];
            int u = (int) top[1];
            if (d != dist[u]) {
                continue;
            }
            for (int k = 0; k < adjTo[u].length; k++) {
                int v = adjTo[u][k];
                long nd = d + adjW[u][k];
                if (nd < dist[v]) {
                    dist[v] = nd;
                    heap.add(new long[] {nd, v});
                }
            }
        }
        Integer[] order = new Integer[m];
        for (int e = 0; e < m; e++) {
            order[e] = e;
        }
        Arrays.sort(order, (a, b) -> {
            int cmp = Long.compare(ew[a], ew[b]);
            if (cmp != 0) {
                return cmp;
            }
            int au = Math.min(eu[a], ev[a]);
            int av = Math.max(eu[a], ev[a]);
            int bu = Math.min(eu[b], ev[b]);
            int bv = Math.max(eu[b], ev[b]);
            if (au != bu) {
                return Integer.compare(au, bu);
            }
            if (av != bv) {
                return Integer.compare(av, bv);
            }
            return Integer.compare(a, b);
        });
        parent = new int[n];
        size = new int[n];
        for (int i = 0; i < n; i++) {
            parent[i] = i;
            size[i] = 1;
        }
        long mstCost = 0;
        int used = 0;
        for (int idx : order) {
            if (unite(eu[idx], ev[idx])) {
                mstCost += ew[idx];
                used++;
                if (used == n - 1) {
                    break;
                }
            }
        }
        boolean connected = n <= 1 || used == n - 1;
        StringBuilder out = new StringBuilder();
        out.append("dist:");
        for (int i = 0; i < n; i++) {
            out.append(' ').append(dist[i] == INF ? -1 : dist[i]);
        }
        out.append('\n');
        if (connected) {
            out.append("mst: ").append(mstCost).append('\n');
        } else {
            out.append("mst: disconnected\n");
        }
        System.out.print(out);
    }
}
