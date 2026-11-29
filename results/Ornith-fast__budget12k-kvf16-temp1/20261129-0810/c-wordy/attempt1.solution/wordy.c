#include "wordy.h"

#include <ctype.h>
#include <stdlib.h>
#include <string.h>

static void skip_ws(const char **ptr)
{
    while (**ptr == ' ' || **ptr == '\t')
        (*ptr)++;
}

/* Parse a (possibly negative, multi-digit) integer starting at *ptr.
 * Advances *ptr past the parsed number. Returns false on failure. */
static bool parse_int(const char **ptr, int *out)
{
    skip_ws(ptr);

    char *end;
    long value = strtol(*ptr, &end, 10);

    /* No digits were parsed. */
    if (end == *ptr)
        return false;

    /* Reject things like "5abc". */
    if (isalpha((unsigned char)end[0]))
        return false;

    *out = (int)value;
    *ptr = end;
    return true;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    if (strncmp(question, "What is ", 8) != 0)
        return false;

    const char *ptr = question + 8;

    int current;
    if (!parse_int(&ptr, &current))
        return false;

    while (1)
    {
        skip_ws(&ptr);

        /* End of expression (possibly a trailing '?'). */
        if (*ptr == '\0' || *ptr == '?')
            break;

        if (strncmp(ptr, "plus", 4) == 0)
        {
            int next;
            ptr += 4;
            if (!parse_int(&ptr, &next))
                return false;
            current += next;
        }
        else if (strncmp(ptr, "minus", 5) == 0)
        {
            int next;
            ptr += 5;
            if (!parse_int(&ptr, &next))
                return false;
            current -= next;
        }
        else if (strncmp(ptr, "multiplied", 10) == 0)
        {
            ptr += 10;
            if (strncmp(ptr, " by", 3) != 0)
                return false;
            ptr += 3;
            int next;
            if (!parse_int(&ptr, &next))
                return false;
            current *= next;
        }
        else if (strncmp(ptr, "divided", 7) == 0)
        {
            ptr += 7;
            if (strncmp(ptr, " by", 3) != 0)
                return false;
            ptr += 3;
            int next;
            if (!parse_int(&ptr, &next))
                return false;
            if (next == 0)
                return false;
            current /= next;
        }
        else
        {
            /* Unknown operation or malformed syntax. */
            return false;
        }
    }

    /* Allow a single trailing '?'. */
    if (*ptr == '?')
        ptr++;

    if (*ptr != '\0')
        return false;

    *result = current;
    return true;
}
