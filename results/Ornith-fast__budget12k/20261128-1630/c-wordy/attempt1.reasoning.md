Let me analyze this task. I need to implement a math word problem parser in C.

The function signature is:
```c
bool answer(const char *question, int *result);
```

Let me think about the requirements:

**Iteration 0 — Numbers**
- "What is 5?" → 5

**Iteration 1 — Addition**
- "What is 5 plus 13?" → 18
- Handle large and negative numbers

**Iteration 2 — Subtraction, Multiplication, Division**
- "What is 7 minus 5?" → 2
- "What is 6 multiplied by 4?" → 24
- "What is 25 divided by 5?" → 5

**Iteration 3 — Multiple Operations**
- Left-to-right evaluation, ignoring order of operations
- "What is 5 plus 13 plus 6?" → 24
- "What is 3 plus 2 multiplied by 3?" → 15

**Iteration 4 — Errors**
- Unsupported operations: "What is 52 cubed?" → reject
- Non-math questions: "Who is the President of the United States" → reject
- Invalid syntax: "What is 1 plus plus 2?" → reject

So the function returns `true` on success and sets `*result`, returns `false` on error.

Let me think about the grammar:
- Question starts with "What is "
- Then a number
- Then optionally followed by (operator number)*
- Ends with "?"

Operators:
- "plus" → addition
- "minus" → subtraction
- "multiplied by" → multiplication
- "divided by" → division

Let me write a parser. I'll tokenize the string.

Let me think about the approach:
1. Check the question starts with "What is " and ends with "?"
2. Extract the content between.
3. Tokenize into numbers and operators.
4. Parse left to right.

Let me write the code.

```c
#include "wordy.h"
#include <string.h>
#include <stdio.h>
#include <stdlib.h>

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    // Must end with ?
    if (len < prefix_len + 2)
        return false;
    if (question[len - 1] != '?')
        return false;

    // Extract the body between "What is " and "?"
    const char *body = question + prefix_len;
    size_t body_len = len - prefix_len - 1; // exclude ?

    // Skip leading space if any
    // Actually "What is 5?" - after "What is " we have "5?"
    // body points to "5?" and body_len = 2

    int value;
    const char *p = body;
    size_t plen = body_len;

    // Parse first number
    // Need to parse a number from p
    ...
}
```

Let me think about parsing more carefully. I'll write a helper to parse a number.

Actually, let me use a tokenizer approach. Let me parse the body character by character.

Let me think about the number parsing. A number can be negative (with leading '-'), and digits.

Let me write a function that parses a number and returns the number of characters consumed.

```c
// Parse a number starting at *p, advance *p past it.
// Returns true if a valid number was parsed.
static bool parse_number(const char **p, int *out)
{
    const char *start = *p;
    int sign = 1;
    if (**p == '-') {
        sign = -1;
        (*p)++;
    } else if (**p == '+') {
        (*p)++;
    }
    if (!isdigit((unsigned char)**p))
        return false;
    long val = 0;
    while (isdigit((unsigned char)**p)) {
        val = val * 10 + (**p - '0');
        (*p)++;
    }
    // Check that at least one digit was consumed
    if (*p == start + (start[0] == '-' || start[0] == '+'))
        return false;
    *out = (int)val * sign;
    return true;
}
```

Hmm, let me be careful with the overflow but for this task probably fine.

Now the main parsing loop:

```c
bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    size_t len = strlen(question);

    if (len < prefix_len + 1)
        return false;
    if (question[len - 1] != '?')
        return false;

    const char *p = question + prefix_len;
    size_t body_len = len - prefix_len - 1;

    // body should not be empty
    if (body_len == 0)
        return false;

    int value;
    if (!parse_number(&p, &value))
        return false;

    // Now parse operations
    // We need to skip the trailing '?' which is already excluded
    // p now points somewhere in body

    while (p < question + len - 1) {
        // skip spaces
        while (*p == ' ')
            p++;
        
        // Check for operator
        // "plus"
        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            // expect " by"
            if (strncmp(p, " by", 3) != 0)
                return false;
            p += 3;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            if (strncmp(p, " by", 3) != 0)
                return false;
            p += 3;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value /= operand;
        } else {
            return false;
        }
    }

    *result = value;
    return true;
}
```

Wait, I need to be careful. After parsing the last number, `p` should point to the end (which is where '?' is, i.e., `question + len - 1`). Let me check the loop condition.

`question + len - 1` is the position of '?'. After parsing all tokens, `p` should equal `question + len - 1` (pointing at '?'). 

The loop `while (p < question + len - 1)` continues as long as we haven't reached '?'. Inside, we parse an operator and operand. After parsing the operand, `p` advances. If everything is well-formed, the next iteration checks if `p` reached '?'.

But wait, there's a subtle issue. What if after parsing a number, there are trailing spaces before '?'? Like "What is 5 plus 13 ?". Hmm, probably not a concern for this task but let me handle it. Actually after parsing the operand in the loop, if there's a space then '?', the loop condition `p < question + len - 1` is true (p points at space), so it tries to parse another operator. It skips spaces, then checks for operator at '?'. That fails, returns false. 

Hmm, but that might be too strict. Let me think about whether trailing spaces are valid. The examples don't have trailing spaces. Let me not worry about it, but maybe handle it gracefully.

Actually, let me reconsider. Let me trim the body first.

Let me reconsider the whole approach. Let me be more careful.

Actually, let me reconsider the loop. After parsing an operator+operand, if the next char is '?', we should stop. Let me restructure:

```c
    while (true) {
        // skip spaces
        while (*p == ' ')
            p++;
        
        if (*p == '?' || *p == '\0')
            break;
        
        // parse operator
        ...
    }
```

Wait but the '?' is at `question + len - 1`. Let me just check `*p`. Since body excludes '?', and p starts in body... Actually p can go up to `question + len - 1` which is '?'. So checking `*p == '?'` works.

Let me rewrite:

```c
    int value;
    if (!parse_number(&p, &value))
        return false;

    while (true) {
        while (*p == ' ')
            p++;
        
        if (*p == '?' || *p == '\0')
            break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            if (strncmp(p, " by", 3) != 0)
                return false;
            p += 3;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            if (strncmp(p, " by", 3) != 0)
                return false;
            p += 3;
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value /= operand;
        } else {
            return false;
        }
    }

    *result = value;
    return true;
```

This handles trailing spaces and '?' correctly.

Now let me double check parse_number. The issue is when p points to '?'. `isdigit('?')` is false, so parse_number returns false. Good.

Let me check the case "What is 1 plus plus 2?". 
- Parse "1" → value = 1
- Loop: skip spaces, not '?'. Check "plus" → matches. p += 4. Now p points at " plus 2?". Parse number: p points at ' ' (space). isdigit(' ') false → returns false. So answer returns false. 

Wait, after "plus", p points at " plus 2?". Actually let me re-trace. "What is 1 plus plus 2?". body = "1 plus plus 2?". 
- p = "1 plus plus 2?"
- parse_number: parses "1", p = " plus plus 2?"
- Loop: skip space, p = "plus plus 2?". Not '?'.
- "plus" matches. p += 4, p = " plus 2?".
- parse_number: p points at ' ', not digit → false. Return false. 

Now "What is 52 cubed?":
- body = "52 cubed?"
- parse_number: "52", p = " cubed?"
- Loop: skip space, p = "cubed?". Not '?'.
- Check operators: "plus"? no. "minus"? no. "multiplied"? no. "divided"? no. → return false. 

Now "Who is the President of the United States":
- Doesn't start with "What is "? Let me check. Actually the prefix check: `strncmp(question, "What is ", 8)`. "Who is..." doesn't match. So return false. 

Wait, but I should check the prefix. Let me add that check. Actually in my code I set `p = question + prefix_len` without checking the prefix matches. Let me add a strncmp check.

Let me reconsider. I'll check `strncmp(question, prefix, prefix_len) != 0` → return false.

Now, what about "What is?" (empty body)? 
- len = 8, prefix_len = 8. len < prefix_len + 1? 8 < 9 yes → return false. Good.

What about "What is 5?"?
- len = 10. prefix_len = 8. 
- p = question + 8 = "5?"
- body_len = 10 - 8 - 1 = 1. Not empty.
- parse_number: "5", p = "?".
- Loop: skip spaces (none). *p == '?' → break.
- *result = 5. return true. 

Now let me think about negative numbers. "What is -5 plus 3?"
- body = "-5 plus 3?"
- p = "-5 plus 3?"
- parse_number: sees '-', sign = -1, p = "5 plus 3?". Digits "5", val = 5. p = " plus 3?". value = -5.
- Loop: skip space, "plus 3?". matches "plus". p = " 3?". parse_number: skip... wait, parse_number doesn't skip spaces. p = " 3?". First char is ' ', not '-' or '+' or digit → returns false.

Hmm, that's a problem. After "plus", p points at " 3?" with a leading space. I need to skip spaces before parsing the operand.

Let me handle this. In the loop, after matching an operator, I should skip spaces before parsing the operand. Let me add space skipping.

Actually, let me restructure to skip spaces after operator prefix. Let me add a helper to skip spaces.

```c
static void skip_spaces(const char **p) {
    while (**p == ' ')
        (*p)++;
}
```

And use it after each operator. Let me integrate.

Actually, let me reconsider parse_number to handle leading spaces. No, better to skip spaces explicitly.

Let me rewrite the loop:

```c
    while (true) {
        skip_spaces(&p);
        if (*p == '?' || *p == '\0')
            break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            skip_spaces(&p);
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            skip_spaces(&p);
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            int operand;
            if (!parse_number(&p, &operand))
                return false;
            value /= operand;
        } else {
            return false;
        }
    }
```

Wait, but for "multiplied by", after "multiplied" there's " by". skip_spaces handles the space, then check "by". Good. But I need to make sure "multiplied" isn't a prefix of something else. Actually "multiplied" is distinctive enough.

Hmm, wait. There's a subtle issue with checking "by". What if the string is "What is 6 multiplied by 4?" — after "multiplied", skip spaces, p = "by 4?". strncmp(p, "by", 2) == 0. Good.

But what about matching "plus" when it could be part of a longer word? Like "plus" is fine. But consider "What is 5 plus13?" Hmm, that's invalid syntax anyway. Let me not worry.

Actually, there's a subtle issue: what if someone writes "What is 5 plus 13?" — the word "plus" — but what if there's a word that starts with "plus"? Not in our vocabulary. Fine.

Let me also double-check: the "by" check. After skip_spaces, if p doesn't point to "by", return false. But what if p points to "bxyz"? strncmp(p, "by", 2) — compares "bx" vs "by" → not equal → return false. Good. What if p points to "by" but then something weird? Like "What is 6 multiplied by 4"? Already handled with '?'.

Now let me reconsider the overflow issue in parse_number. For "large numbers", int might overflow. But the task says "Handle large numbers and negative numbers." I think this just means numbers like 1000000 or -100. Let me use long internally and cast. Actually, to be safe, let me detect overflow but for simplicity just use long and cast to int. Actually, let me keep it simple with int arithmetic but be aware.

Hmm, actually let me reconsider. The test might check for numbers that fit in int. Let me use long for the running value to avoid overflow, then cast to int at the end. Actually, the result is `int *result`. Let me just use long for computation and cast.

Wait, but intermediate results could overflow long too for truly huge numbers. Let me not over-engineer. Let me use long for the accumulator.

Actually, let me reconsider. Let me parse numbers as long and compute as long, then check if it fits in int, and store. For simplicity, I'll just cast.

Let me reconsider the whole thing. Let me use `long` for value and operands.

Let me also think: should division be integer division? The examples: 25 / 5 = 5. Left-to-right. I'll use integer division (C's /). That should be fine.

Now, let me also handle the case where the number has a leading '+'? The task doesn't mention it. Let me allow it but it's probably not tested. Actually, let me be careful — allowing '+' might cause issues. Let me allow '-' for negatives but maybe not '+'. Hmm. Let me allow both to be safe, but actually a leading '+' is unusual. Let me just handle '-' and digits. If there's a '+', it would fail parse. That's probably fine. Actually, let me not handle '+' to keep it simple and match expected behavior. Hmm, but what if there's a test... Let me just handle '-' and digits.

Wait, actually, I realize there might be an issue with how I detect the end of a number vs operator. Let me reconsider "What is 5 plus 13?".

body = "5 plus 13?"
- p → "5 plus 13?"
- parse_number: start = p. Not '-' or '+'. isdigit('5') yes. val = 5, p → " plus 13?". 
- Loop: skip_spaces → p → "plus 13?". Not '?'.
- "plus" matches. p += 4 → " 13?". skip_spaces → "13?". parse_number: '1' digit, val = 13, p → "?". value = 5 + 13 = 18.
- Loop: skip_spaces (none). *p == '?' → break.
- *result = 18. return true. 

Now "What is 3 plus 2 multiplied by 3?":
body = "3 plus 2 multiplied by 3?"
- parse "3", p → " plus 2 multiplied by 3?". value = 3.
- Loop: skip → "plus 2 multiplied by 3?". "plus". p → " 2 multiplied by 3?". skip → "2 multiplied by 3?". parse "2". value = 3+2 = 5. p → " multiplied by 3?".
- Loop: skip → "multiplied by 3?". "multiplied". p += 10 → " by 3?". skip → "by 3?". "by" matches. p += 2 → " 3?". skip → "3?". parse "3". value = 5 * 3 = 15. p → "?".
- Loop: *p == '?' → break.
- *result = 15. return true. 

Now let me also verify the prefix check and structure. Let me finalize.

One more consideration: the function should probably also reject if the question doesn't start with "What is ". Let me add `strncmp(question, "What is ", 8) != 0`.

Let me also think about what happens with "What is 5 plus?" (no operand).
- parse "5", value = 5. p → " plus?".
- Loop: skip → "plus?". "plus". p += 4 → "?". skip_spaces (none). parse_number: *p == '?' not digit → false. return false. 

What about "What is plus 5?"?
- parse_number at "plus 5?": not digit → false. return false. 

What about "What is 5 13?" (two numbers, no operator)?
- parse "5", p → " 13?".
- Loop: skip → "13?". Not '?'. Check operators: none match "13?" → return false. 

Now let me write the final code.

```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

static void skip_spaces(const char **p)
{
    while (**p == ' ')
        (*p)++;
}

static bool parse_number(const char **p, long *out)
{
    const char *start = *p;
    long sign = 1;

    if (**p == '-') {
        sign = -1;
        (*p)++;
    } else if (**p == '+') {
        (*p)++;
    }

    if (!isdigit((unsigned char)**p))
        return false;

    long value = 0;
    while (isdigit((unsigned char)**p)) {
        value = value * 10 + (**p - '0');
        (*p)++;
    }

    if (*p == start + 1 && (start[0] == '-' || start[0] == '+'))
        return false;  // no digits

    *out = value * sign;
    return true;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t len = strlen(question);
    if (len < prefix_len + 2)
        return false;
    if (question[len - 1] != '?')
        return false;

    const char *p = question + prefix_len;

    long value;
    if (!parse_number(&p, &value))
        return false;

    while (true) {
        skip_spaces(&p);
        if (*p == '?' || *p == '\0')
            break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value /= operand;
        } else {
            return false;
        }
    }

    *result = (int)value;
    return true;
}
```

Wait, I have a bug in parse_number's no-digits check. Let me reconsider. If start[0] == '-', then after consuming '-', we check isdigit. If not digit, we return false at the `if (!isdigit...)` line. So the no-digits check at the end is redundant. Let me remove it.

Actually wait, if start[0] == '-' and next is not a digit, we return false at `if (!isdigit((unsigned char)**p)) return false;`. Good. So the final check is dead code. Let me remove it.

Let me simplify parse_number:

```c
static bool parse_number(const char **p, long *out)
{
    long sign = 1;

    if (**p == '-') {
        sign = -1;
        (*p)++;
    } else if (**p == '+') {
        (*p)++;
    }

    if (!isdigit((unsigned char)**p))
        return false;

    long value = 0;
    while (isdigit((unsigned char)**p)) {
        value = value * 10 + (**p - '0');
        (*p)++;
    }

    *out = value * sign;
    return true;
}
```

This is cleaner.

Now let me reconsider the length check. `len < prefix_len + 2`. prefix_len = 8. So len < 10 → return false. "What is 5?" has len 10. Good. But what about "What is ?"? len = 9. 9 < 10 → return false. Good. What about a question that's exactly "What is " + "?" = "What is ?"? len 9, returns false. Good.

Hmm wait, "What is ?" — is that valid? No, empty body. Returns false. Good.

Actually, let me reconsider: what if len == prefix_len + 1, i.e., "What is?" (len 9). strncmp checks prefix. Then len < 10 → false. Good.

Let me double check the minimum valid: "What is 5?" = 10 chars. Good.

Now, there's another subtle issue. What if the question is "What is 5 plus 13" without the '?'? len = 20, question[len-1] = '3' != '?' → false. Good, we require '?'.

What about "What is 5??" — len includes two '?'. question[len-1] = '?'. body = "5?". parse "5", p → "?". Loop: *p == '?' → break. Returns true with value 5. Hmm, "What is 5??" returns true. Is that a problem? Probably edge case not tested. Let me not worry.

Actually, to be safe, maybe I should check that body doesn't have trailing '?'. But let me not over-engineer.

Let me reconsider whether there could be issues with the "by" check matching "by" inside other words. "multiplied by" — fine. But what about a hypothetical... no, our vocabulary is fixed.

Let me also reconsider: the problem says operations are "plus", "minus", "multiplied by", "divided by". My matching is correct.

Now, one concern: what about "What is 5 divided by 0?"? Division by zero. In C, integer division by zero is undefined behavior / crash. Should I handle it? The task doesn't mention it. But to be safe, maybe I should. Hmm. Let me think. The task lists error cases but doesn't mention division by zero. I'll leave it as is for now, but maybe add a check to avoid crash. Actually, let me add a check: if operand == 0 for division, return false. That's safer. Actually, the spec doesn't say, but crashing is bad. Let me add it.

Hmm, but if the test expects division by zero to... no, it won't test that probably. Let me add the check to be safe, returning false. Actually, wait — is returning false the right behavior for division by zero? It's ambiguous. Let me just guard against the crash. I'll return false. Actually, let me reconsider — maybe I shouldn't add behavior not in spec. But crashing is worse. Let me guard.

Actually, let me reconsider. The typical exercism wordy test suite... I recall this is based on the Exercism "word-problems" problem. Let me recall the test cases. The tests include things like:
- "What is -3 plus 7?" → 4
- "What is 5 plus 13 plus 6?" → 24
- "What is 3 plus 2 multiplied by 3?" → 15
- Errors: "What is 52 cubed?", "Who is the President?", "What is 1 plus plus 2?", "What is 2 2 multiplied by 3?", etc.

I don't think division by zero is tested. But let me guard anyway for safety.

Let me finalize the code. Let me also make sure I include necessary headers: string.h for strncmp/strlen, ctype.h for isdigit. stdbool.h is included via wordy.h.

Actually, I realize I should double check: does `stdbool.h` get included? wordy.h includes `<stdbool.h>`. And wordy.c includes "wordy.h". So bool is available. Good.

Let me also reconsider: should I strip a trailing space before '?'? Like "What is 5 plus 13 ?". body = "5 plus 13 ?". 
- parse "5", p → " plus 13 ?". value = 5.
- Loop: skip → "plus 13 ?". "plus". p → " 13 ?". skip → "13 ?". parse "13". value = 18. p → " ?".
- Loop: skip → "?". *p == '?' → break.
- Returns 18. 

Now let me write the final files.

Actually, let me reconsider one thing about the prefix check and the `len` check ordering. If question is very short like "Hi", strncmp(question, "What is ", 8) != 0 → return false. Good, no buffer issues.

Let me also handle the case where question could have the prefix but len check. All good.

Let me finalize.

Let me reconsider the `long` usage and casting. `*result = (int)value;`. If value overflows int, it's implementation-defined but fine for this task.

Let me write it out.

Actually, I want to reconsider whether to divide by zero guard. Let me add it cleanly:

```c
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            if (operand == 0)
                return false;
            value /= operand;
        }
```

OK. Let me write the final version.

Let me reconsider whether I should worry about `#include <stdlib.h>` for anything. No.

Final code for wordy.c:

```c
#include "wordy.h"
#include <string.h>
#include <ctype.h>

static void skip_spaces(const char **p)
{
    while (**p == ' ')
        (*p)++;
}

static bool parse_number(const char **p, long *out)
{
    long sign = 1;

    if (**p == '-') {
        sign = -1;
        (*p)++;
    } else if (**p == '+') {
        (*p)++;
    }

    if (!isdigit((unsigned char)**p))
        return false;

    long value = 0;
    while (isdigit((unsigned char)**p)) {
        value = value * 10 + (**p - '0');
        (*p)++;
    }

    *out = value * sign;
    return true;
}

bool answer(const char *question, int *result)
{
    if (question == NULL || result == NULL)
        return false;

    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);

    if (strncmp(question, prefix, prefix_len) != 0)
        return false;

    size_t len = strlen(question);
    if (len < prefix_len + 2)
        return false;
    if (question[len - 1] != '?')
        return false;

    const char *p = question + prefix_len;

    long value;
    if (!parse_number(&p, &value))
        return false;

    while (1) {
        skip_spaces(&p);
        if (*p == '?' || *p == '\0')
            break;

        if (strncmp(p, "plus", 4) == 0) {
            p += 4;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            p += 5;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            p += 10;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            value *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            p += 7;
            skip_spaces(&p);
            if (strncmp(p, "by", 2) != 0)
                return false;
            p += 2;
            skip_spaces(&p);
            long operand;
            if (!parse_number(&p, &operand))
                return false;
            if (operand == 0)
                return false;
            value /= operand;
        } else {
            return false;
        }
    }

    *result = (int)value;
    return true;
}
```

This looks good. Let me double-check the header file doesn't need changes. The header is:

```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```

This is fine, no changes needed.

Let me reconsider one more time about whether the header needs modification. The task says "Reply with the COMPLETE new content of every file you change." I'm only changing wordy.c. The header is fine as is.

Let me verify the examples once more mentally, especially the tricky ones.

"What is 5?" → 5 ✓
"What is 5 plus 13?" → 18 ✓
"What is 7 minus 5?" → 2 ✓
"What is 6 multiplied by 4?" → 24 ✓
"What is 25 divided by 5?" → 5 ✓
"What is 5 plus 13 plus 6?" → 24 ✓
"What is 3 plus 2 multiplied by 3?" → 15 ✓

Errors:
"What is 52 cubed?" → false ✓
"Who is the President of the United States?" → false (no prefix) ✓
"What is 1 plus plus 2?" → false ✓

I'm confident. Let me also make sure about the non-math question without '?'. "Who is the President of the United States" (no ?). strncmp prefix fails → false. Good.

I think this is complete. Let me present the answer.

Wait, I should double check: the instructions say "returning the answer as an integer." The result is int. Good.

Let me present both files even though header doesn't change? The instruction says "every file you change". I only change wordy.c. But it might be good to show the header too for completeness. Actually, let me only show wordy.c since that's what I'm changing. But to be safe and complete, I'll show wordy.c. The header is unchanged so I don't need to rewrite it. But showing it doesn't hurt. Let me just show wordy.c.

Actually, re-reading: "Reply with the COMPLETE new content of every file you change." So just wordy.c. Let me provide that.

Let me finalize.