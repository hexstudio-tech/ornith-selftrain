Looking at the failures, I can see two issues:
1. **Group A (valid problems)**: My results are wrong — the parser is stopping after the first number.
2. **Group B (invalid problems)**: My code returns `true` when it should return `false` for malformed input.

The root cause: my `while` loop reuses `parse_ok` from the initial parse, and `ok` is set to `true` as soon as the first number parses — so a failing operator leaves `ok = true`. Also, the initial `parse_int` result was being used to set `ok`. Let me rewrite with a cleaner state machine.

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <limits.h>
#include <errno.h>

static bool parse_int(const char *s, int *out)
{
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

static bool starts_with(const char *haystack, const char *needle)
{
    return strncmp(haystack, needle, strlen(needle)) == 0;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    if (!starts_with(question, prefix)) {
        return false;
    }

    const char *p = question + strlen(prefix);
    size_t len = strlen(p);
    if (len == 0 || p[len - 1] != '?') {
        return false;
    }

    char *copy = malloc(len + 1);
    if (copy == NULL) {
        return false;
    }
    strcpy(copy, p);
    copy[len - 1] = '\0'; /* strip trailing '?' */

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
        bool parse_ok = true;
        int i = 1;

        while (parse_ok && i < ntokens) {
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
        }

        ok = parse_ok;
    }

    if (ok) {
        *result = current;
    }

    free(copy);
    return ok;
}
```

wordy.h
```h
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

Key changes:
- Removed the buggy `ok = true` that was set immediately after parsing the first number. Now `ok` is only set to `parse_ok` (which starts `true` but flips `false` on any malformed operator/operand), so malformed trailing input correctly causes rejection.
- Added helper functions `parse_int` and `starts_with` for clarity.
- The operator loop now cleanly tracks failure via `parse_ok` and stops early on error.