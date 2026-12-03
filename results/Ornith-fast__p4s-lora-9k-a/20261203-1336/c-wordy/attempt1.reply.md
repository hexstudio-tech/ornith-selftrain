# Analysis

I need to implement a word problem parser that:
1. Validates the question format (`"What is ... ?"`)
2. Tokenizes the expression into numbers and operators
3. Evaluates left-to-right
4. Returns `false` for invalid syntax, unsupported operations, or non-math questions

Key design decisions:
- Strip the `"What is "` prefix and trailing `?`
- Split on spaces into tokens (handling `"multiplied by"` / `"divided by"` as multi-word operators)
- Use `strtol` with full-token consumption check to validate numbers (handles negatives)
- Reject anything that doesn't fit the number-operator-number pattern

# Files

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

static bool parse_number(const char *token, int *out)
{
    char *endptr;
    long val = strtol(token, &endptr, 10);
    if (endptr == token)
        return false;
    if (*endptr != '\0')
        return false;
    *out = (int)val;
    return true;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    size_t q_len = strlen(question);
    if (q_len < prefix_len + 1)
        return false;
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;
    if (question[q_len - 1] != '?')
        return false;

    const char *expr = question + prefix_len;
    size_t expr_len = q_len - prefix_len - 1;

    char *tmp = malloc(expr_len + 1);
    if (tmp == NULL)
        return false;
    memcpy(tmp, expr, expr_len);
    tmp[expr_len] = '\0';

    char *tokens[256];
    int ntokens = 0;
    char *tok = strtok(tmp, " ");
    while (tok != NULL && ntokens < 256) {
        tokens[ntokens++] = tok;
        tok = strtok(NULL, " ");
    }

    bool ok = false;

    if (ntokens > 0) {
        int value;
        if (parse_number(tokens[0], &value)) {
            int i = 1;
            bool step_ok = true;
            while (i < ntokens && step_ok) {
                int operand;
                if (strcmp(tokens[i], "plus") == 0) {
                    if (i + 1 >= ntokens || !parse_number(tokens[i + 1], &operand))
                        step_ok = false;
                    else {
                        value += operand;
                        i += 2;
                    }
                } else if (strcmp(tokens[i], "minus") == 0) {
                    if (i + 1 >= ntokens || !parse_number(tokens[i + 1], &operand))
                        step_ok = false;
                    else {
                        value -= operand;
                        i += 2;
                    }
                } else if (strcmp(tokens[i], "multiplied") == 0) {
                    if (i + 1 >= ntokens || strcmp(tokens[i + 1], "by") != 0)
                        step_ok = false;
                    else if (i + 2 >= ntokens || !parse_number(tokens[i + 2], &operand))
                        step_ok = false;
                    else {
                        value *= operand;
                        i += 3;
                    }
                } else if (strcmp(tokens[i], "divided") == 0) {
                    if (i + 1 >= ntokens || strcmp(tokens[i + 1], "by") != 0)
                        step_ok = false;
                    else if (i + 2 >= ntokens || !parse_number(tokens[i + 2], &operand))
                        step_ok = false;
                    else {
                        value /= operand;
                        i += 3;
                    }
                } else {
                    step_ok = false;
                }
            }
            if (step_ok) {
                *result = value;
                ok = true;
            }
        }
    }

    free(tmp);
    return ok;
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