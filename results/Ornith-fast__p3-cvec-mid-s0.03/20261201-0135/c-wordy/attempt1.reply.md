# Analysis

I'll implement a tokenizer-based parser. The approach:
1. Validate the `What is ... ?` format
2. Tokenize the expression (numbers and operators)
3. Verify the grammar: `number (op number)*` where operators are `plus`, `minus`, `multiplied by`, `divided by`
4. Evaluate left-to-right

```c
path/to/wordy.c
```

```c
#include "wordy.h"

#include <ctype.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>

static bool parse_number(const char *s, long *value) {
    if (!s || *s == '\0')
        return false;

    const char *p = s;
    if (*p == '-' || *p == '+')
        p++;
    if (*p == '\0')
        return false;

    for (const char *q = p; *q; ++q) {
        if (!isdigit((unsigned char)*q))
            return false;
    }

    errno = 0;
    char *end = NULL;
    long v = strtol(s, &end, 10);
    if (errno != 0)
        return false;
    if (*end != '\0')
        return false;

    *value = v;
    return true;
}

bool answer(const char *question, int *result) {
    if (!question || !result)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    size_t q_len = strlen(question);
    if (q_len < prefix_len)
        return false;
    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    const char *expr = question + prefix_len;
    size_t expr_len = strlen(expr);

    while (expr_len > 0 && isspace((unsigned char)expr[expr_len - 1]))
        expr_len--;

    if (expr_len == 0 || expr[expr_len - 1] != '?')
        return false;

    char *buf = malloc(expr_len + 1);
    if (!buf)
        return false;
    memcpy(buf, expr, expr_len);
    buf[expr_len] = '\0';

    char *tokens[2048];
    int ntokens = 0;
    char *saveptr = NULL;
    char *tok = strtok_r(buf, " ", &saveptr);
    while (tok && ntokens < 2048) {
        tokens[ntokens++] = tok;
        tok = strtok_r(NULL, " ", &saveptr);
    }

    bool ok = false;
    if (ntokens > 0) {
        long acc;
        if (!parse_number(tokens[0], &acc)) {
            ok = false;
        } else {
            ok = true;
            int i = 1;
            while (ok && i < ntokens) {
                const char *op = tokens[i];

                if (strcmp(op, "plus") == 0 || strcmp(op, "minus") == 0) {
                    if (i + 1 >= ntokens) { ok = false; break; }
                    long rhs;
                    if (!parse_number(tokens[i + 1], &rhs)) { ok = false; break; }
                    if (strcmp(op, "plus") == 0)
                        acc = acc + rhs;
                    else
                        acc = acc - rhs;
                    i += 2;
                } else if (strcmp(op, "multiplied") == 0 ||
                           strcmp(op, "divided") == 0) {
                    if (i + 2 >= ntokens) { ok = false; break; }
                    if (strcmp(tokens[i + 1], "by") != 0) { ok = false; break; }
                    long rhs;
                    if (!parse_number(tokens[i + 2], &rhs)) { ok = false; break; }
                    if (strcmp(op, "multiplied") == 0) {
                        acc = acc * rhs;
                    } else {
                        if (rhs == 0) { ok = false; break; }
                        acc = acc / rhs;
                    }
                    i += 3;
                } else {
                    ok = false;
                    break;
                }
            }
        }
    }

    free(buf);

    if (ok) {
        *result = (int)acc;
        return true;
    }
    return false;
}
```

## Key design points

- **Format validation**: Must start with `"What is "` and end with `?` (trailing whitespace before `?` is tolerated). Anything else (non-math questions, missing pieces) returns `false`.
- **Tokenizing**: Splits on spaces. Multi-word operators (`multiplied by`, `divided by`) are handled by checking the `by` keyword.
- **Grammar enforcement**: First token must be a number, then alternating `operator number` pairs. Missing operands (`What is 1 plus plus 2?`, `What is 5 plus?`) and unknown operations (`cubed`) are rejected.
- **Number parsing**: Uses `strtol` with full-string validation, rejecting partial numbers, bare signs, and overflow.
- **Evaluation**: Left-to-right, ignoring standard order of operations (e.g. `3 plus 2 multiplied by 3` = 15). Division truncates toward zero; division by zero returns `false`.