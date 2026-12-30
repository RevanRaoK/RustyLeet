import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static long floorLog2(long n) {
        long lg = 0;
        while (n > 1) {
            n >>= 1;
            lg++;
        }
        return lg;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        String line = reader.readLine();
        if (line == null || line.trim().isEmpty()) {
            return;
        }
        String[] tokens = line.trim().split("\\s+");
        long n = Long.parseLong(tokens[0]);
        long lg = floorLog2(n);
        System.out.println(lg + " " + n + " " + (n * lg) + " " + (n * n));
    }
}
