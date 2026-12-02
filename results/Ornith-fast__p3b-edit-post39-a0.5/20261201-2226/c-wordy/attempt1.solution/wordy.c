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
