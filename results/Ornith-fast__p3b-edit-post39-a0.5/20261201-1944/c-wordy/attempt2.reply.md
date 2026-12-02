The linker error `undefined reference to 'answer'` means the object file containing `answer` wasn't produced/linked — i.e. `wordy.c` didn't actually provide the symbol (the original file was just `#include "wordy.h"`). The fix is to supply a correct, self-contained implementation of `answer` in `wordy.c`. The header is already correct, so I only need to rewrite `wordy.c`.

Here is a clean, robust tokenizer-based parser that handles all iterations (bare numbers, all four operations, negatives/large numbers, left-to-right evaluation) and rejects unsupported operations, non-math questions, and malformed syntax.

path/wordy.c
```c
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
```

path/wordy.h
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

**Why this fixes the error:** The original `wordy.c` only contained `#include "wordy.h"`, so no `answer` symbol existed to link against — hence `undefined reference to 'answer'`. This version defines `answer` with the exact signature declared in `wordy.h`, so the linker will now resolve it.

**Behavior summary:**
- Validates the `"What is … ?"` shape (rejects `"Who is the President…"`).
- Parses the leading integer, then applies `plus` / `minus` / `multiplied by` / `divided by` left-to-right.
- Rejects unsupported ops (`cubed`), missing `by` (`multiplied 5`), dangling/missing operands (`1 plus plus 2`, `5 plus`, `plus 5`), and division by zero.