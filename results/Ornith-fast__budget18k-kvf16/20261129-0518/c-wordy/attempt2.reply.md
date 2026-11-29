The error is that `strdup` is a POSIX function not declared in strict C mode. I'll replace it with a manual string copy to keep the code portable without relying on feature test macros.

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

    size_t len = strlen(question);
    char *copy = malloc(len + 1);
    if (!copy)
    {
        return false;
    }
    strcpy(copy, question);

    /* The question must end with a '?'. */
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

The only change is replacing `strdup(question)` with a portable manual copy using `malloc`/`strcpy`, which avoids the implicit-declaration error. The header `wordy.h` needs no changes.