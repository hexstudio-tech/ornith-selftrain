Looking at this task, I need to implement a math word problem parser that:
- Validates the "What is ...?" format
- Tokenizes the expression
- Parses the first number, then repeatedly applies operators (left-to-right)
- Handles `plus`, `minus`, `multiplied by`, `divided by`
- Rejects invalid syntax, unknown operations, and non-math questions

I only need to modify `wordy.c` (the header is already correct).

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <limits.h>
#include <errno.h>

static bool parse_int(const char *s, int *out) {
    if (s == NULL || *s == '\0') {
        return false;
    }
    char *end;
    errno = 0;
    long val = strtol(s, &end, 10);
    if (end == s || *end != '\0' || errno != 0) {
        return false;
    }
    if (val < INT_MIN || val > INT_MAX) {
        return false;
    }
    *out = (int)val;
    return true;
}

bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (question == NULL || result == NULL) {
        return false;
    }

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *p = question + prefix_len;
    size_t len = strlen(p);
    if (len == 0 || p[len - 1] != '?') {
        return false;
    }

    char *copy = malloc(len + 1);
    if (copy == NULL) {
        return false;
    }
    strcpy(copy, p);
    copy[len - 1] = '\0'; /* remove trailing '?' */

    const char *tokens[128];
    int ntokens = 0;

    char *cur = copy;
    while (*cur) {
        while (*cur == ' ') {
            cur++;
        }
        if (*cur == '\0') {
            break;
        }
        if (ntokens < 128) {
            tokens[ntokens++] = cur;
        }
        while (*cur != '\0' && *cur != ' ') {
            cur++;
        }
        if (*cur == ' ') {
            *cur = '\0';
        }
    }

    bool ok = false;
    int current = 0;

    if (ntokens > 0 && parse_int(tokens[0], &current)) {
        int i = 1;
        bool parse_ok = true;

        while (i < ntokens) {
            int operand = 0;

            if (strcmp(tokens[i], "plus") == 0) {
                if (i + 1 >= ntokens || !parse_int(tokens[i + 1], &operand)) {
                    parse_ok = false;
                } else {
                    current += operand;
                    i += 2;
                }
            } else if (strcmp(tokens[i], "minus") == 0) {
                if (i + 1 >= ntokens || !parse_int(tokens[i + 1], &operand)) {
                    parse_ok = false;
                } else {
                    current -= operand;
                    i += 2;
                }
            } else if (strcmp(tokens[i], "multiplied") == 0) {
                if (i + 2 >= ntokens ||
                    strcmp(tokens[i + 1], "by") != 0 ||
                    !parse_int(tokens[i + 2], &operand)) {
                    parse_ok = false;
                } else {
                    current *= operand;
                    i += 3;
                }
            } else if (strcmp(tokens[i], "divided") == 0) {
                if (i + 2 >= ntokens ||
                    strcmp(tokens[i + 1], "by") != 0 ||
                    !parse_int(tokens[i + 2], &operand) ||
                    operand == 0) {
                    parse_ok = false;
                } else {
                    current /= operand;
                    i += 3;
                }
            } else {
                parse_ok = false;
            }

            if (!parse_ok) {
                break;
            }
        }

        if (parse_ok) {
            ok = true;
        }
    }

    if (ok) {
        *result = current;
    }

    free(copy);
    return ok;
}
```