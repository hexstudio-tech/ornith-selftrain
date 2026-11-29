Looking at this task, I need to implement a math word problem parser that:
1. Strips the "What is..." prefix and "?" suffix
2. Tokenizes the expression
3. Parses a leading number followed by optional (operation, number) pairs, evaluated left-to-right
4. Rejects invalid syntax, unsupported operations, and non-math questions

Here's my implementation:

wordy.c
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result)
{
    if (!question || !result)
    {
        return false;
    }

    char *copy = strdup(question);
    if (!copy)
    {
        return false;
    }

    /* The question must end with a '?'. */
    size_t len = strlen(copy);
    if (len == 0 || copy[len - 1] != '?')
    {
        free(copy);
        return false;
    }
    copy[len - 1] = '\0'; /* strip the trailing '?' */

    /* Tokenize on whitespace. */
    char *tokens[128];
    int count = 0;
    char *token = strtok(copy, " \t\n\r");
    while (token && count < 128)
    {
        tokens[count++] = token;
        token = strtok(NULL, " \t\n\r");
    }

    /* Must start with "What is". */
    if (count < 3 || strcmp(tokens[0], "What") != 0 || strcmp(tokens[1], "is") != 0)
    {
        free(copy);
        return false;
    }

    /* Parse the leading number. */
    char *end;
    long value = strtol(tokens[2], &end, 10);
    if (end == tokens[2] || *end != '\0')
    {
        free(copy);
        return false;
    }

    long current = value;
    int i = 3;
    while (i < count)
    {
        const char *op = tokens[i];
        i++;

        if (strcmp(op, "plus") == 0)
        {
            if (i >= count) { free(copy); return false; }
            char *end2;
            long v = strtol(tokens[i], &end2, 10);
            if (end2 == tokens[i] || *end2 != '\0') { free(copy); return false; }
            current += v;
            i++;
        }
        else if (strcmp(op, "minus") == 0)
        {
            if (i >= count) { free(copy); return false; }
            char *end2;
            long v = strtol(tokens[i], &end2, 10);
            if (end2 == tokens[i] || *end2 != '\0') { free(copy); return false; }
            current -= v;
            i++;
        }
        else if (strcmp(op, "multiplied") == 0)
        {
            if (i >= count || strcmp(tokens[i], "by") != 0) { free(copy); return false; }
            i++;
            if (i >= count) { free(copy); return false; }
            char *end2;
            long v = strtol(tokens[i], &end2, 10);
            if (end2 == tokens[i] || *end2 != '\0') { free(copy); return false; }
            current *= v;
            i++;
        }
        else if (strcmp(op, "divided") == 0)
        {
            if (i >= count || strcmp(tokens[i], "by") != 0) { free(copy); return false; }
            i++;
            if (i >= count) { free(copy); return false; }
            char *end2;
            long v = strtol(tokens[i], &end2, 10);
            if (end2 == tokens[i] || *end2 != '\0') { free(copy); return false; }
            if (v == 0) { free(copy); return false; }
            current /= v;
            i++;
        }
        else
        {
            free(copy);
            return false;
        }
    }

    *result = (int)current;
    free(copy);
    return true;
}
```

The header `wordy.h` is already correct and requires no changes, so I've left it untouched.

Key design points:
- **Tokenization** splits the question on whitespace, after stripping the trailing `?`.
- **Prefix validation** ensures it starts with `What is`; anything else (like "Who is...") fails.
- **Left-to-right evaluation** processes each operation in sequence, so `3 plus 2 multiplied by 3` yields `15`, not `9`.
- **`strtol` with pointer checks** rejects malformed numbers and non-numeric tokens (catching `1 plus plus 2` since `plus` can't parse as a number).
- **Unknown operators** (`cubed`) fall through to the `else` branch and return `false`.
- **Division by zero** is explicitly rejected to avoid undefined behavior.