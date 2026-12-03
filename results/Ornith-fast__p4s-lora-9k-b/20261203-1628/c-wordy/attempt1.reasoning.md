Let me analyze this task. I need to implement a math word problem parser in C.

The function signature is:
```c
bool answer(const char *question, int *result);
```

It should:
- Parse simple math word problems
- Return the answer as an integer
- Return `true` if successful, `false` if there's an error

Let me think about the iterations:

## Iteration 0 — Numbers
"What is 5?" → 5

## Iteration 1 — Addition
"What is 5 plus 13?" → 18
Handle large numbers and negative numbers.

## Iteration 2 — Subtraction, Multiplication and Division
"What is 7 minus 5?" → 2
"What is 6 multiplied by 4?" → 24
"What is 25 divided by 5?" → 5

## Iteration 3 — Multiple Operations
Evaluate left-to-right, ignoring order of operations.
"What is 5 plus 13 plus 6?" → 24
"What is 3 plus 2 multiplied by 3?" → 15

## Iteration 4 — Errors
- Unsupported operations ("What is 52 cubed?")
- Non-math questions ("Who is the President of the United States")
- Word problems with invalid syntax ("What is 1 plus plus 2?")

Let me write the implementation.

The approach:
1. Check the question starts with "What is " and ends with "?"
2. Parse the operations sequentially.
3. Use a tokenizer approach.

Let me think about the format:
- "What is <number> [operation <number>]*?"

Operations:
- "plus" → addition
- "minus" → subtraction
- "multiplied by" → multiplication
- "divided by" → division

Let me write a parser.

```c
#include "wordy.h"
#include <string.h>
#include <stdio.h>
#include <stdlib.h>

bool answer(const char *question, int *result) {
    // Check prefix and suffix
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    // Check suffix
    size_t len = strlen(question);
    if (len == 0 || question[len - 1] != '?') {
        return false;
    }
    
    // Get the body
    const char *body = question + prefix_len;
    // Remove trailing '?'
    // body points to the content before '?'
    
    // Tokenize
    // ...
}
```

Let me think about tokenizing. I'll use a pointer-based approach.

Actually, let me use `strtok` or manual parsing.

Let me think about the structure. The body is like:
"5 plus 13 plus 6?"

I need to:
1. Parse the first number.
2. Then repeatedly parse an operation keyword and a number.

Let me write a helper to parse a number at a given position.

```c
// Returns true if a valid integer is parsed, advances *pp past it
static bool parse_number(const char **pp, int *out) {
    const char *p = *pp;
    // skip spaces
    while (*p == ' ') p++;
    
    char *end;
    errno = 0;
    long val = strtol(p, &end, 10);
    if (end == p) {
        return false; // no number
    }
    // Check that the rest is a space or end
    if (*end != ' ' && *end != '\0') {
        return false;
    }
    *out = (int)val;
    *pp = end;
    return true;
}
```

Wait, but there might be trailing space before '?'. Let me handle that.

Actually, let me think about the whole flow more carefully.

The body after "What is " is like "5 plus 13 plus 6" (with '?' removed).

Let me remove the '?' first.

```c
bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    size_t len = strlen(question);
    if (len <= prefix_len || question[len - 1] != '?') {
        return false;
    }
    
    const char *body = question + prefix_len;
    // body now points to "5 plus 13 plus 6" (without '?')
    
    const char *p = body;
    
    // Parse first number
    int current;
    if (!parse_number(&p, &current)) {
        return false;
    }
    
    // Skip trailing space
    while (*p == ' ') p++;
    
    // Now parse operations
    if (*p == '\0') {
        // Just a number
        *result = current;
        return true;
    }
    
    // Parse operation
    while (*p != '\0') {
        // Parse operation keyword
        ...
    }
}
```

Hmm, let me think about the operation parsing. After the first number, we expect either:
- End of string (just a number)
- An operation keyword followed by a number

Let me write the operation parsing:

```c
    while (*p != '\0') {
        // Skip spaces
        while (*p == ' ') p++;
        
        // Parse operation keyword
        if (strncmp(p, "plus", 4) == 0) {
            // check that it's not part of a longer word
            if (p[4] != ' ' && p[4] != '\0') return false;
            p += 4;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            if (p[5] != ' ' && p[5] != '\0') return false;
            p += 5;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            // check "multiplied by"
            if (p[10] != ' ' && p[10] != '\0') return false;
            p += 10;
            while (*p == ' ') p++;
            if (strncmp(p, "by", 2) != 0) return false;
            if (p[2] != ' ' && p[2] != '\0') return false;
            p += 2;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            if (p[7] != ' ' && p[7] != '\0') return false;
            p += 7;
            while (*p == ' ') p++;
            if (strncmp(p, "by", 2) != 0) return false;
            if (p[2] != ' ' && p[2] != '\0') return false;
            p += 2;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current /= operand;
        } else {
            return false; // unknown operation
        }
        
        // Skip spaces
        while (*p == ' ') p++;
    }
    
    *result = current;
    return true;
}
```

Wait, there's an issue with the loop. After parsing an operation and number, we skip spaces and loop. If we're at end, we exit. Good.

But there's a subtle issue: the initial "while (*p == ' ') p++" after the first number, then checking if *p == '\0'. Let me restructure.

Actually let me reconsider. Let me combine the logic.

Let me reconsider the parse_number function. It skips leading spaces. So I don't need to skip spaces before calling it. But I need to make sure after a number, the next char is a space or end.

Let me refine:

```c
static bool parse_number(const char **pp, int *out) {
    const char *p = *pp;
    while (*p == ' ') p++;
    
    char *end;
    long val = strtol(p, &end, 10);
    if (end == p) {
        return false;
    }
    if (*end != ' ' && *end != '\0') {
        return false;
    }
    *out = (int)val;
    *pp = end;
    return true;
}
```

Now the main function:

```c
bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    size_t len = strlen(question);
    if (len <= prefix_len || question[len - 1] != '?') {
        return false;
    }
    
    const char *p = question + prefix_len;
    
    int current;
    if (!parse_number(&p, &current)) {
        return false;
    }
    
    while (*p != '\0') {
        // Skip spaces
        while (*p == ' ') p++;
        
        if (strncmp(p, "plus", 4) == 0) {
            if (p[4] != ' ' && p[4] != '\0') return false;
            p += 4;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            if (p[5] != ' ' && p[5] != '\0') return false;
            p += 5;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            if (p[10] != ' ' && p[10] != '\0') return false;
            p += 10;
            while (*p == ' ') p++;
            if (strncmp(p, "by", 2) != 0) return false;
            if (p[2] != ' ' && p[2] != '\0') return false;
            p += 2;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            if (p[7] != ' ' && p[7] != '\0') return false;
            p += 7;
            while (*p == ' ') p++;
            if (strncmp(p, "by", 2) != 0) return false;
            if (p[2] != ' ' && p[2] != '\0') return false;
            p += 2;
            int operand;
            if (!parse_number(&p, &operand)) return false;
            current /= operand;
        } else {
            return false;
        }
    }
    
    *result = current;
    return true;
}
```

Wait, there's an issue. After parse_number, the pointer p points to the char after the number. If that char is a space, then in the loop we skip spaces. If it's '\0', we exit the loop. Good.

But wait, what about "What is 1 plus plus 2?"? Let's trace:
- Parse first number: 1, p points to " plus plus 2"
- Loop: skip spaces, p points to "plus plus 2"
- strncmp "plus" matches, p[4] is ' ', so p += 4, p points to " plus 2"
- parse_number: skip spaces, parse "plus"? No, "plus" is not a number, strtol returns 0 with end == p, so returns false. 

Wait, actually strtol on "plus" — 'p' is not a digit, so it returns 0 and end points to the start. So end == p, returns false. Good.

What about "What is 52 cubed?"?
- Parse first number: 52, p points to " cubed?"
- Loop: skip spaces, p points to "cubed?"
- No operation matches, return false. 

What about "Who is the President of the United States"?
- Doesn't start with "What is ", return false. 

Hmm wait, but the non-math question might end with '?' too. Like "Who is the President of the United States?" — doesn't start with "What is ", so return false. Good.

What about "What is?"?
- prefix matches, len = 8, question[7] = '?'. 
- p = question + 8 = "" (empty, since "What is?" is 8 chars: W-h-a-t-space-i-s-? = 8 chars)
- Wait, "What is?" — that's "What is" (7 chars) + "?" = 8 chars. prefix "What is " is 8 chars. So len = 8, len <= prefix_len (8 <= 8), return false. Good.

What about "What is 5 + 3?"? The '+' is not supported. 
- Parse first number: 5, p points to " + 3?"
- Loop: skip spaces, p points to "+ 3?"
- No operation matches "+", return false. Good.

Let me double check the "multiplied by" and "divided by" parsing.

For "What is 6 multiplied by 4?":
- prefix matches
- p = "6 multiplied by 4?"
- parse_number: 6, p points to " multiplied by 4?"
- Loop: skip spaces, p points to "multiplied by 4?"
- strncmp "multiplied" matches (10 chars), p[10] is ' ', p += 10, p points to " by 4?"
- skip spaces, p points to "by 4?"
- strncmp "by" matches, p[2] is ' ', p += 2, p points to " 4?"
- parse_number: 4, p points to "?"
- Wait, p points to "?" now. But parse_number checks *end != ' ' && *end != '\0'. The char after "4" is "?". So *end = '?', which is not ' ' or '\0', so returns false!

Hmm, that's a problem. The "?" is right after the number. Let me handle that.

Actually, the issue is that after removing the "?", the body should not have the "?". Let me remove the trailing "?" before parsing.

Let me restructure. After checking the prefix and suffix, I'll create a body pointer that excludes the "?".

```c
const char *body = question + prefix_len;
// body points to "6 multiplied by 4?"
// I want to strip the trailing '?'
```

Actually, the '?' is at question[len-1]. So body should be question + prefix_len, and the content ends at question[len-1] (exclusive). Let me just not include the '?'.

Let me modify parse_number to also accept '?' as a valid terminator. Actually, that's hacky. Let me just strip the '?'.

Hmm, but I'm using a pointer that moves through the string. Let me think.

Option 1: Modify parse_number to accept '?' as terminator.

```c
static bool parse_number(const char **pp, int *out) {
    const char *p = *pp;
    while (*p == ' ') p++;
    
    char *end;
    long val = strtol(p, &end, 10);
    if (end == p) {
        return false;
    }
    if (*end != ' ' && *end != '\0' && *end != '?') {
        return false;
    }
    *out = (int)val;
    *pp = end;
    return true;
}
```

But then after parsing, the loop checks *p != '\0'. If p points to "?", the loop continues. Then skip spaces, p points to "?". No operation matches "?", return false. Hmm, that would incorrectly reject.

So I need to handle the '?' properly. Let me just strip it.

Let me use a different approach. I'll copy the body into a buffer without the '?', or I'll compute the end pointer.

Actually, the cleanest is to just make the body pointer point to a null-terminated string. Since I can't modify the input, let me create a local buffer.

Actually, let me think. The input is a const char*. I can create a local char buffer, copy the body (without '?'), null-terminate it, and parse that.

```c
bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    size_t len = strlen(question);
    if (len <= prefix_len || question[len - 1] != '?') {
        return false;
    }
    
    // Create body buffer without '?'
    char *body = malloc(len - prefix_len + 1); // len - 1 for '?', +1 for null
    if (!body) return false;
    memcpy(body, question + prefix_len, len - prefix_len - 1);
    body[len - prefix_len - 1] = '\0';
    
    const char *p = body;
    ...
    free(body);
}
```

Wait, len - prefix_len - 1 is the length of the body (excluding '?' and the prefix). Let me verify.

"What is 6 multiplied by 4?" 
- len = 23 (let me count: "What is " = 8, "6 multiplied by 4" = 17, "?" = 1, total = 26)

Let me recount: "What is 6 multiplied by 4?"
W-h-a-t-space = 5
i-s-space = 3 (total 8)
6 = 1 (total 9)
space = 1 (total 10)
m-u-l-t-i-p-l-i-e-d = 10 (total 20)
space = 1 (total 21)
b-y = 2 (total 23)
space = 1 (total 24)
4 = 1 (total 25)
? = 1 (total 26)

So len = 26. prefix_len = 8. Body = "6 multiplied by 4" = 17 chars. len - prefix_len - 1 = 26 - 8 - 1 = 17. Correct.

So body buffer is 17 chars + null = 18 bytes. malloc(len - prefix_len + 1) = malloc(26 - 8 + 1) = malloc(19). That's enough for 17 + null = 18. Good.

Actually, let me just use a fixed-size buffer since these are simple problems. But malloc is safer. Let me use a fixed buffer of reasonable size, say 256. Actually, let me use malloc to be safe, or just a large stack buffer.

Hmm, actually, let me reconsider. Maybe I don't need to copy. Let me just handle the '?' in the parsing.

Let me reconsider the approach: I'll strip the '?' by treating the body as ending before '?'. 

Actually, the simplest robust approach: copy to a local buffer. Let me use a fixed buffer of size 256. But what if the question is longer? Well, for this task, problems are simple. But to be safe, let me use malloc.

Actually, let me reconsider. Let me just handle it cleanly with the buffer copy approach.

Let me also reconsider: do I even need to strip '?'? If I modify parse_number to accept '?' as terminator AND make the loop exit on '?', it works. But that's fragile. Let me just strip it.

Let me also think about edge cases:
- "What is 5?" → body = "5", parse number 5, loop doesn't execute, result = 5. 
- "What is -5?" → body = "-5", parse number -5. strtol handles negative. 
- "What is 5 plus -3?" → parse 5, then plus, then -3, result = 2. 

Let me also consider: what if there are multiple spaces? Like "What is 5  plus  13?". My parse_number skips leading spaces, so it should handle that. Let me trace:
- body = "5  plus  13"
- parse_number: skip spaces (none before 5), parse 5, p points to "  plus  13" (end points to first space after 5)

Wait, strtol stops at the first space. So end points to the space after "5". *end = ' ', which is valid. p = end points to "  plus  13".
- Loop: skip spaces, p points to "plus  13"
- strncmp "plus" matches, p[4] = ' ', p += 4, p points to "  13"
- parse_number: skip spaces, parse 13, p points to "" (end of string)
- Loop: *p == '\0', exit.
- result = 5 + 13 = 18. 

Now let me also think about the "What is 1 plus plus 2?" case again with the buffer approach:
- body = "1 plus plus 2"
- parse_number: 1, p points to " plus plus 2"
- Loop: skip spaces, p points to "plus plus 2"
- strncmp "plus" matches, p[4] = ' ', p += 4, p points to " plus 2"
- parse_number: skip spaces, p points to "plus 2", strtol on "plus" fails (end == p), return false. 

Now let me also handle the case where the operation keyword is followed immediately by another keyword without a number. Like "What is 5 plus?" — 
- body = "5 plus"
- parse_number: 5, p points to " plus"
- Loop: skip spaces, p points to "plus"
- strncmp "plus" matches, p[4] = '\0', which is allowed (p[4] != ' ' && p[4] != '\0' is false), so p += 4, p points to ""
- parse_number: p points to "", strtol fails, return false. 

Now, what about "What is plus 5?" — 
- body = "plus 5"
- parse_number: p points to "plus 5", strtol fails, return false. 

Good.

Now let me think about whether I should validate that the operation is followed by a number properly. I think my logic handles it.

Let me also consider division. "What is 25 divided by 5?" → 5. And "What is 25 divided by 0?" — division by zero. Hmm, the task doesn't mention this. In C, integer division by zero is undefined behavior. Let me guard against it. Actually, the task doesn't specify, but to be safe, I could return false for division by zero. Let me add that check.

Actually, let me reconsider. The typical exercism test suite for wordy... Let me think. The standard tests usually don't test division by zero, but it's good practice. Let me add a check: if operand == 0 for division, return false.

Hmm, but actually I'm not 100% sure. Let me add it to be safe since division by zero is UB.

Let me now also reconsider the number parsing for very large numbers. The task says "Handle large numbers". int is typically 32-bit, so up to ~2 billion. strtol returns long which is at least 32-bit. If the number overflows int, I should probably return false. Let me check the range.

Actually, let me check: strtol sets errno to ERANGE if the value overflows long. And I cast to int. If long is 64-bit and the value fits in long but not int, the cast is problematic. Let me check if val fits in int range.

```c
if (val < INT_MIN || val > INT_MAX) {
    return false;
}
*out = (int)val;
```

I need to include <limits.h>. Let me add that.

Hmm, but the task says "Handle large numbers and negative numbers." This probably just means numbers like 1000000 or -5, not necessarily beyond int range. But let me be safe and check the range.

Actually, let me reconsider. If I'm too strict, I might fail a test that expects a large number to work. But if a number is truly beyond int range, there's no valid int result. Let me check the range and return false if it overflows. That's the safest.

Let me also think about errno for strtol. Let me set errno = 0 before and check after. Actually, for simplicity, let me just check the range manually.

Let me finalize the implementation.

```c
#include "wordy.h"
#include <string.h>
#include <stdlib.h>
#include <limits.h>
#include <errno.h>

static bool parse_number(const char **pp, int *out) {
    const char *p = *pp;
    while (*p == ' ') p++;
    
    errno = 0;
    char *end;
    long val = strtol(p, &end, 10);
    if (end == p) {
        return false;
    }
    if (*end != ' ' && *end != '\0') {
        return false;
    }
    if (val < INT_MIN || val > INT_MAX) {
        return false;
    }
    *out = (int)val;
    *pp = end;
    return true;
}

bool answer(const char *question, int *result) {
    const char *prefix = "What is ";
    size_t prefix_len = strlen(prefix);
    
    if (question == NULL || result == NULL) {
        return false;
    }
    
    if (strncmp(question, prefix, prefix_len) != 0) {
        return false;
    }
    
    size_t len = strlen(question);
    if (len <= prefix_len || question[len - 1] != '?') {
        return false;
    }
    
    // Create body buffer without '?'
    size_t body_len = len - prefix_len - 1;
    char *body = malloc(body_len + 1);
    if (!body) {
        return false;
    }
    memcpy(body, question + prefix_len, body_len);
    body[body_len] = '\0';
    
    const char *p = body;
    int current;
    if (!parse_number(&p, &current)) {
        free(body);
        return false;
    }
    
    while (*p != '\0') {
        while (*p == ' ') p++;
        
        if (strncmp(p, "plus", 4) == 0) {
            if (p[4] != ' ' && p[4] != '\0') { free(body); return false; }
            p += 4;
            int operand;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            current += operand;
        } else if (strncmp(p, "minus", 5) == 0) {
            if (p[5] != ' ' && p[5] != '\0') { free(body); return false; }
            p += 5;
            int operand;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            current -= operand;
        } else if (strncmp(p, "multiplied", 10) == 0) {
            if (p[10] != ' ' && p[10] != '\0') { free(body); return false; }
            p += 10;
            while (*p == ' ') p++;
            if (strncmp(p, "by", 2) != 0) { free(body); return false; }
            if (p[2] != ' ' && p[2] != '\0') { free(body); return false; }
            p += 2;
            int operand;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            current *= operand;
        } else if (strncmp(p, "divided", 7) == 0) {
            if (p[7] != ' ' && p[7] != '\0') { free(body); return false; }
            p += 7;
            while (*p == ' ') p++;
            if (strncmp(p, "by", 2) != 0) { free(body); return false; }
            if (p[2] != ' ' && p[2] != '\0') { free(body); return false; }
            p += 2;
            int operand;
            if (!parse_number(&p, &operand)) { free(body); return false; }
            if (operand == 0) { free(body); return false; }
            current /= operand;
        } else {
            free(body);
            return false;
        }
    }
    
    *result = current;
    free(body);
    return true;
}
```

This looks good. Let me double-check the "multiplied by" and "divided by" parsing once more.

For "What is 6 multiplied by 4?":
- body = "6 multiplied by 4"
- parse_number: 6, p → " multiplied by 4"
- Loop: skip spaces, p → "multiplied by 4"
- strncmp "multiplied" (10 chars) matches. p[10] = ' '. p += 10, p → " by 4"
- skip spaces, p → "by 4"
- strncmp "by" matches. p[2] = ' '. p += 2, p → " 4"
- parse_number: skip spaces, parse 4, p → ""
- Loop: *p == '\0', exit.
- result = 6 * 4 = 24. 

For "What is 25 divided by 5?":
- Similar, result = 25 / 5 = 5. 

For "What is 5 plus 13 plus 6?":
- body = "5 plus 13 plus 6"
- parse_number: 5, p → " plus 13 plus 6"
- Loop: skip spaces, p → "plus 13 plus 6"
- "plus" matches, p += 4, p → " 13 plus 6"
- parse_number: 13, p → " plus 6"
- current = 18
- Loop: skip spaces, p → "plus 6"
- "plus" matches, p += 4, p → " 6"
- parse_number: 6, p → ""
- current = 24
- Loop: exit.
- result = 24. 

For "What is 3 plus 2 multiplied by 3?":
- body = "3 plus 2 multiplied by 3"
- parse_number: 3, p → " plus 2 multiplied by 3"
- Loop: skip spaces, p → "plus 2 multiplied by 3"
- "plus" matches, p += 4, p → " 2 multiplied by 3"
- parse_number: 2, p → " multiplied by 3"
- current = 5
- Loop: skip spaces, p → "multiplied by 3"
- "multiplied" matches, p += 10, p → " by 3"
- skip spaces, p → "by 3"
- "by" matches, p += 2, p → " 3"
- parse_number: 3, p → ""
- current = 15
- result = 15. 

Now let me reconsider error cases.

"What is 52 cubed?":
- body = "52 cubed"
- parse_number: 52, p → " cubed"
- Loop: skip spaces, p → "cubed"
- No operation matches "cubed", return false. 

"Who is the President of the United States?":
- Doesn't start with "What is ", return false. 

"What is 1 plus plus 2?":
- Already traced, returns false. 

Let me also consider "What is 5 plus 13 + 6?" — the '+' is unsupported.
- body = "5 plus 13 + 6"
- parse_number: 5, p → " plus 13 + 6"
- Loop: skip spaces, p → "plus 13 + 6"
- "plus" matches, p += 4, p → " 13 + 6"
- parse_number: 13, p → " + 6"
- current = 18
- Loop: skip spaces, p → "+ 6"
- No operation matches "+", return false. 

Now, let me reconsider whether the prefix check is too strict. What if the question is "What is 5 ?" (with space before ?)? 
- len = 10, question[9] = '?'. 
- body = "5 " (with trailing space). body_len = 10 - 8 - 1 = 1. Wait, that's wrong.

Let me recount. "What is 5 ?" 
W-h-a-t-space = 5
i-s-space = 3 (total 8)
5 = 1 (total 9)
space = 1 (total 10)
? = 1 (total 11)

So len = 11. prefix_len = 8. body_len = 11 - 8 - 1 = 2. body = "5 " (the "5" and the space). 
- parse_number: skip spaces (none before 5), parse 5, end points to the space after 5. *end = ' ', valid. p → " "
- Loop: skip spaces, p → ""
- Loop exits.
- result = 5. 

Hmm wait, but is "What is 5 ?" a valid input? The task examples don't have a space before '?'. But my code handles it gracefully. That's fine.

Actually wait, let me reconsider. body_len = len - prefix_len - 1. For "What is 5 ?", len = 11, body_len = 11 - 8 - 1 = 2. memcpy copies question + 8, 2 chars = "5 ". Then body[2] = '\0'. So body = "5 ". Good.

Now, what about a question that's exactly "What is ?"? 
- len = 9. question[8] = '?'. 
- body_len = 9 - 8 - 1 = 0. body = "" (empty).
- parse_number: p → "", strtol fails, return false. 

Good, "What is ?" is rejected.

Let me reconsider the case "What is 5" (no '?'):
- len = 8. question[7] = 's', not '?'. Return false. 

Wait, len = 8, len <= prefix_len (8 <= 8) is true, so return false. Actually even without that check, question[7] = 's' != '?', so return false. Good.

Now let me reconsider "What is 5 plus 13" (no '?'):
- len = 18. question[17] = '3', not '?'. Return false. Good.

Alright, I think the implementation is solid. Let me also think about whether I need to handle the case where result is NULL. I added a NULL check. Good.

Let me reconsider the malloc. If body_len is 0, malloc(1) is fine.

Actually, wait. There's a subtle issue. What if len == prefix_len exactly? Then len <= prefix_len is true, return false. But that would be "What is " with no body. Good.

What if len == prefix_len + 1? Then body_len = 0. That's "What is ?". Handled above.

Let me also double check: the condition `len <= prefix_len`. If len == prefix_len, that's "What is " (8 chars, no '?'). question[7] = ' ', not '?'. So even without the len check, it returns false. But the len check is a good safety. Actually, if len < prefix_len, then question[len-1] might be accessed... no, len >= 1 always for a non-empty string. But if len < prefix_len, strncmp still works (compares min length). And question[len-1] is the last char. Hmm, if len < prefix_len, we'd still check question[len-1] != '?'. That's fine. But the len <= prefix_len check catches it first. Actually, let me keep it simple.

Wait, there's actually a subtle bug potential. If the string is shorter than prefix but happens to... no, strncmp handles it. Let me not overthink.

Let me reconsider: should I check `len <= prefix_len`? If len == prefix_len, body is empty. If len < prefix_len, also empty-ish. The check ensures we don't do weird things. Let me keep `if (len <= prefix_len || question[len - 1] != '?')`.

Hmm, actually if len == prefix_len, then question[len-1] = question[7] = ' ' (the space in "What is "). Not '?'. So it returns false anyway. But the explicit check is clearer. Let me keep it.

Now, let me reconsider one more time the number parsing and the "large numbers" requirement. The task says "Handle large numbers and negative numbers." I interpret this as: numbers can be large (like 1000000) and negative (like -5). My strtol handles both. For truly overflowint numbers, I return false. I think that's fine.

Actually, wait. Let me reconsider. What if the test expects a number like 1000000 to work? strtol handles it, and it fits in int. Good. What about a number like 3000000000 (3 billion)? That overflows 32-bit int. My check returns false. Is that correct? Well, there's no valid int result, so false is reasonable. But I'm not sure the test would include such a case. Let me keep the check to avoid UB.

Hmm, actually, let me reconsider. Some test suites might test "What is 1000000?" expecting 1000000. That works. Let me keep my implementation.

Let me also reconsider: the task says return the answer as an integer. So int is the right type.

Now, let me reconsider the header file. It's given:
```c
#ifndef WORDY_H
#define WORDY_H

#include <stdbool.h>

bool answer(const char *question, int *result);

#endif
```



Time is up. Stop thinking and write the final answer now.