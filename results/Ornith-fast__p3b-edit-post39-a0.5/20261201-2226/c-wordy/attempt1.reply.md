# Analysis

I need to implement `answer()` which parses a math word problem and evaluates it left-to-right. The key steps:

1. Validate the `"What is "` prefix (rejects non-math questions)
2. Parse the first number (handles negatives/large numbers via `strtol`)
3. Repeatedly parse an operator + number, folding left-to-right
4. Accept a trailing `?` and stop; reject unknown operators, missing operands, and trailing garbage

Let me trace the tricky cases:
- `"What is 3 plus 2 multiplied by 3?"` → `3+2=5`, `5*3=15` ✓ (left-to-right)
- `"What is 1 plus plus 2?"` → after `plus`, expects a number but finds `plus` → `strtol` fails → `false` ✓
- `"What is 52 cubed?"` → `cubed` matches no operator → `false` ✓

# Implementation

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result)
{
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Reject anything that isn't a "What is ..." question. */
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *p = question + prefix_len;
    char *end;

    /* First number. */
    long acc = strtol(p, &end, 10);
    if (end == p) {
        return false; /* no number present */
    }
    p = end;

    /* Fold operations left-to-right. */
    for (;;) {
        while (*p == ' ')
            p++;

        /* End of input (optionally a trailing '?'). */
        if (*p == '\0' || *p == '?') {
            *result = (int)acc;
            return true;
        }

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            while (*p == ' ')
                p++;
            long n = strtol(p, &end, 10);
            if (end == p)
                return false;
            acc += n;
            p = end;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            while (*p == ' ')
                p++;
            long n = strtol(p, &end, 10);
            if (end == p)
                return false;
            acc -= n;
            p = end;
        } else if (strncmp(p, "multiplied", 10) == 0 && strncmp(p + 10, " by", 3) == 0) {
            p += 13;
            while (*p == ' ')
                p++;
            long n = strtol(p, &end, 10);
            if (end == p)
                return false;
            acc *= n;
            p = end;
        } else if (strncmp(p, "divided", 7) == 0 && strncmp(p + 7, " by", 3) == 0) {
            p += 10;
            while (*p == ' ')
                p++;
            long n = strtol(p, &end, 10);
            if (end == p)
                return false;
            acc /= n;
            p = end;
        } else {
            /* Unknown operator or malformed syntax. */
            return false;
        }
    }
}
```

wordy.h (unchanged, included for completeness)
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```