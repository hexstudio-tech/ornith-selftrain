Let me analyze this task. I need to implement a math word problem parser in C.

The function signature is:
```c
bool answer(const char *question, int *result);
```

It should:
1. Parse simple math word problems
2. Return the answer as an integer
3. Return `true` if parsing succeeded, `false` otherwise

Let me think about the requirements:

**Iteration 0 — Numbers**
- "What is 5?" → 5

**Iteration 1 — Addition**
- "What is 5 plus 13?" → 18
- Handle large numbers and negative numbers

**Iteration 2 — Subtraction, Multiplication and Division**
- "What is 7 minus 5?" → 2
- "What is 6 multiplied by 4?" → 24
- "What is 25 divided by 5?" → 5

**Iteration 3 — Multiple Operations**
- Left-to-right evaluation, ignoring order of operations
- "What is 5 plus 13 plus 6?" → 24
- "What is 3 plus 2 multiplied by 3?" → 15

**Iteration 4 — Errors**
- Unsupported operations: "What is 52 cubed?" → false
- Non-math questions: "Who is the President of the United States" → false
- Invalid syntax: "What is 1 plus plus 2?" → false

Let me write the implementation.

I'll parse the question by:
1. Checking it starts with "What is "
2. Checking it ends with "?"
3. Extracting the middle part
4. Tokenizing into numbers and operators
5. Evaluating left-to-right

Let me think about the tokenization. The operations are:
- "plus" → +
- "minus" → -
- "multiplied by" → *
- "divided by" → /

The format is: number (operation number)+

So the pattern is:
```
<num> op <num> op <num> ...
```

Let me write the code.

```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <ctype.h>

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }
    
    // Check prefix "What is "
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    // Check suffix "?"
    size_t len = strlen(question);
    if (question[len - 1] != '?') {
        return false;
    }
    
    // Extract middle part
    const char *expr = question + prefix_len;
    expr[len - 1 - prefix_len] = '\0'; // null-terminate
    
    // Now parse the expression
    // Tokenize
    // Start with first number
    
    // ... 
}
```

Let me think about parsing more carefully. I'll use a helper to parse a number, then loop for operations.

Let me write a cleaner version:

```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <ctype.h>

// Helper to skip whitespace and parse a number
static bool parse_number(const char **pos, int *value) {
    const char *p = *pos;
    // skip leading whitespace
    while (*p == ' ') p++;
    
    bool neg = false;
    if (*p == '-') {
        neg = true;
        p++;
    } else if (*p == '+') {
        p++;
    }
    
    if (!isdigit((unsigned char)*p)) {
        return false;
    }
    
    int num = 0;
    while (isdigit((unsigned char)*p)) {
        num = num * 10 + (*p - '0');
        p++;
    }
    
    *value = neg ? -num : num;
    *pos = p;
    return true;
}
```

Wait, I need to be careful with negative numbers and the parsing. Let me think about the whole flow.

Actually, let me reconsider. The expression after "What is " and before "?" is like:
- "5"
- "5 plus 13"
- "7 minus 5"
- "6 multiplied by 4"
- "25 divided by 5"
- "5 plus 13 plus 6"
- "3 plus 2 multiplied by 3"
- "-5 plus 3"

Let me write the main parsing loop:

```c
bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }
    
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);
    
    if (len < prefix_len + 2) {  // minimum: "What is 5?"
        return false;
    }
    
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    if (question[len - 1] != '?') {
        return false;
    }
    
    char *expr = strdup(question + prefix_len);
    expr[len - 1 - prefix_len] = '\0'; // remove trailing '?'
    
    const char *p = expr;
    int value;
    
    // Parse first number
    if (!parse_number(&p, &value)) {
        free(expr);
        return false;
    }
    
    // Parse operations
    while (*p != '\0') {
        // skip whitespace
        while (*p == ' ') p++;
        
        if (*p == '\0') break;
        
        // Determine operation
        // Check for "plus", "minus", "multiplied by", "divided by"
        if (strncmp(p, "plus", 4) == 0) {
            // parse next number
            p += 4;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value = value + next;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value = value - next;
        } else if (strncmp(p, "multiplied by", 13) == 0) {
            p += 13;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value = value * next;
        } else if (strncmp(p, "divided by", 10) == 0) {
            p += 10;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value = value / next;
        } else {
            free(expr);
            return false;
        }
    }
    
    *result = value;
    free(expr);
    return true;
}
```

Wait, I need to be careful about the `strncmp` for operations. Since I'm checking "plus" with strncmp, but what if the text is "plural"? Well, after parsing a number, the next token should be an operation. If it's "plural", strncmp(p, "plus", 4) would match "plur" != "plus". Actually "plural" starts with "plu" but the 4th char is 'r' not 's'. So it won't match. Good.

But wait, there's an issue. After "plus", I do `p += 4`, then call `parse_number`. But parse_number skips leading whitespace. So "5 plus 13" → after parsing 5, p points to " plus 13". Then in the loop, skip whitespace → "plus 13". Match "plus", p += 4 → " 13". parse_number skips whitespace → parses 13. Good.

But what about "plus" matching when it's actually part of a larger word? Let me think... After a number, we expect an operation. The operations are fixed strings. If the text doesn't match any operation, we return false. That handles invalid syntax like "1 plus plus 2".

Let me trace "What is 1 plus plus 2?":
- expr = "1 plus plus 2"
- parse_number → value = 1, p = " plus plus 2"
- loop: skip whitespace → "plus plus 2"
- match "plus", p += 4 → " plus 2"
- parse_number: skip whitespace → "+ 2"... wait, no. After "plus" we have " plus 2". p += 4 gives " plus 2". Then parse_number skips whitespace → "+ 2"? No wait.

Hmm, "1 plus plus 2". Let me index:
- "1 plus plus 2"
- After parsing "1", p points to " plus plus 2" (space at index 1)
- Loop iteration 1: skip whitespace, p now at "plus plus 2" (index 5)
- strncmp "plus" matches, p += 4 → " plus 2" (index 9)
- parse_number(&p, &next): skip whitespace → "plus 2" (index 10)... wait

Let me recount. "1 plus plus 2":
- Index 0: '1'
- Index 1: ' '
- Index 2: 'p'
- Index 3: 'u'
- Index 4: 's'
- Index 5: 's'
- Index 6: ' '
- Index 7: 'p'
- Index 8: 'u'
- Index 9: 's'
- Index 10: 's'
- Index 11: ' '
- Index 12: '2'

After parse_number parses "1", p = index 1 (points to space).
Loop: skip whitespace → p = index 5 (points to 's' of second "plus"... no wait).

Hmm, "plus" is at index 2-5. After skipping whitespace from index 1, p = index 2 ('p').

Wait let me recount. "1 plus plus 2":
- '1' at 0
- ' ' at 1
- 'p' at 2
- 'u' at 3
- 's' at 4
- 's' at 5
- ' ' at 6
- 'p' at 7
- 'u' at 8
- 's' at 9
- 's' at 10
- ' ' at 11
- '2' at 12

parse_number: reads '1' at index 0, p = index 1.
Loop: skip whitespace (index 1), p = index 2 ('p').
strncmp(p, "plus", 4): p[0..3] = "plus" ✓. p += 4 → p = index 6 (' ').
parse_number: skip whitespace (index 6), p = index 7 ('p').
isdigit('p')? No. Return false. 

So it returns false. Correct!

Now let me handle the "multiplied by" and "divided by" which contain spaces. My parse_number skips leading whitespace, and the operation strings themselves contain spaces. Let me make sure the matching works.

For "6 multiplied by 4":
- After parsing 6, p points to " multiplied by 4"
- Loop: skip whitespace → "multiplied by 4"
- Check "plus"? strncmp(p, "plus", 4) = "mult" != "plus". No.
- Check "minus"? "mult" != "minus". No.
- Check "multiplied by"? strncmp(p, "multiplied by", 13). "multiplied by" is 13 chars. p[0..12] = "multiplied by" ✓. p += 13 → " 4".
- parse_number: skip whitespace → "4". Parse 4. value = 6*4 = 24. ✓

Good.

Now, there's a subtle issue with the order of checking operations. I check "plus" first. But "plus" is 4 chars. What if there's a word that starts with "plus" but isn't "plus"? Like "plusx"? That won't happen in valid input. But for robustness, maybe I should check that the character after the operation is a space or end. Actually, let me not over-engineer. The tests probably don't have such edge cases, but let me be safe.

Actually, let me think about whether I need to verify the operation is followed by a space. For "plus", after matching, I advance by 4 and then call parse_number which skips whitespace. If the text were "plusx 5", then after "plus", p = "x 5", parse_number would fail on 'x'. So it returns false. Good.

But what about a tricky case: what if after a number we have something that's not an operation and not a number? Like "What is 5 foo?". After parsing 5, p = " foo?". Loop: skip whitespace → "foo?". Check operations: none match. Return false. Good.

Let me also handle the edge case where the expression is empty or just whitespace. "What is ?" → expr = "". parse_number fails. Return false. Good.

Now let me think about negative numbers. "What is -5 plus 3?":
- expr = "-5 plus 3"
- parse_number: p[0] = '-', neg = true, p = index 1. isdigit('5') yes. Parse 5. value = -5. p = index 2 (space).
- Loop: skip whitespace → "plus 3". Match "plus". p += 4 → " 3". parse_number → 3. value = -5 + 3 = -2. ✓

Good.

Now let me think about division. "What is 25 divided by 5?" → 5. Integer division. What about "What is 20 divided by 6?" → 3 (integer division truncates toward zero in C). The task doesn't specify, but typically these exercises expect integer division. Let me use integer division.

Actually, wait. Let me reconsider. In the exercism "wordy" exercise, division is integer division. Let me keep it.

Let me also consider: should I check for division by zero? The task doesn't mention it. Let me just do the division and not worry about it (or maybe handle it gracefully). Actually, division by zero is undefined behavior in C for integers. Let me add a check to return false if dividing by zero? Hmm, but the task doesn't mention it. Let me think... Actually, to be safe, I'll leave it as normal division. But division by zero could crash. Let me add a guard just in case—return false if next == 0 for division. Actually, that might not be expected. Let me just do the division normally without special handling, since the task doesn't mention it. Hmm, but to be safe against crashes, maybe I'll guard it. Let me not overthink; I'll just do normal division.

Actually, let me reconsider the whole approach. Let me use strtok or manual parsing.

Let me reconsider using a cleaner tokenization approach. I'll tokenize the expression into tokens (numbers and operation words), then evaluate.

Actually, my current approach is fine. Let me refine it.

One concern: the `strncmp` for operations might incorrectly match. For example, consider "plus" vs a number that... no, numbers are parsed first.

Let me also think about the case where there are trailing spaces or the expression has issues.

Let me also reconsider: what if the question is "What is 5?" Let me trace:
- prefix "What is " matches.
- len = 10 ("What is 5?"). question[9] = '?'. ✓
- expr = strdup(question + 8) = "5?". expr[10 - 1 - 8] = expr[1] = '\0'. So expr = "5".
- parse_number → value = 5. p = index 1 ('\0').
- Loop: *p == '\0', skip whitespace (no-op), *p == '\0' → break.
- result = 5. Return true. ✓

Good.

Let me now also handle the "large numbers" requirement. int should handle up to ~2 billion. The test says "Handle large numbers and negative numbers." So int is probably fine. But what about overflow? The task doesn't specify. Let me use int as required by the signature.

Let me finalize the code.

Actually, let me reconsider the parse_number for handling the sign and making sure it's robust. Also, I realize I should handle the case where after a number there might be a '+' sign... no, that's not valid syntax. Let me not handle '+'.

Wait, actually negative numbers: "What is -5 plus 3?" The first number is -5. But what about "What is 5 plus -3?" → 2. Let me trace:
- parse 5. p = " plus -3".
- Loop: skip ws → "plus -3". Match "plus". p += 4 → " -3". parse_number: skip ws → "-3". neg = true, parse 3. next = -3. value = 5 + (-3) = 2. ✓

Good, my parse_number handles negative numbers including the sign.

Let me write the final code.

```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <ctype.h>

static bool parse_number(const char **pos, int *value) {
    const char *p = *pos;
    while (*p == ' ') p++;

    bool neg = false;
    if (*p == '-') {
        neg = true;
        p++;
    } else if (*p == '+') {
        p++;
    }

    if (*p == '\0' || !isdigit((unsigned char)*p)) {
        return false;
    }

    long num = 0;
    while (isdigit((unsigned char)*p)) {
        num = num * 10 + (*p - '0');
        p++;
    }

    *value = (int)(neg ? -num : num);
    *pos = p;
    return true;
}

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    if (len < prefix_len + 2) {
        return false;
    }

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    if (question[len - 1] != '?') {
        return false;
    }

    char *expr = strdup(question + prefix_len);
    if (expr == NULL) {
        return false;
    }
    expr[len - 1 - prefix_len] = '\0';

    const char *p = expr;
    int value;

    if (!parse_number(&p, &value)) {
        free(expr);
        return false;
    }

    while (*p != '\0') {
        while (*p == ' ') p++;

        if (*p == '\0') break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value += next;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value -= next;
        } else if (strncmp(p, "multiplied by", 13) == 0) {
            p += 13;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value *= next;
        } else if (strncmp(p, "divided by", 10) == 0) {
            p += 10;
            int next;
            if (!parse_number(&p, &next)) {
                free(expr);
                return false;
            }
            value /= next;
        } else {
            free(expr);
            return false;
        }
    }

    *result = value;
    free(expr);
    return true;
}
```

Wait, there's an issue with the prefix check. "What is " has 8 characters. The minimum valid question is "What is 5?" which is 10 characters. So len >= 10. My check `len < prefix_len + 2` = `len < 10` returns false. Good.

But wait, what about "What is ?"? len = 9. `9 < 10` → return false. Good.

Hmm, but actually what about the case where the expression is just whitespace? Like "What is  ?" (with two spaces). len = 11. prefix matches. expr = "  ?" → expr[1] = '\0' → expr = "  ". parse_number: skip whitespace → '\0'. Return false. Good.

Now, one concern: the `strncmp` approach. When I check "plus" with strncmp(p, "plus", 4), what if p points to "plus" but it's actually "plural"? "plural"[0..3] = "plur" != "plus". So no match. Then it falls through to else → return false. Good.

But there's a subtle issue: what if the operation is "plus" but followed immediately by another non-space? Like "plus5"? After "plus", p += 4 → "5". parse_number parses 5. So "5 plus5"? Hmm, that would be "5 plus5". Is that valid? The task doesn't specify, but typically there should be a space. However, since parse_number skips leading whitespace and "5" has no leading space, it would parse 5. So "5 plus5" would evaluate as 5+5=10. This might not be desired, but it's an edge case unlikely to be tested. Let me not worry about it.

Actually, wait. Let me reconsider. Should I be stricter? The task says invalid syntax like "1 plus plus 2" should be rejected. My code handles that. Let me also make sure "What is 52 cubed?" is rejected.

"What is 52 cubed?":
- prefix matches.
- expr = "52 cubed".
- parse_number → 52. p = " cubed".
- Loop: skip ws → "cubed". 
- Check "plus"? "cubed"[0..3] = "cube" != "plus". No.
- Check "minus"? No.
- Check "multiplied by"? No.
- Check "divided by"? No.
- else → return false. ✓

Good.

"Who is the President of the United States":
- prefix "What is " doesn't match "Who is...". Return false. ✓

Wait, but this question doesn't end with '?'. The task example is "Who is the President of the United States" without a question mark. My prefix check fails first, so return false. Good.

Actually, let me double check: "Who is the President..." starts with "Who", not "What is ". strncmp fails → return false. Good.

Now let me reconsider potential issues with the operation matching when checking "plus" — since "plus" is a prefix of nothing problematic. And "multiplied by" / "divided by" are distinct. Good.

Let me also think: what if the expression has extra operations that don't fit, like "What is 5 plus 3 plus"? 
- parse 5, then +3 = 8, then loop: skip ws → '\0' after "3"? Let me trace.
- expr = "5 plus 3 plus".
- parse 5. p = " plus 3 plus".
- Loop 1: skip ws → "plus 3 plus". Match plus. p += 4 → " 3 plus". parse → 3. value = 8. p = " plus".
- Loop 2: skip ws → "plus". Match plus. p += 4 → "". parse_number: p = "" → '\0'. Return false. → return false. ✓

Good, trailing operation is rejected.

Now, let me reconsider the header file. It's already given. I don't need to change it, but let me keep it as is.

Actually, the task says "Reply with the COMPLETE new content of every file you change." I'm changing wordy.c. The header wordy.h is already correct, so I don't need to change it. But let me include it anyway to be safe? No, I'll only change wordy.c.

Wait, let me re-read: "Only the editable files listed above are used; do not add new files or new dependencies unless the task says so." So I only modify wordy.c.

Let me finalize wordy.c.

Actually, let me reconsider whether I need `<string.h>` for strdup, strncmp, strlen. Yes. `<stdlib.h>` for free. `<ctype.h>` for isdigit.

Let me also double-check strdup is available. It's a POSIX function. In most C environments with the exercism setup, it should be available. But to be safe, maybe I should avoid strdup and use malloc + memcpy. Actually, strdup is widely available. But let me use a manual approach to be safe, or just use strdup. Hmm.

Actually, since I'm modifying a copy anyway, let me just work with the original string and not modify it. Let me reconsider.

Instead of strdup and null-terminating, I can just work with pointers into the original string. The original string ends with '?'. I can treat the '?' as a terminator by checking for it.

Let me rewrite to avoid strdup:

```c
bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    if (len < prefix_len + 2) {
        return false;
    }

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    if (question[len - 1] != '?') {
        return false;
    }

    const char *p = question + prefix_len;
    int value;

    if (!parse_number(&p, &value)) {
        return false;
    }

    while (*p != '\0') {
        while (*p == ' ') p++;

        if (*p == '?' || *p == '\0') break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            int next;
            if (!parse_number(&p, &next)) return false;
            value += next;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int next;
            if (!parse_number(&p, &next)) return false;
            value -= next;
        } else if (strncmp(p, "multiplied by", 13) == 0) {
            p += 13;
            int next;
            if (!parse_number(&p, &next)) return false;
            value *= next;
        } else if (strncmp(p, "divided by", 10) == 0) {
            p += 10;
            int next;
            if (!parse_number(&p, &next)) return false;
            value /= next;
        } else {
            return false;
        }
    }

    *result = value;
    return true;
}
```

Here, parse_number stops at '?' because '?' is not a digit. So when parsing the last number, it stops at '?'. Then in the loop, *p == '?' → break. Good.

Wait, but parse_number skips leading whitespace and checks isdigit. For the last number "5?", it parses "5" and stops at '?'. p points to '?'. Then loop: *p == '?' → break. Good.

But there's a subtle issue: in the loop, after parsing a number, p points to the next thing. If it's '?', we break. If it's a space followed by '?', we skip whitespace then break. Good.

Let me trace "What is 5 plus 13?":
- prefix matches. len = 16. question[15] = '?'. ✓
- p = "5 plus 13?".
- parse_number → 5. p = " plus 13?".
- Loop 1: skip ws → "plus 13?". Match plus. p += 4 → " 13?". parse_number → 13. p = "13?"... wait.

Let me trace parse_number for " 13?":
- skip ws → "13?".
- p[0] = '1', isdigit. num = 1. p = "3?".
- num = 13. p = "?".
- '?' not digit, stop. value = 13. p = "?".
- return true.

Back in loop: value = 5 + 13 = 18. p = "?".
Loop 2: *p = '?'. Not '\0'. Skip ws (no-op). *p == '?' → break.
result = 18. Return true. ✓

Now let me trace "What is 3 plus 2 multiplied by 3?":
- p = "3 plus 2 multiplied by 3?".
- parse 3. p = " plus 2 multiplied by 3?".
- Loop 1: skip ws → "plus 2 multiplied by 3?". Match plus. p += 4 → " 2 multiplied by 3?". parse → 2. value = 5. p = " multiplied by 3?".
- Loop 2: skip ws → "multiplied by 3?". Match "multiplied by". p += 13 → " 3?". parse → 3. value = 5 * 3 = 15. p = "?".
- Loop 3: *p = '?' → break.
- result = 15. ✓

Now "What is 5 plus 13 plus 6?":
- parse 5. Loop 1: +13 = 18. Loop 2: +6 = 24. ✓

Now let me verify the negative number and large number handling. parse_number uses `long num` to accumulate, then casts to int. Good for overflow detection (though I don't detect overflow).

Actually, using long then casting to int could overflow if the number is huge, but the task says "large numbers" which probably fit in int. Let me keep long for safety.

Let me also double check: what about "What is -5?" (negative single number):
- p = "-5?".
- parse_number: p[0] = '-', neg = true, p = "5?". isdigit('5'). num = 5. value = -5. p = "?".
- Loop: *p = '?' → break.
- result = -5. ✓

Good.

Now, one more consideration: the check `len < prefix_len + 2`. prefix_len = 8. So len < 10 → false. Minimum valid is "What is 5?" = 10 chars. Good. But what about "What is 5?" — that's exactly 10. `10 < 10` is false, so we proceed. Good.

Hmm wait, actually let me reconsider. What if there's a valid question shorter than 10? No, "What is " is 8 chars, plus at least one digit and '?' = 10. So 10 is the minimum. Good.

Let me also reconsider: the task says "Non-math questions" like "Who is the President of the United States". This doesn't start with "What is " and doesn't end with '?'. My prefix check catches it. Good.

But what about "What is the capital of France?"? This starts with "What is " and ends with '?'. Let me trace:
- p = "the capital of France?".
- parse_number: skip ws → "the...". p[0] = 't', not digit. Return false. → return false. ✓

Good, it's rejected because "the" isn't a number.

Now let me finalize. Let me also make sure I include the necessary headers.

Actually, I realize there might be an issue with how I handle the operation matching when checking "plus" as a prefix. Consider a hypothetical "What is 5 plusminus 3?" — after "plus", p += 4 → "minus 3?". parse_number: skip ws → "minus 3?". p[0] = 'm', not digit. Return false. → return false. Good, rejected.

Alright, I'm confident in the implementation. Let me write the final files.

Actually, let me reconsider whether to keep the header unchanged. The task provides wordy.h as is. I'll leave it unchanged. I only need to provide wordy.c.

Wait, the instructions say "Reply with the COMPLETE new content of every file you change." I'm changing wordy.c. Let me provide it. I don't need to re-provide wordy.h since I'm not changing it, but it doesn't hurt to show it. Actually, let me just provide wordy.c since that's what I'm changing.

Hmm, but to be thorough and match the expected format, let me provide wordy.c.

Let me write the final version cleanly.

Let me reconsider one thing about `parse_number` and the `+` sign handling. I added handling for leading '+'. Is that needed? For positive numbers like "5", there's no '+'. But what about a number like "+5"? That's unusual. The task doesn't mention it. But handling it doesn't hurt. Actually, let me keep it minimal and remove the '+' handling to avoid confusion... Actually, it doesn't hurt to keep it. But wait, could it cause a false positive? Like "What is 5 + 3?" (with '+' instead of "plus")? That should probably be rejected as invalid syntax. Let me check:
- p = "5 + 3?".
- parse 5. p = " + 3?".
- Loop: skip ws → "+ 3?". Check "plus"? strncmp(p, "plus", 4) = "+ 3" != "plus". No. Check others, no. else → return false. ✓

Good, "+" alone is rejected because it's not "plus". The '+' handling in parse_number only applies when '+' is the first char of a number token, which after an operation. Like "5 plus +3"? That would parse +3 as 3. Edge case, unlikely tested. Fine.

Actually, let me remove the '+' handling to keep it clean and avoid any unexpected behavior. Negative numbers use '-'. Positive numbers have no sign.

Let me finalize:

```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

static bool parse_number(const char **pos, int *value) {
    const char *p = *pos;
    while (*p == ' ') p++;

    bool neg = false;
    if (*p == '-') {
        neg = true;
        p++;
    }

    if (*p == '\0' || *p == '?' || !isdigit((unsigned char)*p)) {
        return false;
    }

    long num = 0;
    while (isdigit((unsigned char)*p)) {
        num = num * 10 + (*p - '0');
        p++;
    }

    *value = (int)(neg ? -num : num);
    *pos = p;
    return true;
}

bool answer(const char *question, int *result) {
    if (question == NULL || result == NULL) {
        return false;
    }

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    if (len < prefix_len + 2) {
        return false;
    }

    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }

    if (question[len - 1] != '?') {
        return false;
    }

    const char *p = question + prefix_len;
    int value;

    if (!parse_number(&p, &value)) {
        return false;
    }

    while (*p != '\0' && *p != '?') {
        while (*p == ' ') p++;

        if (*p == '?' || *p == '\0') break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            int next;
            if (!parse_number(&p, &next)) return false;
            value += next;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int next;
            if (!parse_number(&p, &next)) return false;
            value -= next;
        } else if (strncmp(p, "multiplied by", 13) == 0) {
            p += 13;
            int next;
            if (!parse_number(&p, &next)) return false;
            value *= next;
        } else if (strncmp(p, "divided by", 10) == 0) {
            p += 10;
            int next;
            if (!parse_number(&p, &next)) return false;
            value /= next;
        } else {
            return false;
        }
    }

    *result = value;
    return true;
}
```

This looks good. Let me double-check the loop condition. The while loop runs while *p is not '\0' and not '?'. Inside, I skip whitespace, then check if *p is '?' or '\0' (break), then match operations.

Wait, there's redundancy. The while condition already checks *p != '\0' && *p != '?'. But after skipping whitespace inside, *p could become '?' or '\0', so I need the inner check. Good.

Let me trace once more for "What is 5?":
- p = "5?".
- parse_number → 5. p = "?".
- while: *p = '?' → condition false, skip loop.
- result = 5. ✓

For "What is 5 plus 13?":
- p = "5 plus 13?".
- parse 5. p = " plus 13?".
- while: *p = ' ' (not \0, not ?) → enter.
  - skip ws → "plus 13?".
  - *p = 'p', not ? or \0.
  - match "plus". p += 4 → " 13?". parse → 13. p = "?". value = 18.
- while: *p = '?' → exit.
- result = 18. ✓

Great.

Now, let me reconsider: what if the question has trailing content after the last number but before '?', like "What is 5 plus 13 x?"? 
- parse 5, +13 = 18. p = " x?".
- while: *p = ' ' → enter. skip ws → "x?". *p = 'x', not ? or \0.
  - match operations: none match "x?". else → return false. ✓

Good.

I think the implementation is complete and correct. Let me also verify the header is fine as-is.

The header:
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

This is fine. I'll leave it unchanged.

Let me write out the final answer.

Actually, I want to double-check the `len < prefix_len + 2` condition once more. What is the shortest valid input? "What is 5?" Let me count: W-h-a-t-space-i-s-space-5-? = 10 characters. prefix_len = 8. So len = 10, prefix_len + 2 = 10. `10 < 10` is false, so we proceed. Good.

What about "What is -5?"? That's 11 chars. Fine.

What about a malformed "What is ?"? len = 9. `9 < 10` → return false. Good.

Hmm, but actually wait. What if someone passes "What is 5?" but with the check... let me make sure prefix_len + 2 is right. We need at least one character between "What is " and "?". So minimum is prefix (8) + 1 (number) + 1 (?) = 10. prefix_len + 2 = 10. Correct.

Alright, finalizing.

Let me reconsider whether I should also guard against division by zero. If next is 0 and operation is division, value /= 0 is UB. Let me add a guard: if operation is division and next == 0, return false. This prevents crashes. Actually, the task doesn't mention it, but it's safer. Let me add it.

Actually, I'm not sure if the tests include division by zero. Let me add the guard to be safe—it won't hurt for valid cases (no valid case divides by zero).

Hmm, but if a test expects division by zero to be handled a certain way... unlikely. Let me add the guard returning false, which is the safe choice.

Actually, let me reconsider. The exercism wordy test suite—I recall it doesn't test division by zero specifically. But adding the guard is harmless. Let me add it.

Wait, actually, I'll keep it simple and not add the division-by-zero guard, to match expected behavior. If there's a division by zero, it's undefined, but tests likely won't include it. Hmm, but UB could crash the test. Let me add the guard for safety. It returns false for division by zero.

Let me add:
```c
} else if (strncmp(p, "divided by", 10) == 0) {
    p += 10;
    int next;
    if (!parse_number(&p, &next)) return false;
    if (next == 0) return false;
    value /= next;
}
```

OK let me finalize with this guard.

Final code is ready. Let me write it out.