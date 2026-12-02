#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t plen = strlen(prefix);
    size_t qlen = strlen(question);

    /* Must begin with "What is " and end with "?" and contain at least one digit. */
    if (qlen < plen + 2 || strncmp(question, prefix, plen) != 0 ||
        question[qlen - 1] != '?') {
        return false;
    }

    /* Copy the inner content (between "What is " and "?") into a mutable buffer. */
    char buf[512];
    size_t clen = qlen - plen - 1; /* drop trailing '?' */
    if (clen >= sizeof(buf)) {
        return false;
    }
    memcpy(buf, question + plen, clen);
    buf[clen] = '\0';

    /* Tokenize by spaces. */
    char *tokens[128];
    int ntok = 0;
    for (char *tok = strtok(buf, " "); tok != NULL && ntok < 128;
         tok = strtok(NULL, " ")) {
        tokens[ntok++] = tok;
    }

    if (ntok == 0) {
        return false;
    }

    /* First token must be a number. */
    char *end;
    long value = strtol(tokens[0], &end, 10);
    if (end == tokens[0] || *end != '\0') {
        return false;
    }

    long acc = value;
    int i = 1;

    while (i < ntok) {
        if (strcmp(tokens[i], "plus") == 0) {
            if (i + 1 >= ntok) return false;
            char *e2;
            long v = strtol(tokens[i + 1], &e2, 10);
            if (e2 == tokens[i + 1] || *e2 != '\0') return false;
            acc += v;
            i += 2;
        } else if (strcmp(tokens[i], "minus") == 0) {
            if (i + 1 >= ntok) return false;
            char *e2;
            long v = strtol(tokens[i + 1], &e2, 10);
            if (e2 == tokens[i + 1] || *e2 != '\0') return false;
            acc -= v;
            i += 2;
        } else if (strcmp(tokens[i], "multiplied") == 0) {
            if (i + 2 >= ntok || strcmp(tokens[i + 1], "by") != 0) return false;
            char *e2;
            long v = strtol(tokens[i + 2], &e2, 10);
            if (e2 == tokens[i + 2] || *e2 != '\0') return false;
            acc *= v;
            i += 3;
        } else if (strcmp(tokens[i], "divided") == 0) {
            if (i + 2 >= ntok || strcmp(tokens[i + 1], "by") != 0) return false;
            char *e2;
            long v = strtol(tokens[i + 2], &e2, 10);
            if (e2 == tokens[i + 2] || *e2 != '\0') return false;
            if (v == 0) return false;
            acc /= v;
            i += 3;
        } else {
            /* Unsupported operation or invalid syntax. */
            return false;
        }
    }

    *result = (int)acc;
    return true;
}
