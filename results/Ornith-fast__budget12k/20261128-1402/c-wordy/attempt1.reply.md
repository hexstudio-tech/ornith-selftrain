# Analysis

I need to implement a parser for math word problems. The key requirements:

1. Validate the `"What is ... ?"` format
2. Parse numbers (including negatives)
3. Parse operations: `plus`, `minus`, `multiplied by`, `divided by`
4. Evaluate left-to-right
5. Reject invalid input

My approach: strip the prefix and trailing `?`, then tokenize by parsing a number, then repeatedly parsing an operation keyword followed by a number.

# Files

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

/* Skip spaces in s starting at *pos. */
static void skip_spaces(const char *s, size_t *pos) {
    while (s[*pos] == ' ') {
        (*pos)++;
    }
}

/* Try to match keyword kw at s. If it matches and is followed by a
 * space or end-of-string, set *consumed and return true. */
static bool match_keyword(const char *s, const char *kw, size_t *consumed) {
    size_t kwl = strlen(kw);
    if (strncmp(s, kw, kwl) == 0 && (s[kwl] == '\0' || s[kwl] == ' ')) {
        *consumed = kwl;
        return true;
    }
    return false;
}

/* Parse an integer at s. On success set *out and *consumed and return
 * true. The number must be followed by a space or end-of-string. */
static bool parse_number(const char *s, int *out, size_t *consumed) {
    char *end = NULL;
    long v = strtol(s, &end, 10);
    if (end == s) {
        return false;
    }
    if (*end != '\0' && *end != ' ') {
        return false;
    }
    *out = (int)v;
    *consumed = (size_t)(end - s);
    return true;
}

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    size_t len = strlen(question);
    if (len < prefix_len + 2) {
        return false;
    }
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    if (question[len - 1] != '?') {
        return false;
    }

    /* Extract content between prefix and the trailing '?'. */
    size_t content_len = len - prefix_len - 1;
    char *content = malloc(content_len + 1);
    if (content == NULL) {
        return false;
    }
    memcpy(content, question + prefix_len, content_len);
    content[content_len] = '\0';

    size_t pos = 0;
    skip_spaces(content, &pos);

    int value = 0;
    int first;
    size_t consumed = 0;
    if (!parse_number(content + pos, &first, &consumed)) {
        free(content);
        return false;
    }
    value = first;
    pos += consumed;

    while (content[pos] != '\0') {
        skip_spaces(content, &pos);
        if (content[pos] == '\0') {
            free(content);
            return false; /* trailing operator */
        }

        int op;
        size_t op_consumed = 0;
        if (match_keyword(content + pos, "plus", &op_consumed)) {
            op = 0;
        } else if (match_keyword(content + pos, "minus", &op_consumed)) {
            op = 1;
        } else if (match_keyword(content + pos, "multiplied by", &op_consumed)) {
            op = 2;
        } else if (match_keyword(content + pos, "divided by", &op_consumed)) {
            op = 3;
        } else {
            free(content);
            return false; /* unknown operation / invalid syntax */
        }
        pos += op_consumed;

        skip_spaces(content, &pos);
        if (content[pos] == '\0') {
            free(content);
            return false; /* operator without operand */
        }

        int operand;
        if (!parse_number(content + pos, &operand, &consumed)) {
            free(content);
            return false;
        }
        pos += consumed;

        switch (op) {
            case 0: value += operand; break;
            case 1: value -= operand; break;
            case 2: value *= operand; break;
            case 3: value /= operand; break;
        }
    }

    free(content);
    *result = value;
    return true;
}
```