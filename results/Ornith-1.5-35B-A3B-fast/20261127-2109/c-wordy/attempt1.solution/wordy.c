#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    /* Must begin with "What is " and end with "?" */
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t len = strlen(question);
    if (len < prefix_len + 2 || question[len - 1] != '?')
        return false;

    /* Copy the text between the prefix and the trailing '?'. */
    size_t content_len = len - prefix_len - 1;
    char *content = malloc(content_len + 1);
    if (content == NULL)
        return false;
    memcpy(content, question + prefix_len, content_len);
    content[content_len] = '\0';

    /* Split the content into whitespace-separated tokens. */
    char *tokens[128];
    int ntok = 0;
    char *tok = strtok(content, " ");
    while (tok != NULL && ntok < 128) {
        tokens[ntok++] = tok;
        tok = strtok(content, " ");
    }

    bool ok = false;
    long value = 0;

    if (ntok >= 1) {
        char *endptr;
        long first = strtol(tokens[0], &endptr, 10);
        if (*endptr == '\0' && endptr != tokens[0]) {
            value = first;
            int i = 1;
            ok = true;
            while (ok && i < ntok) {
                if (strcmp(tokens[i], "plus") == 0) {
                    if (i + 1 >= ntok) { ok = false; break; }
                    char *ep;
                    long n = strtol(tokens[i + 1], &ep, 10);
                    if (*ep != '\0' || ep == tokens[i + 1]) { ok = false; break; }
                    value += n;
                    i += 2;
                } else if (strcmp(tokens[i], "minus") == 0) {
                    if (i + 1 >= ntok) { ok = false; break; }
                    char *ep;
                    long n = strtol(tokens[i + 1], &ep, 10);
                    if (*ep != '\0' || ep == tokens[i + 1]) { ok = false; break; }
                    value -= n;
                    i += 2;
                } else if (strcmp(tokens[i], "multiplied") == 0) {
                    if (i + 2 >= ntok) { ok = false; break; }
                    if (strcmp(tokens[i + 1], "by") != 0) { ok = false; break; }
                    char *ep;
                    long n = strtol(tokens[i + 2], &ep, 10);
                    if (*ep != '\0' || ep == tokens[i + 2]) { ok = false; break; }
                    value *= n;
                    i += 3;
                } else if (strcmp(tokens[i], "divided") == 0) {
                    if (i + 2 >= ntok) { ok = false; break; }
                    if (strcmp(tokens[i + 1], "by") != 0) { ok = false; break; }
                    char *ep;
                    long n = strtol(tokens[i + 2], &ep, 10);
                    if (*ep != '\0' || ep == tokens[i + 2]) { ok = false; break; }
                    if (n == 0) { ok = false; break; }
                    value /= n;
                    i += 3;
                } else {
                    ok = false;
                }
            }
        }
    }

    free(content);

    if (ok)
        *result = (int)value;
    else
        *result = 0;

    return ok;
}
