import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

public class Solution {
    private static int precedence(char op) {
        if (op == '+' || op == '-') {
            return 1;
        }
        return 2;
    }

    private static int applyOp(long[] values, int vtop, char op) {
        if (vtop < 2) {
            return -1;
        }
        long right = values[vtop - 1];
        long left = values[vtop - 2];
        long out;
        if (op == '+') {
            out = left + right;
        } else if (op == '-') {
            out = left - right;
        } else if (op == '*') {
            out = left * right;
        } else if (op == '/') {
            if (right == 0) {
                return -1;
            }
            out = left / right;
        } else {
            return -1;
        }
        values[vtop - 2] = out;
        return vtop - 1;
    }

    public static void main(String[] args) throws IOException {
        BufferedReader reader = new BufferedReader(
                new InputStreamReader(System.in, StandardCharsets.UTF_8));
        StringBuilder raw = new StringBuilder();
        String line;
        while ((line = reader.readLine()) != null) {
            raw.append(line).append('\n');
        }
        String text = raw.toString();
        if (text.trim().isEmpty()) {
            System.out.print("0\n");
            return;
        }
        long[] values = new long[text.length() + 1];
        char[] ops = new char[text.length() + 1];
        int vtop = 0;
        int otop = 0;
        boolean ok = true;
        int i = 0;
        while (i < text.length() && ok) {
            char c = text.charAt(i);
            if (Character.isWhitespace(c)) {
                i++;
            } else if (c >= '0' && c <= '9') {
                long number = 0;
                while (i < text.length() && text.charAt(i) >= '0' && text.charAt(i) <= '9') {
                    number = number * 10 + (text.charAt(i) - '0');
                    i++;
                }
                values[vtop++] = number;
            } else if (c == '(') {
                ops[otop++] = c;
                i++;
            } else if (c == ')') {
                while (ok && otop > 0 && ops[otop - 1] != '(') {
                    char op = ops[--otop];
                    vtop = applyOp(values, vtop, op);
                    if (vtop < 0) {
                        ok = false;
                    }
                }
                if (ok) {
                    if (otop == 0 || ops[otop - 1] != '(') {
                        ok = false;
                    } else {
                        otop--;
                    }
                }
                i++;
            } else if (c == '+' || c == '-' || c == '*' || c == '/') {
                while (ok && otop > 0 && ops[otop - 1] != '('
                        && precedence(ops[otop - 1]) >= precedence(c)) {
                    char op = ops[--otop];
                    vtop = applyOp(values, vtop, op);
                    if (vtop < 0) {
                        ok = false;
                    }
                }
                if (ok) {
                    ops[otop++] = c;
                }
                i++;
            } else {
                ok = false;
            }
        }
        while (ok && otop > 0) {
            char op = ops[--otop];
            if (op == '(') {
                ok = false;
            } else {
                vtop = applyOp(values, vtop, op);
                if (vtop < 0) {
                    ok = false;
                }
            }
        }
        if (!ok || vtop != 1) {
            System.out.print("error\n");
            return;
        }
        System.out.print(values[0] + "\n");
    }
}
