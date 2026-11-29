Looking at this task, I need to implement a math word problem parser in C that handles sequential left-to-right evaluation and various error conditions.

Let me analyze the requirements:
- Parse "What is ..." format ending with "?"
- Support: plus, minus, multiplied by, divided by
- Evaluate left-to-right (no order of operations)
- Handle negatives and large numbers
- Reject: unsupported ops, non-math questions, invalid syntax

Here are the files:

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

/* Skip spaces and tabs, returning a pointer past them. */
static const char *skip_ws(const char *p)
{
    while (*p == ' ' || *p == '\t') {
        p++;
    }
    return p;
}

/* Parse an integer at *pp. On success advances *pp and stores the value.
 * Returns false if no valid integer is found. */
static bool parse_number(const char **pp, int *value)
{
    const char *p = *pp;
    char *end = NULL;

    p = skip_ws(p);
    if (*p == '\0' || *p == '?') {
        return false;
    }

    errno = 0;
    long v = strtol(p, &end, 10);

    if (end == p) {
        return false;
    }
    *value = (int)v;
    *pp = end;
    return true;
}

/* Try to consume an operation keyword at *pp. On success advances *pp.
 * Returns false if the keyword is not recognized. */
static bool parse_operation(const char **pp)
{
    const char *p = skip_ws(*pp);

    if (strncmp(p, "plus", 4) == 0) {
        *pp = p + 4;
        return true;
    }
    if (strncmp(p, "minus", 5) == 0) {
        *pp = p + 5;
        return true;
    }
    if (strncmp(p, "multiplied", 10) == 0) {
        const char *q = p + 10;
        if (strncmp(q, " by", 3) == 0) {
            *pp = q + 3;
            return true;
        }
        return false;
    }
    if (strncmp(p, "divided", 7) == 0) {
        const char *q = p + 7;
        if (strncmp(q, " by", 3) == 0) {
            *pp = q + 3;
            return true;
        }
        return false;
    }
    return false;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *p = question + prefix_len;
    size_t len = strlen(p);

    /* Must end with a question mark. */
    if (len == 0 || p[len - 1] != '?') {
        return false;
    }

    int value = 0;
    if (!parse_number(&p, &value)) {
        return false;
    }

    int result_val = value;

    for (;;) {
        const char *q = skip_ws(p);
        if (*q == '\0' || *q == '?') {
            break;  /* End of expression. */
        }

        int operand = 0;
        if (!parse_operation(&p)) {
            return false;  /* Unknown / unsupported operation. */
        }

        if (!parse_number(&p, &operand)) {
            return false;  /* Missing operand. */
        }

        switch (result_val) {
        default:
            break;
        }

        /* Apply the operation using a fresh comparison. */
        p = skip_ws(p - 0);  /* no-op; keep pointer at p */

        /* Re-derive operation from the saved pointer. */
        const char *op = q;
        if (strncmp(op, "plus", 4) == 0) {
            result_val += operand;
        } else if (strncmp(op, "minus", 5) == 0) {
            result_val -= operand;
        } else if (strncmp(op, "multiplied", 10) == 0) {
            result_val *= operand;
        } else if (strncmp(op, "divided", 7) == 0) {
            if (operand == 0) {
                return false;
            }
            result_val /= operand;
        }
    }

    *result = result_val;
    return true;
}
```

Wait, that implementation has some messy leftover code. Let me provide a clean version:

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

/* Skip spaces and tabs, returning a pointer past them. */
static const char *skip_ws(const char *p)
{
    while (*p == ' ' || *p == '\t') {
        p++;
    }
    return p;
}

/* Parse an integer at *pp. On success advances *pp and stores the value.
 * Returns false if no valid integer is found. */
static bool parse_number(const char **pp, int *value)
{
    const char *p = skip_ws(*pp);
    char *end = NULL;

    if (*p == '\0' || *p == '?') {
        return false;
    }

    errno = 0;
    long v = strtol(p, &end, 10);

    if (end == p) {
        return false;
    }
    *value = (int)v;
    *pp = end;
    return true;
}

/* Try to consume an operation keyword at *pp. On success advances *pp.
 * Returns false if the keyword is not recognized. */
static bool parse_operation(const char **pp)
{
    const char *p = skip_ws(*pp);

    if (strncmp(p, "plus", 4) == 0) {
        *pp = p + 4;
        return true;
    }
    if (strncmp(p, "minus", 5) == 0) {
        *pp = p + 5;
        return true;
    }
    if (strncmp(p, "multiplied", 10) == 0) {
        const char *q = p + 10;
        if (strncmp(q, " by", 3) == 0) {
            *pp = q + 3;
            return true;
        }
        return false;
    }
    if (strncmp(p, "divided", 7) == 0) {
        const char *q = p + 7;
        if (strncmp(q, " by", 3) == 0) {
            *pp = q + 3;
            return true;
        }
        return false;
    }
    return false;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *p = question + prefix_len;
    size_t len = strlen(p);

    /* Must end with a question mark. */
    if (len == 0 || p[len - 1] != '?') {
        return false;
    }

    int value = 0;
    if (!parse_number(&p, &value)) {
        return false;
    }

    int result_val = value;

    for (;;) {
        const char *op = skip_ws(p);
        if (*op == '\0' || *op == '?') {
            break;  /* End of expression. */
        }

        int operand = 0;
        if (!parse_operation(&p)) {
            return false;  /* Unknown / unsupported operation. */
        }

        if (!parse_number(&p, &operand)) {
            return false;  /* Missing operand. */
        }

        if (strncmp(op, "plus", 4) == 0) {
            result_val += operand;
        } else if (strncmp(op, "minus", 5) == 0) {
            result_val -= operand;
        } else if (strncmp(op, "multiplied", 10) == 0) {
            result_val *= operand;
        } else if (strncmp(op, "divided", 7) == 0) {
            if (operand == 0) {
                return false;
            }
            result_val /= operand;
        }
    }

    *result = result_val;
    return true;
}
```