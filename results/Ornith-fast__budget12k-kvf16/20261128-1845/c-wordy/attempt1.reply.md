# Analysis

I need to implement `answer()` which parses a "What is ...?" math question and evaluates left-to-right. The structure is always: `What is <number> [<op> <number>]*?` where operations are `plus`, `minus`, `multiplied by`, `divided by`.

My approach:
1. Validate prefix `What is ` and trailing `?`.
2. Parse the first number.
3. Loop: parse an operator, then parse the next number, applying the operation. Stop when we reach `?`.
4. Reject anything malformed (bad operator, missing operand, non-math question, etc.).

I use `strtol` for numbers (handles negatives/large values) and boundary checks so operators like `plus` don't partially match other words.

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

typedef enum {
    OP_PLUS,
    OP_MINUS,
    OP_MULTIPLY,
    OP_DIVIDE
} Operation;

static bool is_boundary(char c) {
    return c == ' ' || c == '?' || c == '\0';
}

static bool parse_number(const char **pp, long *value) {
    const char *p = *pp;
    while (*p == ' ') p++;
    if (*p == '\0' || *p == '?') {
        return false;
    }

    char *end;
    long v = strtol(p, &end, 10);
    if (end == p) {
        return false;
    }
    if (!is_boundary(*end)) {
        return false;
    }

    *value = v;
    *pp = end;
    return true;
}

static int parse_operator(const char **pp) {
    const char *p = *pp;
    while (*p == ' ') p++;

    if (strncmp(p, "plus", 4) == 0 && is_boundary(p[4])) {
        *pp = p + 4;
        return OP_PLUS;
    }
    if (strncmp(p, "minus", 5) == 0 && is_boundary(p[5])) {
        *pp = p + 5;
        return OP_MINUS;
    }
    if (strncmp(p, "multiplied by", 13) == 0 && is_boundary(p[13])) {
        *pp = p + 13;
        return OP_MULTIPLY;
    }
    if (strncmp(p, "divided by", 10) == 0 && is_boundary(p[10])) {
        *pp = p + 10;
        return OP_DIVIDE;
    }
    return -1;
}

bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    if (len <= prefix_len || question[len - 1] != '?') {
        return false;
    }
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *p = question + prefix_len;

    long value;
    if (!parse_number(&p, &value)) {
        return false;
    }

    while (true) {
        int op = parse_operator(&p);
        if (op == -1) {
            while (*p == ' ') p++;
            if (*p == '?') {
                break;
            }
            return false;
        }

        long operand;
        if (!parse_number(&p, &operand)) {
            return false;
        }

        switch (op) {
            case OP_PLUS:
                value += operand;
                break;
            case OP_MINUS:
                value -= operand;
                break;
            case OP_MULTIPLY:
                value *= operand;
                break;
            case OP_DIVIDE:
                if (operand == 0) {
                    return false;
                }
                value /= operand;
                break;
        }
    }

    *result = (int)value;
    return true;
}
```