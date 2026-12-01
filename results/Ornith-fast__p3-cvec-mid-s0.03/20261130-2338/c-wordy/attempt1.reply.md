Looking at this task, I need to implement a word problem parser that:
1. Validates the "What is ...?" format
2. Tokenizes numbers and operators
3. Evaluates left-to-right
4. Returns `false` for invalid input

Let me write the implementation.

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
#include <ctype.h>

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t plen = strlen(prefix);
    size_t len = strlen(question);

    /* Need at least: "What is 1?" */
    if (len < plen + 2) {
        return false;
    }

    if (strncmp(question, prefix, plen) != 0) {
        return false;
    }

    if (question[len - 1] != '?') {
        return false;
    }

    size_t elen = len - plen - 1; /* expression without trailing '?' */

    char buf[1024];
    if (elen >= sizeof(buf)) {
        return false;
    }
    memcpy(buf, question + plen, elen);
    buf[elen] = '\0';

    /* Tokenize on whitespace */
    char *tokens[256];
    int ntokens = 0;

    char *p = buf;
    while (*p) {
        while (*p && isspace((unsigned char)*p)) {
            p++;
        }
        if (!*p) {
            break;
        }
        char *start = p;
        while (*p && !isspace((unsigned char)*p)) {
            p++;
        }
        *p = '\0';
        if (ntokens >= 256) {
            return false;
        }
        tokens[ntokens++] = start;
    }

    if (ntokens == 0) {
        return false;
    }

    char *end;
    long result_val = strtol(tokens[0], &end, 10);
    if (*end != '\0') {
        return false; /* first token must be a number */
    }

    int i = 1;
    while (i < ntokens) {
        const char *op = tokens[i];

        if (strcmp(op, "plus") == 0) {
            if (i + 1 >= ntokens) return false;
            long rhs = strtol(tokens[i + 1], &end, 10);
            if (*end != '\0') return false;
            result_val += rhs;
            i += 2;
        } else if (strcmp(op, "minus") == 0) {
            if (i + 1 >= ntokens) return false;
            long rhs = strtol(tokens[i + 1], &end, 10);
            if (*end != '\0') return false;
            result_val -= rhs;
            i += 2;
        } else if (strcmp(op, "multiplied") == 0) {
            if (i + 1 >= ntokens || strcmp(tokens[i + 1], "by") != 0) return false;
            if (i + 2 >= ntokens) return false;
            long rhs = strtol(tokens[i + 2], &end, 10);
            if (*end != '\0') return false;
            result_val *= rhs;
            i += 3;
        } else if (strcmp(op, "divided") == 0) {
            if (i + 1 >= ntokens || strcmp(tokens[i + 1], "by") != 0) return false;
            if (i + 2 >= ntokens) return false;
            long rhs = strtol(tokens[i + 2], &end, 10);
            if (*end != '\0') return false;
            if (rhs == 0) return false;
            result_val /= rhs;
            i += 3;
        } else {
            return false; /* unknown operator or trailing token */
        }
    }

    *result = (int)result_val;
    return true;
}
```