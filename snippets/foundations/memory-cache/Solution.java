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
        long rows = Long.parseLong(tokens[0]);
        long cols = Long.parseLong(tokens[1]);
        long lineSize = Long.parseLong(tokens[2]);
        if (lineSize < 1) {
            lineSize = 1;
        }
        long total = rows * cols;
        long rowMisses = 0;
        long previous = -1;
        for (long address = 0; address < total; address++) {
            long cacheLine = address / lineSize;
            if (cacheLine != previous) {
                rowMisses++;
                previous = cacheLine;
            }
        }
        long colMisses = 0;
        previous = -1;
        for (long col = 0; col < cols; col++) {
            for (long row = 0; row < rows; row++) {
                long address = row * cols + col;
                long cacheLine = address / lineSize;
                if (cacheLine != previous) {
                    colMisses++;
                    previous = cacheLine;
                }
            }
        }
        System.out.println(rowMisses + " " + colMisses);
    }
}
