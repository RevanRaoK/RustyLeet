import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder input = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            input.append(line).append(' ');
        }
        String trimmed = input.toString().trim();
        if (trimmed.isEmpty()) {
            return;
        }
        String[] tokens = trimmed.split("\\s+");
        int n = Integer.parseInt(tokens[0]);
        long xorTotal = 0;
        long bitTotal = 0;
        for (int i = 0; i < n; i++) {
            long value = Long.parseLong(tokens[i + 1]);
            xorTotal ^= value;
            bitTotal += Long.bitCount(value);
        }
        System.out.println(xorTotal + " " + bitTotal);
    }
}
