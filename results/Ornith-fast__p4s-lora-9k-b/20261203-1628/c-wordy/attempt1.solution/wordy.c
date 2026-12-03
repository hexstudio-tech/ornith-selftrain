#include "wordy.h"

#include <errno.h>
#include <limits.h>
#include <stdlib.h>
#include <string.h>

/*
 * Parse a single integer starting at *pp (skipping leading spaces).
 * The character immediately following the number must be a space,
 * a NUL terminator, or the trailing '?'. On success *out receives
 * the parsed value and *pp is advanced past the number.
 */
static bool parse_number(const char **pp, int *out)
{
    const char *p = *pp;

    while (*p == ' ')
        p++;

    errno = 0;
    char *end = NULL;
    long val = strtol(p, &end, 10);

    /* No digits were consumed. */
    if (end == p)
        return false;

    /* The number must be followed by whitespace, end of string, or '?'. */
    if (*end != ' ' && *end != '\0' && *end != '?')
        return false;

    /* Reject values that do not fit in an int. */
    if (val < INT_MIN || val > INT_MAX)
        return false;

    *out = (int)val;
    *pp = end;
    return true;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Must begin with the expected prefix. */
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t len = strlen(question);

    /* Must end with '?' and have content after the prefix. */
    if (len <= prefix_len || question[len - 1] != '?')
        return false;

    /* Strip the trailing '?' into a mutable, NUL-terminated buffer. */
    size_t body_len = len - prefix_len - 1;
    char *body = malloc(body_len + 1);
    if (body == NULL)
        return false;

    memcpy(body, question + prefix_len, body_len);
    body[body_len] = '\0';

    const char *p = body;
    int current = 0;

    /* First operand. */
    if (!parse_number(&p, &current)) {
        free(body);
        return false;
    }

    /* Remaining "operation operand" pairs, evaluated left-to-right. */
    while (*p != '\0') {
        while (*p == ' ')
            p++;

        if (strncmp(p, "plus", 4) == 0) {
            if (p[4] != ' ' && p[4] != '\0') { free(body); return false; }
            p += 4;
            int operand = 0;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            current += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            if (p[5] != ' ' && p[5] != '\0') { free(body); return false; }
            p += 5;
            int operand = 0;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            current -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            if (p[10] != ' ' && p[10] != '\0') { free(body); return false; }
            p += 10;
            while (*p == ' ')
                p++;
            if (strncmp(p, "by", 2) != 0) { free(body); return false; }
            if (p[2] != ' ' && p[2] != '\0') { free(body); return false; }
            p += 2;
            int operand = 0;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            current *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            if (p[7] != ' ' && p[7] != '\0') { free(body); return false; }
            p += 7;
            while (*p == ' ')
                p++;
            if (strncmp(p, "by", 2) != 0) { free(body); return false; }
            if (p[2] != ' ' && p[2] != '\0') { free(body); return false; }
            p += 2;
            int operand = 0;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            if (operand == 0) { free(body); return false; }
            current /= operand;
        } else {
            /* Unknown operation or malformed syntax. */
            free(body);
            return false;
        }
    }

    *result = current;
    free(body);
    return true;
}
