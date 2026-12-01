# Analysis

I need to implement a math word problem parser that:
1. Validates the "What is ... ?" format
2. Parses numbers (including negatives) and operations
3. Evaluates left-to-right
4. Returns `false` for invalid input

**Key design decisions:**
- Reject questions not starting with `"What is "` and not ending with `?`
- Parse numbers with optional leading `-`
- Match operation keywords, then evaluate sequentially
- Reject anything that doesn't fit the `<num> op <num> ...` grammar

# Implementation

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

/* Parse a (possibly negative) integer starting at *pos, skipping leading spaces.
   Stops at the first non-digit character. Returns false if no digit is found. */
static bool parse_number(const char **pos, int *value) {
    const char *p = *pos;

    while (*p == ' ') p++;

    bool neg = false;
    if (*p == '-') {
        neg = true;
        p++;
    }

    if (*p == '\0' || *p == '?' || !isdigit((unsigned char)*p)) {
        return false;
    }

    long num = 0;
    while (isdigit((unsigned char)*p)) {
        num = num * 10 + (*p - '0');
        p++;
    }

    *value = (int)(neg ? -num : num);
    *pos = p;
    return true;
}

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    /* Minimum valid question: "What is 5?" (prefix + 1 digit + '?') */
    if (len < prefix_len + 2) {
        return false;
    }

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    if (question[len - 1] != '?') {
        return false;
    }

    const char *p = question + prefix_len;
    int value;

    /* First number is required. */
    if (!parse_number(&p, &value)) {
        return false;
    }

    /* Subsequent "operator number" pairs, evaluated strictly left-to-right. */
    while (*p != '\0' && *p != '?') {
        while (*p == ' ') p++;

        if (*p == '?' || *p == '\0') break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            int next;
            if (!parse_number(&p, &next)) return false;
            value += next;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int next;
            if (!parse_number(&p, &next)) return false;
            value -= next;
        } else if (strncmp(p, "multiplied by", 13) == 0) {
            p += 13;
            int next;
            if (!parse_number(&p, &next)) return false;
            value *= next;
        } else if (strncmp(p, "divided by", 10) == 0) {
            p += 10;
            int next;
            if (!parse_number(&p, &next)) return false;
            if (next == 0) return false;
            value /= next;
        } else {
            return false; /* unsupported operation or garbage */
        }
    }

    *result = value;
    return true;
}
```

wordy.h (unchanged)
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

**How it handles each iteration:**
- **Numbers:** `"What is 5?"` → parses single number, loop skipped → `5`
- **Addition/negatives/large:** `parse_number` handles `-` and accumulates into `long`
- **All four ops:** keyword matching for `plus`, `minus`, `multiplied by`, `divided by`
- **Left-to-right:** sequential `value +=/-=/*=/=` (so `3 plus 2 multiplied by 3` → `15`, not `9`)
- **Errors:** wrong prefix, missing `?`, missing/garbage numbers, unknown operations, trailing operators, and division by zero all return `false`