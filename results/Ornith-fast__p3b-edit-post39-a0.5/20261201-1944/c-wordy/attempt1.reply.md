Looking at this task, I need to implement a parser for math word problems. Let me analyze the requirements:

- Recognize the "What is ... ?" format
- Parse numbers (including negatives and large numbers)
- Handle 4 operations: `plus`, `minus`, `multiplied by`, `divided by`
- Evaluate left-to-right (ignoring standard order of operations)
- Reject invalid questions, unsupported operations, and malformed syntax

I'll use a tokenization approach: extract the content between "What is " and "?", split by spaces into tokens, then validate and evaluate.

path/to/file
```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>

bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t plen = strlen(prefix);
    size_t qlen = strlen(question);

    /* Must start with "What is " and end with "?" and have at least one digit */
    if (qlen < plen + 2 || strncmp(question, prefix, plen) != 0 ||
        question[qlen - 1] != '?') {
        return false;
    }

    /* Copy the content between "What is " and "?" into a mutable buffer */
    char buf[512];
    size_t clen = qlen - plen - 1;
    if (clen >= sizeof(buf)) {
        return false;
    }
    memcpy(buf, question + plen, clen);
    buf[clen] = '\0';

    /* Tokenize by whitespace */
    char *tokens[128];
    int nt = 0;
    char *tok = strtok(buf, " ");
    while (tok != NULL) {
        if (nt < 128) {
            tokens[nt++] = tok;
        }
        tok = strtok(NULL, " ");
    }

    if (nt == 0) {
        return false;
    }

    /* Parse the first number */
    char *ep;
    long value = strtol(tokens[0], &ep, 10);
    if (ep == tokens[0] || *ep != '\0') {
        return false;
    }

    int current = (int)value;
    int i = 1;

    while (i < nt) {
        if (strcmp(tokens[i], "plus") == 0) {
            if (i + 1 >= nt) return false;
            char *ep2;
            long v = strtol(tokens[i + 1], &ep2, 10);
            if (ep2 == tokens[i + 1] || *ep2 != '\0') return false;
            current += (int)v;
            i += 2;
        } else if (strcmp(tokens[i], "minus") == 0) {
            if (i + 1 >= nt) return false;
            char *ep2;
            long v = strtol(tokens[i + 1], &ep2, 10);
            if (ep2 == tokens[i + 1] || *ep2 != '\0') return false;
            current -= (int)v;
            i += 2;
        } else if (strcmp(tokens[i], "multiplied") == 0) {
            if (i + 2 >= nt) return false;
            if (strcmp(tokens[i + 1], "by") != 0) return false;
            char *ep2;
            long v = strtol(tokens[i + 2], &ep2, 10);
            if (ep2 == tokens[i + 2] || *ep2 != '\0') return false;
            current *= (int)v;
            i += 3;
        } else if (strcmp(tokens[i], "divided") == 0) {
            if (i + 2 >= nt) return false;
            if (strcmp(tokens[i + 1], "by") != 0) return false;
            char *ep2;
            long v = strtol(tokens[i + 2], &ep2, 10);
            if (ep2 == tokens[i + 2] || *ep2 != '\0') return false;
            if (v == 0) return false;
            current /= (int)v;
            i += 3;
        } else {
            return false; /* unsupported operation / invalid syntax */
        }
    }

    *result = current;
    return true;
}
```

**How it works:**

1. **Format validation** — The question must start with `"What is "` and end with `"?"`; otherwise it's rejected (catches non-math questions like *"Who is the President..."*).

2. **Tokenization** — The inner content is copied into a buffer (dropping the `?`) and split on spaces into tokens, so `"What is 5 plus 13 plus 6?"` becomes `["5", "plus", "13", "plus", "6"]`.

3. **Evaluation** — The first token must be a valid number. Then, in a loop, each operation token is matched against `plus`, `minus`, `multiplied by`, or `divided by`, followed by another valid number. Operations are applied immediately left-to-right, giving `3 plus 2 multiplied by 3 = 15`.

4. **Error handling** — 
   - `"52 cubed"` → `cubed` matches no operation → `false`
   - `"1 plus plus 2"` → after `plus`, the next token `plus` isn't a number → `false`
   - `multiplied`/`divided` require the `by` keyword; `"3 plus 2 multiply 3"` → `false`
   - Division by zero → `false`

This satisfies all iterations: bare numbers, all four operations, negative/large numbers, sequential left-to-right evaluation, and all error cases.