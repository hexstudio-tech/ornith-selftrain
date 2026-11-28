Looking at this task, I need to implement a word problem parser that:
1. Validates the "What is " prefix
2. Parses numbers (including negatives)
3. Applies operations left-to-right
4. Rejects invalid input

Let me trace through the logic carefully, paying attention to edge cases like the trailing `?`, missing operands after operations, and unsupported keywords.

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

/* Parse a (possibly negative) integer starting at *pp.
 * Leading spaces are skipped. The number must be terminated by a
 * space, a '?' or the end of string. Advances *pp past the number. */
static bool parse_number(const char **pp, long *result) {
    const char *p = *pp;

    while (*p == ' ') p++;
    if (*p == '\0') return false;

    bool negative = false;
    if (*p == '-') {
        negative = true;
        p++;
    }

    if (!isdigit((unsigned char)*p)) return false;

    long value = 0;
    while (isdigit((unsigned char)*p)) {
        value = value * 10 + (*p - '0');
        p++;
    }

    if (negative) value = -value;

    if (*p != '\0' && *p != ' ' && *p != '?') return false;

    *result = value;
    *pp = p;
    return true;
}

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *p = question;
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Must be a math question with the expected prefix. */
    if (strncmp(p, prefix, prefix_len) != 0) {
        return false;
    }
    p += prefix_len;

    long current;
    if (!parse_number(&p, &current)) {
        return false;
    }

    for (;;) {
        while (*p == ' ') p++;

        /* Expression ended cleanly (no trailing junk). */
        if (*p == '\0') {
            *result = (int)current;
            return true;
        }

        /* A trailing '?' is only valid at the very end of the question. */
        if (*p == '?') {
            p++;
            if (*p == '\0') {
                *result = (int)current;
                return true;
            }
            return false;
        }

        /* Recognize an operation keyword. */
        const char *op = NULL;
        if (strncmp(p, "plus", 4) == 0) {
            op = "plus";
        } else if (strncmp(p, "minus", 5) == 0) {
            op = "minus";
        } else if (strncmp(p, "multiplied by", 13) == 0) {
            op = "multiplied by";
        } else if (strncmp(p, "divided by", 10) == 0) {
            op = "divided by";
        }

        /* Unknown operation keyword or invalid syntax. */
        if (op == NULL) {
            return false;
        }

        p += strlen(op);

        /* An operation must be followed by a space and then a number. */
        if (*p != ' ') {
            return false;
        }

        long next;
        if (!parse_number(&p, &next)) {
            return false;
        }

        if (strcmp(op, "plus") == 0) {
            current += next;
        } else if (strcmp(op, "minus") == 0) {
            current -= next;
        } else if (strcmp(op, "multiplied by") == 0) {
            current *= next;
        } else { /* divided by */
            if (next == 0) {
                return false;
            }
            current /= next;
        }
    }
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

Key design decisions:
- **Left-to-right evaluation**: I fold each operation into `current` immediately, so `3 plus 2 multiplied by 3` correctly yields `15` rather than following normal order of operations.
- **The `?` handling**: `parse_number` allows a number to be followed by `?` (e.g. `What is 5?`), and the loop only accepts a trailing `?` when it lands exactly at end-of-string — this rejects malformed cases like `What is 5 plus 13 plus?`.
- **Operation boundaries**: After matching a keyword I require a following space, which rejects things like `plus5` or `plural` (which shares the `plus` prefix).
- **Error cases**: Unsupported ops (`cubed`), non-math questions (wrong prefix), and syntax errors (missing operands, double operators) all return `false` without touching `*result`.