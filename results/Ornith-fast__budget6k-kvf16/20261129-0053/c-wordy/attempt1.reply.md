# Analysis

I need to implement a parser for math word problems. The key requirements:
- Prefix "What is " and suffix "?"
- Numbers (including negatives, large values)
- Operations: `plus`, `minus`, `multiplied by`, `divided by`
- Left-to-right evaluation (no operator precedence)
- Reject invalid syntax, unsupported operations, and non-math questions

My approach: validate the prefix/suffix, parse the first number, then repeatedly parse an operator + operand until the `?`, applying each operation left-to-right.

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

static bool parse_number(const char **pp, long *out)
{
    const char *p = *pp;
    while (*p == ' ')
        p++;

    int sign = 1;
    if (*p == '-') {
        sign = -1;
        p++;
    }

    if (*p == '\0' || !isdigit((unsigned char)*p))
        return false;

    long val = 0;
    while (isdigit((unsigned char)*p)) {
        val = val * 10 + (*p - '0');
        p++;
    }

    *out = sign * val;
    *pp = p;
    return true;
}

static bool parse_operation(const char **pp, char *op)
{
    const char *p = *pp;
    while (*p == ' ')
        p++;

    if (strncmp(p, "plus", 4) == 0) {
        *op = '+';
        *pp = p + 4;
        return true;
    }
    if (strncmp(p, "minus", 5) == 0) {
        *op = '-';
        *pp = p + 5;
        return true;
    }
    if (strncmp(p, "multiplied", 10) == 0) {
        const char *q = p + 10;
        while (*q == ' ')
            q++;
        if (strncmp(q, "by", 2) == 0) {
            *op = '*';
            *pp = q + 2;
            return true;
        }
        return false;
    }
    if (strncmp(p, "divided", 7) == 0) {
        const char *q = p + 7;
        while (*q == ' ')
            q++;
        if (strncmp(q, "by", 2) == 0) {
            *op = '/';
            *pp = q + 2;
            return true;
        }
        return false;
    }
    return false;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    const char *p = question + prefix_len;
    size_t len = strlen(p);
    if (len == 0 || p[len - 1] != '?')
        return false;

    long value;
    if (!parse_number(&p, &value))
        return false;

    while (true) {
        while (*p == ' ')
            p++;
        if (*p == '?') {
            p++;
            break;
        }
        if (*p == '\0')
            return false;

        char op;
        if (!parse_operation(&p, &op))
            return false;

        long operand;
        if (!parse_number(&p, &operand))
            return false;

        if (op == '+')
            value += operand;
        else if (op == '-')
            value -= operand;
        else if (op == '*')
            value *= operand;
        else if (op == '/') {
            if (operand == 0)
                return false;
            value /= operand;
        }
    }

    if (*p != '\0')
        return false;

    *result = (int)value;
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