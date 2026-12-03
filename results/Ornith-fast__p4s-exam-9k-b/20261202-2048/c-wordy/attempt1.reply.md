# Analysis

I need to implement `answer()` which parses a math word problem and evaluates it left-to-right. The strategy:

1. Verify the `"What is "` prefix (rejects non-math questions).
2. Parse the first integer.
3. Repeatedly parse an operation keyword, then the next integer, applying the operation immediately (left-to-right).
4. Stop at end-of-string or `?`.
5. Return `false` on any malformed input, unknown operation, or division by zero.

Key details: handle negatives/large numbers, reject trailing garbage, and enforce word boundaries on keywords.

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>
#include <limits.h>

static const char *skip_spaces(const char *p)
{
    while (*p == ' ') {
        p++;
    }
    return p;
}

// Parse an integer at *pp, advancing past it. Returns false on failure/overflow.
static bool parse_int(const char **pp, int *value)
{
    const char *p = skip_spaces(*pp);

    int sign = 1;
    if (*p == '-') {
        sign = -1;
        p++;
    } else if (*p == '+') {
        sign = 1;
        p++;
    }

    if (!isdigit((unsigned char)*p)) {
        return false;
    }

    long val = 0;
    while (isdigit((unsigned char)*p)) {
        val = val * 10 + (*p - '0');
        if (val > INT_MAX) {
            return false; /* overflow */
        }
        p++;
    }

    val *= sign;
    if (val < INT_MIN) {
        return false;
    }

    *value = (int)val;
    *pp = p;
    return true;
}

// Match a keyword (after optional spaces) only at a word boundary.
static bool match_word(const char **pp, const char *word)
{
    const char *p = skip_spaces(*pp);
    size_t len = strlen(word);
    if (strncmp(p, word, len) == 0 && (p[len] == ' ' || p[len] == '\0')) {
        p += len;
        *pp = p;
        return true;
    }
    return false;
}

bool answer(const char *question, int *result)
{
    const char *prefix = "What is ";
    size_t plen = strlen(prefix);
    if (strncmp(question, prefix, plen) != 0) {
        return false;
    }

    const char *p = question + plen;

    int current = 0;
    if (!parse_int(&p, &current)) {
        return false;
    }

    for (;;) {
        p = skip_spaces(p);

        if (*p == '\0' || *p == '?') {
            break;
        }

        int operand = 0;
        if (match_word(&p, "plus")) {
            if (!parse_int(&p, &operand)) return false;
            current += operand;
        } else if (match_word(&p, "minus")) {
            if (!parse_int(&p, &operand)) return false;
            current -= operand;
        } else if (match_word(&p, "multiplied")) {
            if (!match_word(&p, "by")) return false;
            if (!parse_int(&p, &operand)) return false;
            current *= operand;
        } else if (match_word(&p, "divided")) {
            if (!match_word(&p, "by")) return false;
            if (!parse_int(&p, &operand)) return false;
            if (operand == 0) return false;
            current /= operand;
        } else {
            return false; /* unknown operation or invalid syntax */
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