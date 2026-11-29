# Analysis

I need to parse math word problems with the format `What is <number> [operation <number>]* ?` where:
- Operations: `plus`, `minus`, `multiplied by`, `divided by`
- Evaluation is strictly left-to-right
- Return `false` for malformed input, unsupported operations, or non-math questions

My approach: verify the `"What is "` prefix, parse the first number, then repeatedly read an operation word (with a required `"by"` for multiply/divide) followed by another number, folding left-to-right.

```c
#include "wordy.h"

#include <errno.h>
#include <stdlib.h>
#include <string.h>

bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    const char *s = question + prefix_len;

    /* First operand. */
    char *end = NULL;
    errno = 0;
    long current = strtol(s, &end, 10);
    if (end == s || errno != 0) {
        return false;
    }
    s = end;

    for (;;) {
        while (*s == ' ') {
            s++;
        }

        /* End of expression (optionally terminated by '?'). */
        if (*s == '\0' || (*s == '?' && s[1] == '\0')) {
            break;
        }

        int op;      /* 0 plus, 1 minus, 2 multiplied, 3 divided */
        size_t op_len;

        if (strncmp(s, "plus", 4) == 0) {
            op = 0; op_len = 4;
        } else if (strncmp(s, "minus", 5) == 0) {
            op = 1; op_len = 5;
        } else if (strncmp(s, "multiplied", 10) == 0) {
            op = 2; op_len = 10;
        } else if (strncmp(s, "divided", 7) == 0) {
            op = 3; op_len = 7;
        } else {
            return false;
        }
        s += op_len;

        /* "multiplied by" and "divided by" require the word "by". */
        if (op == 2 || op == 3) {
            while (*s == ' ') {
                s++;
            }
            if (strncmp(s, "by", 2) != 0) {
                return false;
            }
            s += 2;
        }

        while (*s == ' ') {
            s++;
        }

        /* Next operand. */
        char *end2 = NULL;
        errno = 0;
        long value = strtol(s, &end2, 10);
        if (end2 == s || errno != 0) {
            return false;
        }
        s = end2;

        switch (op) {
            case 0: current += value; break;
            case 1: current -= value; break;
            case 2: current *= value; break;
            case 3:
                if (value == 0) {
                    return false;
                }
                current /= value;
                break;
        }
    }

    *result = (int) current;
    return true;
}
```