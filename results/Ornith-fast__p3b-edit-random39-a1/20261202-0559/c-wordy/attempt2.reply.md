The error is caused by operator precedence: `(unsigned char)**p` parses as `*((unsigned char)(*p))` — the cast binds to `*p` first, turning it into an `int`, then the outer `*` fails. I need to add parentheses: `(unsigned char)(*p)`.

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

/* Parse a (possibly negative) integer starting at *p, advancing *p past it.
 * Returns true on success, false on failure. */
static bool parse_number(const char **p, const char *end, long *out)
{
    while (*p < end && isspace((unsigned char)(*p)))
        (*p)++;

    int neg = 0;
    if (*p < end && (**p == '-' || **p == '+')) {
        if (**p == '-')
            neg = 1;
        (*p)++;
    }

    /* Allow a space between a sign and the digits (e.g. "minus - 5"). */
    while (*p < end && isspace((unsigned char)(*p)))
        (*p)++;

    if (*p >= end || !isdigit((unsigned char)(*p)))
        return false;

    long num = 0;
    while (*p < end && isdigit((unsigned char)(*p))) {
        num = num * 10 + (**p - '0');
        (*p)++;
    }

    if (neg)
        num = -num;
    *out = num;
    return true;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t q_len = strlen(question);
    if (q_len == 0 || question[q_len - 1] != '?')
        return false;

    const char *p = question + prefix_len;
    const char *end = question + q_len - 1; /* points at the '?' */

    long value = 0;
    if (!parse_number(&p, end, &value))
        return false;

    while (1) {
        while (p < end && isspace((unsigned char)(*p)))
            p++;

        if (p >= end)
            break; /* trailing whitespace, or end of expression */

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            long operand = 0;
            if (!parse_number(&p, end, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            long operand = 0;
            if (!parse_number(&p, end, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            while (p < end && isspace((unsigned char)(*p)))
                p++;
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            long operand = 0;
            if (!parse_number(&p, end, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            while (p < end && isspace((unsigned char)(*p)))
                p++;
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            long operand = 0;
            if (!parse_number(&p, end, &operand))
                return false;
            value /= operand;
        } else {
            return false; /* unknown operation / invalid syntax */
        }
    }

    *result = (int)value;
    return true;
}
```