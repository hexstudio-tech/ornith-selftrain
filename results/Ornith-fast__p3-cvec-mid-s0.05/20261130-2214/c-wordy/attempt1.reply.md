## Analysis

I need to implement a math word problem parser that:
1. Strips the `What is ` prefix and trailing `?`
2. Tokenizes into numbers and operators
3. Evaluates left-to-right
4. Returns `false` for invalid input

## Files

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <ctype.h>

static bool parse_number(const char **s, long *value) {
    // Skip leading spaces
    while (**s == ' ') {
        (*s)++;
    }

    bool neg = false;
    if (**s == '+') {
        (*s)++;
    } else if (**s == '-') {
        neg = true;
        (*s)++;
    }

    // Must start with a digit
    if (**s < '0' || **s > '9') {
        return false;
    }

    long val = 0;
    while (**s >= '0' && **s <= '9') {
        val = val * 10 + (**s - '0');
        (*s)++;
    }

    *value = neg ? -val : val;
    return true;
}

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    size_t len = strlen(question);
    char *q = malloc(len + 1);
    if (q == NULL) {
        return false;
    }
    strcpy(q, question);

    // Strip trailing question mark
    if (len > 0 && q[len - 1] == '?') {
        q[len - 1] = '\0';
    }

    const char *prefix = "What is ";
    size_t plen = strlen(prefix);
    if (strncmp(q, prefix, plen) != 0) {
        free(q);
        return false;
    }

    char *expr = q + plen;

    // Skip leading spaces
    while (*expr == ' ') {
        expr++;
    }

    long result_val;
    if (!parse_number(&expr, &result_val)) {
        free(q);
        return false;
    }

    // Evaluate left-to-right
    for (;;) {
        while (*expr == ' ') {
            expr++;
        }

        if (*expr == '\0') {
            break;
        }

        char op = 0;
        if (strncmp(expr, "plus", 4) == 0 && (expr[4] == ' ' || expr[4] == '\0')) {
            op = '+';
            expr += 4;
        } else if (strncmp(expr, "minus", 5) == 0 && (expr[5] == ' ' || expr[5] == '\0')) {
            op = '-';
            expr += 5;
        } else if (strncmp(expr, "multiplied by", 13) == 0 && (expr[13] == ' ' || expr[13] == '\0')) {
            op = '*';
            expr += 13;
        } else if (strncmp(expr, "divided by", 10) == 0 && (expr[10] == ' ' || expr[10] == '\0')) {
            op = '/';
            expr += 10;
        } else {
            free(q);
            return false;
        }

        while (*expr == ' ') {
            expr++;
        }

        long num;
        if (!parse_number(&expr, &num)) {
            free(q);
            return false;
        }

        switch (op) {
            case '+': result_val += num; break;
            case '-': result_val -= num; break;
            case '*': result_val *= num; break;
            case '/':
                if (num == 0) {
                    free(q);
                    return false;
                }
                result_val /= num;
                break;
        }
    }

    *result = (int)result_val;
    free(q);
    return true;
}
```

wordy.h
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

Key design points:
- **`parse_number`** handles optional sign and digits, rejecting non-numeric input.
- **Operators** are matched with boundary checks (must be followed by a space or end) so `cubed` or `plusx` fail.
- **Left-to-right evaluation** ignores standard order of operations as required.
- **Errors** (`false`): missing prefix, trailing garbage, missing operands, unsupported operations, division by zero.