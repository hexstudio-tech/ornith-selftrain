## Analysis

I need to implement `answer()` that parses a math word problem and evaluates it left-to-right. My approach:

1. Validate the question starts with `"What is "` and ends with `"?"`
2. Parse the first number
3. Loop reading `operator → operand` pairs, applying each left-to-right
4. Return `false` for any malformed input (bad operators, missing operands, junk, etc.)

Key details:
- Support negative numbers and leading `-`
- `"multiplied by"` / `"divided by"` are two-word operators
- Guard against division by zero (crash) and NULL pointers

## Implementation

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

static void skip_spaces(const char **p)
{
    while (**p == ' ')
        (*p)++;
}

static bool parse_number(const char **p, long *out)
{
    long sign = 1;

    if (**p == '-') {
        sign = -1;
        (*p)++;
    } else if (**p == '+') {
        (*p)++;
    }

    if (!isdigit((unsigned char)**p))
        return false;

    long value = 0;
    while (isdigit((unsigned char)**p)) {
        value = value * 10 + (**p - '0');
        (*p)++;
    }

    *out = value * sign;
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

    size_t len = strlen(question);
    if (len < prefix_len + 2)
        return false;
    if (question[len - 1] != '?')
        return false;

    const char *p = question + prefix_len;

    long value;
    if (!parse_number(&p, &value))
        return false;

    while (1) {
        skip_spaces(&p);
        if (*p == '?' || *p == '\0')
            break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            if (operand == 0)
                return false;
            value /= operand;
        } else {
            return false;
        }
    }

    *result = (int)value;
    return true;
}
```

The header (`wordy.h`) already declares the correct signature, so no changes are needed there.