Looking at this task, I need to implement a math word problem parser that:
- Handles basic numbers, addition, subtraction, multiplication, division
- Evaluates left-to-right
- Rejects invalid operations, non-math questions, and malformed syntax
- Handles negative numbers and leading/trailing spaces

Key design decisions:
- Skip leading spaces before parsing numbers (needed for cases like "What is - 5 plus 3?")
- Handle the sign separately from digits so "- 5" (space after sign) parses correctly
- Validate that the expression ends cleanly (only optional trailing `?`)
- Reject unknown operators and syntax errors

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

/*
 * Parse a single integer starting at *pp.
 * Leading and trailing spaces around the number (and between a sign and its
 * digits) are tolerated. Returns false if no valid number is found.
 */
static bool parse_number(const char **pp, long *out)
{
    const char *p = *pp;

    /* skip leading whitespace */
    while (*p == ' ') {
        p++;
    }

    bool negative = false;
    if (*p == '+') {
        p++;
    } else if (*p == '-') {
        negative = true;
        p++;
    }

    /* tolerate a space between a sign and its digits, e.g. "- 5" */
    while (*p == ' ') {
        p++;
    }

    char *endptr;
    long value = strtol(p, &endptr, 10);
    if (endptr == p) {
        return false;
    }

    if (negative) {
        value = -value;
    }

    *out = value;
    *pp = endptr;
    return true;
}

bool answer(const char *question, int *result)
{
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Must be a "What is ..." question. */
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *p = question + prefix_len;
    long current;

    /* First operand. */
    if (!parse_number(&p, &current)) {
        return false;
    }

    for (;;) {
        /* skip spaces before the next token */
        while (*p == ' ') {
            p++;
        }

        /* End of expression? */
        if (*p == '\0') {
            break;
        }

        /* Optional trailing question mark must be the last character. */
        if (*p == '?') {
            p++;
            if (*p == '\0') {
                break;
            }
            return false;
        }

        /* Parse the operator. */
        const char *op = NULL;
        if (strncmp(p, "plus ", 5) == 0) {
            op = "plus";
            p += 5;
        } else if (strncmp(p, "minus ", 6) == 0) {
            op = "minus";
            p += 6;
        } else if (strncmp(p, "multiplied by ", 14) == 0) {
            op = "multiplied by";
            p += 14;
        } else if (strncmp(p, "divided by ", 11) == 0) {
            op = "divided by";
            p += 11;
        } else {
            return false; /* unknown / unsupported operation */
        }

        /* Parse the next operand. */
        long next;
        if (!parse_number(&p, &next)) {
            return false; /* missing operand, e.g. "plus plus" */
        }

        /* Apply left-to-right. */
        if (strcmp(op, "plus") == 0) {
            current += next;
        } else if (strcmp(op, "minus") == 0) {
            current -= next;
        } else if (strcmp(op, "multiplied by") == 0) {
            current *= next;
        } else { /* divided by */
            current /= next;
        }
    }

    *result = (int)current;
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