#include "wordy.h"

#include <string.h>
#include <stdlib.h>

static bool match_word(const char **pp, const char *word)
{
    size_t len = strlen(word);
    if (strncmp(*pp, word, len) != 0)
        return false;
    if ((*pp)[len] != ' ')
        return false;
    *pp += len;
    return true;
}

static bool parse_number(const char **pp, int *out)
{
    const char *p = *pp;

    while (*p == ' ')
        p++;

    if (*p == '\0')
        return false;

    int sign = 1;
    if (*p == '-') {
        sign = -1;
        p++;
    } else if (*p == '+') {
        p++;
    }

    if (!*p || *p < '0' || *p > '9')
        return false;

    long val = 0;
    while (*p >= '0' && *p <= '9') {
        val = val * 10 + (*p - '0');
        p++;
    }

    *out = (int)(sign * val);
    *pp = p;
    return true;
}

bool answer(const char *question, int *result)
{
    const char *prefix = "What is ";
    size_t plen = strlen(prefix);
    if (strncmp(question, prefix, plen) != 0)
        return false;

    const char *s = question + plen;
    size_t slen = strlen(s);
    if (slen == 0 || s[slen - 1] != '?')
        return false;

    char *buf = malloc(slen);
    if (!buf)
        return false;
    memcpy(buf, s, slen - 1);
    buf[slen - 1] = '\0';

    const char *p = buf;

    int value;
    if (!parse_number(&p, &value)) {
        free(buf);
        return false;
    }

    int acc = value;

    while (*p) {
        while (*p == ' ')
            p++;
        if (*p == '\0')
            break;

        if (match_word(&p, "plus")) {
            int n;
            if (!parse_number(&p, &n)) {
                free(buf);
                return false;
            }
            acc += n;
        } else if (match_word(&p, "minus")) {
            int n;
            if (!parse_number(&p, &n)) {
                free(buf);
                return false;
            }
            acc -= n;
        } else if (match_word(&p, "multiplied")) {
            while (*p == ' ')
                p++;
            int n;
            if (!match_word(&p, "by")) {
                free(buf);
                return false;
            }
            if (!parse_number(&p, &n)) {
                free(buf);
                return false;
            }
            acc *= n;
        } else if (match_word(&p, "divided")) {
            while (*p == ' ')
                p++;
            int n;
            if (!match_word(&p, "by")) {
                free(buf);
                return false;
            }
            if (!parse_number(&p, &n)) {
                free(buf);
                return false;
            }
            acc /= n;
        } else {
            free(buf);
            return false;
        }
    }

    *result = acc;
    free(buf);
    return true;
}
