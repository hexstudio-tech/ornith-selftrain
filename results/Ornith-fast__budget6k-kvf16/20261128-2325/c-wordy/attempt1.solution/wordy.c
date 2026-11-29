#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Must start with "What is " */
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t len = strlen(question);

    /* Must end with '?' and have at least one character of content */
    if (len < prefix_len + 2 || question[len - 1] != '?')
        return false;

    /* Extract the content between "What is " and "?" */
    size_t content_len = len - prefix_len - 1; /* exclude trailing '?' */
    char *copy = malloc(content_len + 1);
    if (copy == NULL)
        return false;
    memcpy(copy, question + prefix_len, content_len);
    copy[content_len] = '\0';

    /* Tokenize on spaces, null-terminating each token in place */
    char *tokens[128];
    int ntokens = 0;
    char *p = copy;
    while (*p)
    {
        while (*p == ' ')
            p++;
        if (!*p)
            break;
        if (ntokens < 128)
            tokens[ntokens++] = p;
        while (*p && *p != ' ')
            p++;
        if (*p == ' ')
        {
            *p = '\0';
            p++;
        }
    }

    bool ok = false;

    if (ntokens > 0)
    {
        char *end;
        long value = strtol(tokens[0], &end, 10);
        if (*end == '\0')
        {
            int cur = (int)value;
            int i = 1;
            ok = true;

            while (i < ntokens)
            {
                if (strcmp(tokens[i], "plus") == 0)
                {
                    if (i + 1 >= ntokens) { ok = false; break; }
                    long v = strtol(tokens[i + 1], &end, 10);
                    if (*end != '\0') { ok = false; break; }
                    cur += (int)v;
                    i += 2;
                }
                else if (strcmp(tokens[i], "minus") == 0)
                {
                    if (i + 1 >= ntokens) { ok = false; break; }
                    long v = strtol(tokens[i + 1], &end, 10);
                    if (*end != '\0') { ok = false; break; }
                    cur -= (int)v;
                    i += 2;
                }
                else if (strcmp(tokens[i], "multiplied") == 0)
                {
                    if (i + 2 >= ntokens || strcmp(tokens[i + 1], "by") != 0)
                    { ok = false; break; }
                    long v = strtol(tokens[i + 2], &end, 10);
                    if (*end != '\0') { ok = false; break; }
                    cur *= (int)v;
                    i += 3;
                }
                else if (strcmp(tokens[i], "divided") == 0)
                {
                    if (i + 2 >= ntokens || strcmp(tokens[i + 1], "by") != 0)
                    { ok = false; break; }
                    long v = strtol(tokens[i + 2], &end, 10);
                    if (*end != '\0') { ok = false; break; }
                    if (v == 0) { ok = false; break; }
                    cur /= (int)v;
                    i += 3;
                }
                else
                {
                    /* Unknown operation (e.g. "cubed") */
                    ok = false;
                    break;
                }
            }

            if (ok)
                *result = cur;
        }
    }

    free(copy);
    return ok;
}
