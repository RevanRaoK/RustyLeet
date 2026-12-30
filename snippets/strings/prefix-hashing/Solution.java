import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

public class Solution {
    private static final long MOD1 = 1000000007L;
    private static final long MOD2 = 1000000009L;
    private static final long BASE = 131L;

    private static long subHash(long[] h, long[] p, int l, int r, long mod) {
        long value = (h[r] - (h[l] * p[r - l]) % mod) % mod;
        if (value < 0) {
            value += mod;
        }
        return value;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        List<String> tokens = new ArrayList<>();
        String line;
        while ((line = reader.readLine()) != null) {
            for (String token : line.trim().split("\\s+")) {
                if (!token.isEmpty()) {
                    tokens.add(token);
                }
            }
        }
        if (tokens.isEmpty()) {
            return;
        }
        int pos = 0;
        int n = Integer.parseInt(tokens.get(pos++));
        String s = n > 0 ? tokens.get(pos++) : "";
        long[] h1 = new long[n + 1];
        long[] h2 = new long[n + 1];
        long[] p1 = new long[n + 1];
        long[] p2 = new long[n + 1];
        p1[0] = 1;
        p2[0] = 1;
        for (int i = 0; i < n; i++) {
            long code = s.charAt(i) - 'a' + 1;
            h1[i + 1] = (h1[i] * BASE + code) % MOD1;
            h2[i + 1] = (h2[i] * BASE + code) % MOD2;
            p1[i + 1] = (p1[i] * BASE) % MOD1;
            p2[i + 1] = (p2[i] * BASE) % MOD2;
        }
        int q = Integer.parseInt(tokens.get(pos++));
        StringBuilder out = new StringBuilder();
        for (int k = 0; k < q; k++) {
            int l1 = Integer.parseInt(tokens.get(pos++));
            int r1 = Integer.parseInt(tokens.get(pos++));
            int l2 = Integer.parseInt(tokens.get(pos++));
            int r2 = Integer.parseInt(tokens.get(pos++));
            int len1 = r1 - l1;
            int len2 = r2 - l2;
            if (len1 != len2) {
                out.append("0\n");
                continue;
            }
            long a1 = subHash(h1, p1, l1, r1, MOD1);
            long b1 = subHash(h1, p1, l2, r2, MOD1);
            long a2 = subHash(h2, p2, l1, r1, MOD2);
            long b2 = subHash(h2, p2, l2, r2, MOD2);
            boolean equal = a1 == b1 && a2 == b2;
            if (equal) {
                for (int t = 0; t < len1; t++) {
                    if (s.charAt(l1 + t) != s.charAt(l2 + t)) {
                        equal = false;
                        break;
                    }
                }
            }
            out.append(equal ? "1\n" : "0\n");
        }
        System.out.print(out);
    }
}
