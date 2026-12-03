Looking at this task, I need to implement a word problem parser that:
1. Validates the "What is ..." format
2. Tokenizes the math expression
3. Evaluates left-to-right
4. Rejects invalid operations, non-math questions, and syntax errors

Let me write a clean tokenizer-based parser.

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

#include <ctype.h>
#include <stdlib.h>
#include <string.h>

#define MAX_TOKENS 128

/* True if the token is a plain integer (optionally signed). */
static bool is_number(const char *s)
{
    if (*s == '\0')
        return false;
    if (*s == '-' || *s == '+')
        s++;
    if (*s == '\0')
        return false;
    for (; *s; s++) {
        if (!isdigit((unsigned char)*s))
            return false;
    }
    return true;
}

bool answer(const char *question, int *result)
{
    if (!question || !result)
        return false;

    char *buf = malloc(strlen(question) + 1);
    if (!buf)
        return false;
    strcpy(buf, question);

    /* Strip a trailing question mark, if present. */
    size_t n = strlen(buf);
    if (n > 0 && buf[n - 1] == '?')
        buf[n - 1] = '\0';

    /* The question must begin with "What is ". */
    const char *prefix = "What is ";
    if (strncmp(buf, prefix, strlen(prefix)) != 0) {
        free(buf);
        return false;
    }

    char *rest = buf + strlen(prefix);

    /* Split the remainder into space-separated tokens. */
    char *tokens[MAX_TOKENS];
    int ntok = 0;
    char *saveptr = NULL;
    char *tok = strtok_r(rest, " ", &saveptr);
    while (tok) {
        if (ntok >= MAX_TOKENS) {
            free(buf);
            return false;
        }
        tokens[ntok++] = tok;
        tok = strtok_r(NULL, " ", &saveptr);
    }

    if (ntok == 0) {
        free(buf);
        return false;
    }

    /* The first token must be a number. */
    if (!is_number(tokens[0])) {
        free(buf);
        return false;
    }

    long value = strtol(tokens[0], NULL, 10);

    /* Walk the remaining tokens as: operation operand operation operand ... */
    int i = 1;
    while (i < ntok) {
        const char *op = tokens[i];
        i++; /* consume the operator word */

        if (strcmp(op, "plus") == 0) {
            if (i >= ntok || !is_number(tokens[i])) { free(buf); return false; }
            value += strtol(tokens[i], NULL, 10);
            i++;
        } else if (strcmp(op, "minus") == 0) {
            if (i >= ntok || !is_number(tokens[i])) { free(buf); return false; }
            value -= strtol(tokens[i], NULL, 10);
            i++;
        } else if (strcmp(op, "multiplied") == 0) {
            if (i >= ntok || strcmp(tokens[i], "by") != 0) { free(buf); return false; }
            i++; /* consume the "by" that follows "multiplied" */
            if (i >= ntok || !is_number(tokens[i])) { free(buf); return false; }
            value *= strtol(tokens[i], NULL, 10);
            i++;
        } else if (strcmp(op, "divided") == 0) {
            if (i >= ntok || strcmp(tokens[i], "by") != 0) { free(buf); return false; }
            i++; /* consume the "by" that follows "divided" */
            if (i >= ntok || !is_number(tokens[i])) { free(buf); return false; }
            long divisor = strtol(tokens[i], NULL, 10);
            if (divisor == 0) { free(buf); return false; }
            value /= divisor;
            i++;
        } else {
            /* Unknown operation word (e.g. "cubed"). */
            free(buf);
            return false;
        }
    }

    *result = (int)value;
    free(buf);
    return true;
}
```

The implementation:

- **Prefix validation**: Rejects anything not starting with `"What is "` (handles non-math questions like *"Who is the President..."*).
- **Tokenization**: Splits the expression on spaces, so `"multiplied by"` and `"divided by"` naturally become two tokens each.
- **Left-to-right evaluation**: A single loop applies each operation immediately, so `"3 plus 2 multiplied by 3"` yields `15`, not `9`.
- **Error handling**:
  - Unknown operation words (e.g. `"cubed"`) fall through to the `else` branch → `false`.
  - Missing operands (e.g. `"What is 5 plus?"`) fail the `i >= ntok` check → `false`.
  - A number where an operation is expected (e.g. `"What is 1 plus plus 2?"` or `"What is 1 2?"`) fails → `false`.
- **Large/negative numbers**: Uses `long` internally and accepts optional leading `+`/`-`.
- **Division by zero** is rejected.
- On any failure path, `*result` is left untouched and `false` is returned.