#include <ctype.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int precedence(char op) {
    if (op == '+' || op == '-') {
        return 1;
    }
    return 2;
}

static bool apply_op(char op, int64_t *values, size_t *vtop) {
    size_t vt = *vtop;
    if (vt < 2) {
        return false;
    }
    int64_t right = values[vt - 1];
    int64_t left = values[vt - 2];
    int64_t out = 0;
    if (op == '+') {
        out = left + right;
    } else if (op == '-') {
        out = left - right;
    } else if (op == '*') {
        out = left * right;
    } else if (op == '/') {
        if (right == 0) {
            return false;
        }
        out = left / right;
    } else {
        return false;
    }
    values[vt - 2] = out;
    *vtop = vt - 1;
    return true;
}

int main(void) {
    char line[8192];
    if (fgets(line, (int)sizeof(line), stdin) == NULL) {
        line[0] = '\0';
    }
    size_t length = strlen(line);
    bool blank = true;
    for (size_t k = 0; k < length; ++k) {
        if (!isspace((unsigned char)line[k])) {
            blank = false;
            break;
        }
    }
    if (blank) {
        printf("0\n");
        return 0;
    }
    int64_t *values = malloc((length + 1) * sizeof(*values));
    char *ops = malloc((length + 1) * sizeof(*ops));
    if (values == NULL || ops == NULL) {
        free(values);
        free(ops);
        return 1;
    }
    size_t vtop = 0;
    size_t otop = 0;
    bool ok = true;
    size_t i = 0;
    while (i < length && ok) {
        char c = line[i];
        if (isspace((unsigned char)c)) {
            ++i;
        } else if (c >= '0' && c <= '9') {
            int64_t number = 0;
            while (i < length && line[i] >= '0' && line[i] <= '9') {
                number = number * 10 + (line[i] - '0');
                ++i;
            }
            values[vtop++] = number;
        } else if (c == '(') {
            ops[otop++] = c;
            ++i;
        } else if (c == ')') {
            while (ok && otop > 0 && ops[otop - 1] != '(') {
                char op = ops[--otop];
                if (!apply_op(op, values, &vtop)) {
                    ok = false;
                }
            }
            if (ok) {
                if (otop == 0 || ops[otop - 1] != '(') {
                    ok = false;
                } else {
                    --otop;
                }
            }
            ++i;
        } else if (c == '+' || c == '-' || c == '*' || c == '/') {
            while (ok && otop > 0 && ops[otop - 1] != '(' &&
                   precedence(ops[otop - 1]) >= precedence(c)) {
                char op = ops[--otop];
                if (!apply_op(op, values, &vtop)) {
                    ok = false;
                }
            }
            if (ok) {
                ops[otop++] = c;
            }
            ++i;
        } else {
            ok = false;
        }
    }
    while (ok && otop > 0) {
        char op = ops[--otop];
        if (op == '(' || !apply_op(op, values, &vtop)) {
            ok = false;
        }
    }
    if (!ok || vtop != 1) {
        printf("error\n");
        free(values);
        free(ops);
        return 0;
    }
    printf("%" PRId64 "\n", values[0]);
    free(values);
    free(ops);
    return 0;
}
