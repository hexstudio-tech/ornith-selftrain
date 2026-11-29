The linker error (`undefined reference to `answer``) means the object file containing my `answer` implementation wasn't produced/linked — i.e. `wordy.c` was still the stub (just the `#include`), which defines no `answer`. I'll provide the complete implementation so `wordy.o` gets built with the symbol.

wordy.c
```c
#include "wordy.h"

#include <errno.h>
#include <stdlib.h>
#include <string.h>

bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Must start with "What is " (also rejects non-math questions). */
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

        /* End of expression (optionally terminated by a single '?'). */
        if (*s == '\0' || (*s == '?' && s[1] == '\0')) {
            break;
        }

        int op;      /* 0 plus, 1 minus, 2 multiplied, 3 divided */
        size_t op_len;

        if (strncmp(s, "plus", 4) == 0) {
            op = 0;
            op_len = 4;
        } else if (strncmp(s, "minus", 5) == 0) {
            op = 1;
            op_len = 5;
        } else if (strncmp(s, "multiplied", 10) == 0) {
            op = 2;
            op_len = 10;
        } else if (strncmp(s, "divided", 7) == 0) {
            op = 3;
            op_len = 7;
        } else {
            /* Unsupported operation or invalid token. */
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
            /* Invalid syntax (e.g. "1 plus plus 2"). */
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