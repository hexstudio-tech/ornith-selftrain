# Analysis

I need to implement a math word problem parser that:
1. Validates the "What is ... ?" format
2. Parses numbers (including negative/large)
3. Applies operations left-to-right: `plus`, `minus`, `multiplied by`, `divided by`
4. Rejects invalid syntax, unknown operations, and non-math questions

Key details:
- `multiplied by` and `divided by` include the word `by`
- Operations apply strictly left-to-right (no precedence)
- Division by zero is an error
- Each number must fit in `int`

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <ctype.h>
#include <errno.h>
#include <limits.h>

static bool is_number_token(const char *token, int *value)
{
    if (!token || !token[0])
        return false;

    errno = 0;
    char *end;
    long v = strtol(token, &end, 10);

    if (end == token || *end != '\0' || errno != 0)
        return false;
    if (v < INT_MIN || v > INT_MAX)
        return false;

    *value = (int)v;
    return true;
}

static int tokenize(const char *s, char *tokens[], size_t max_tokens)
{
    int count = 0;
    const char *p = s;

    while (*p) {
        while (*p && isspace((unsigned char)*p))
            p++;
        if (!*p)
            break;

        if (count >= (int)max_tokens)
            return -1;

        tokens[count++] = (char *)p;
        while (*p && !isspace((unsigned char)*p))
            p++;
        if (*p) {
            *p = '\0';
            p++;
        }
    }

    return count;
}

bool answer(const char *question, int *result)
{
    if (!question || !result)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t len = strlen(question);
    if (len <= prefix_len || question[len - 1] != '?')
        return false;

    size_t middle_len = len - prefix_len - 1;
    if (middle_len == 0)
        return false;

    char buffer[1024];
    if (middle_len >= sizeof(buffer))
        return false;

    memcpy(buffer, question + prefix_len, middle_len);
    buffer[middle_len] = '\0';

    char *tokens[256];
    int n = tokenize(buffer, tokens, 256);
    if (n <= 0)
        return false;

    int current;
    if (!is_number_token(tokens[0], &current))
        return false;

    int i = 1;
    while (i < n) {
        const char *op = tokens[i];

        if (strcmp(op, "plus") == 0) {
            if (i + 1 >= n)
                return false;
            int rhs;
            if (!is_number_token(tokens[i + 1], &rhs))
                return false;
            current += rhs;
            i += 2;
        } else if (strcmp(op, "minus") == 0) {
            if (i + 1 >= n)
                return false;
            int rhs;
            if (!is_number_token(tokens[i + 1], &rhs))
                return false;
            current -= rhs;
            i += 2;
        } else if (strcmp(op, "multiplied") == 0) {
            if (i + 2 >= n)
                return false;
            if (strcmp(tokens[i + 1], "by") != 0)
                return false;
            int rhs;
            if (!is_number_token(tokens[i + 2], &rhs))
                return false;
            current *= rhs;
            i += 3;
        } else if (strcmp(op, "divided") == 0) {
            if (i + 2 >= n)
                return false;
            if (strcmp(tokens[i + 1], "by") != 0)
                return false;
            int rhs;
            if (!is_number_token(tokens[i + 2], &rhs))
                return false;
            if (rhs == 0)
                return false;
            current /= rhs;
            i += 3;
        } else {
            return false;
        }
    }

    *result = current;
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