Looking at this task, I need to implement a word problem parser that:
1. Validates the "What is ...?" format
2. Parses numbers and operators left-to-right
3. Handles the four operations
4. Rejects invalid input

Let me trace through the key cases to make sure my approach works (e.g., "What is 5?" must return 5, "What is 3 plus 2 multiplied by 3?" must return 15).

The key insight is that the expression sits between the "What is " prefix and the trailing '?', and I must tokenize it as alternating number/operator/number/... evaluating strictly left-to-right.

wordy.h
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result)
{
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    size_t len = strlen(question);

    /* Need at least "What is X?" */
    if (len < prefix_len + 2) {
        return false;
    }

    /* Must start with "What is " */
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    /* Must end with '?' */
    if (question[len - 1] != '?') {
        return false;
    }

    const char *expr = question + prefix_len;
    const char *end  = question + len - 1; /* points at the trailing '?' */

    /* Parse the first number */
    char *endptr;
    long current = strtol(expr, &endptr, 10);
    if (endptr == expr) {
        return false; /* no leading number */
    }
    expr = endptr;

    /* Process remaining operators and numbers, left to right */
    for (;;) {
        while (*expr == ' ') {
            expr++;
        }

        if (*expr == '\0' || expr >= end) {
            break; /* end of expression */
        }

        /* Determine the operator */
        int op;
        size_t op_len;
        if (strncmp(expr, "plus", 4) == 0) {
            op = 1;
            op_len = 4;
        } else if (strncmp(expr, "minus", 5) == 0) {
            op = 2;
            op_len = 5;
        } else if (strncmp(expr, "multiplied by", 13) == 0) {
            op = 3;
            op_len = 13;
        } else if (strncmp(expr, "divided by", 10) == 0) {
            op = 4;
            op_len = 10;
        } else {
            return false; /* unsupported operation or malformed */
        }

        expr += op_len;

        while (*expr == ' ') {
            expr++;
        }

        /* Parse the next number */
        char *endptr2;
        long next = strtol(expr, &endptr2, 10);
        if (endptr2 == expr) {
            return false; /* operator without a following number */
        }
        expr = endptr2;

        /* Apply the operation */
        switch (op) {
            case 1: current += next; break;
            case 2: current -= next; break;
            case 3: current *= next; break;
            case 4:
                if (next == 0) {
                    return false; /* division by zero */
                }
                current /= next;
                break;
        }
    }

    *result = (int)current;
    return true;
}
```