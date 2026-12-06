Let me analyze this task carefully.

I need to implement an expression evaluator in Rust. Let me break down the requirements.

## Tokens
- Split text into tokens left to right, skipping spaces
- A token is:
  - a number (ASCII digits)
  - a name (ASCII letter or `_`, then ASCII letters, digits or `_`)
  - one of `+ - * / % ^ ( )`
- Any other character is `UnexpectedChar(position)` where position is byte offset
- This check covers the whole text before anything else

## Grammar (from lowest to highest priority)
- `+` and `-` between two operands, left to right
- `*`, `/`, `%`, left to right
- `-` in front of an operand (can repeat: `--3` is 3)
- `^` (power), right to left; right side may start with `-`: `2^-1` is valid
- a number, a name, or an expression in parentheses

So `-2^2` is -4 and `2^3^2` is 512.

Syntax errors, first from left:
- `UnexpectedEnd`: text ends where operand or `)` is needed (also empty text)
- `UnexpectedToken(position)`: token that can't be there, e.g. `1 2`, `(1))`, `* 3`, `()`

## Evaluation
Only text without syntax errors is evaluated. Left operand computed before right one, first error stops everything:
- `UnknownVariable(name)`
- `DivisionByZero` for `/` and `%` by 0
- `NegativeExponent`
- `Overflow` when a number in text or any result doesn't fit in i64 (includes `9223372036854775808` even after `-`)

`/` and `%` work like Rust operators on i64; `0^0` is 1.

`EvalError` is a standard error comparable with `==` and prints with `{}` as:
- `unexpected character at 3`
- `unexpected end`
- `unexpected token at 3`
- `unknown variable: rate`
- `division by zero`
- `negative exponent`
- `overflow`

Let me think about the design.

First, I need to implement `Display` and `PartialEq` for `EvalError`. Since the enum has fields, I can derive `PartialEq` and `Eq`. For `Display`, I need to implement it manually.

Wait, the task says "do not edit" the read-only files but `src/lib.rs` is editable. So I can add `impl Display` and derive `PartialEq`.

Let me think about whether to derive PartialEq. The enum variants have fields. Deriving `PartialEq` will work for comparison with `==`. Let me add `#[derive(PartialEq, Eq)]`.

Now let me design the parser and evaluator.

### Tokenizer

```rust
enum Token {
    Number(i64),  // but overflow...
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}
```

Actually, I need to be careful with overflow during tokenization. A number that doesn't fit in i64 is an Overflow error. Let me store the raw number string and parse it later, or parse it during tokenization and return Overflow.

Wait, but the tokenizer check "covers the whole text before anything else". So I think the tokenizer should first validate all characters, then... hmm. Let me re-read.

"Any other character is the error `UnexpectedChar(position)`, where the position is a byte offset. This check covers the whole text before anything else."

So the tokenizer scans through the whole text. If it finds an unexpected character, it returns `UnexpectedChar(position)`. This is the first check.

But what about overflow of a number? That's an evaluation error. So maybe the tokenizer stores the number as a string, and then during evaluation we parse it and check overflow.

Actually, let me think. The tokenizer produces tokens. Then the parser builds an AST. Then the evaluator evaluates the AST. Overflow of a number could be detected during parsing of the number token.

Let me think about the order. "This check covers the whole text before anything else." refers to the UnexpectedChar check. So first we scan all characters to make sure they're valid. Then we tokenize.

Hmm, but actually the tokenizer naturally scans left to right. Let me just tokenize, and if I hit an unexpected char, return UnexpectedChar with the position.

Let me think about whether overflow should be checked during tokenization or evaluation. The spec says overflow is an evaluation error. And "a number in the text ... does not fit in an i64". So I think we should store the number as a string (or as bytes) and parse it during evaluation.

Actually, let me reconsider. Let me store the number token with its string representation. Then during evaluation, parse it.

Let me design:

```rust
enum Token {
    Num(String),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}
```

Wait, but for the position of UnexpectedToken, I need positions. Let me store positions too.

Actually, let me think about the parser. The parser reads tokens and builds an AST. When there's a syntax error, I need the position of the token. So tokens should carry positions.

Let me store tokens as:

```rust
struct Token {
    kind: TokenKind,
    pos: usize,
}
```

where TokenKind is:

```rust
enum TokenKind {
    Num(String),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
}
```

Hmm, but actually for the position, I need the byte offset of the token. Let me store the position where the token starts.

Let me think about the grammar more carefully.

### Grammar

Let me define the grammar with a recursive descent parser.

```
expr    := addsub
addsub  := muldiv (('+' | '-') muldiv)*
muldiv  := unary (('*' | '/' | '%') unary)*
unary   := ('-')* power
power   := primary ('^' unary)?    // right to left, right side may start with '-'
primary := number | name | '(' expr ')'
```

Wait, let me check the precedence and the unary minus.

"- `+` and `-` between two operands, left to right" — so addsub.
"- `*`, `/` and `%`, left to right" — so muldiv.
"- `-` in front of an operand (it can repeat: `--3` is 3)" — so unary.
"- `^` (power), right to left; its right side may start with `-`: `2^-1` is a valid expression" — so power.

Let me verify: `-2^2` is -4. So unary minus applies to `2^2`. With my grammar:
- expr = addsub
- addsub = muldiv
- muldiv = unary
- unary = '-' power = '-' (2^2) = -(4) = -4. 

`2^3^2` is 512. So power is right associative.
- power = primary '^' unary = 2 '^' (3 '^' 2) = 2 '^' (3 '^' 2). Wait, unary = '-'* power, so 3 '^' 2 is parsed as unary which is power = 3 '^' 2 = 9. Then 2 '^' 9 = 512. 

`2^-1` is valid. power = primary '^' unary = 2 '^' unary. unary = '-' power = '-' 1 = -1. So 2 '^' -1. But wait, that would be a negative exponent! Hmm.

Wait, `2^-1` — is that an error (NegativeExponent)? The spec says "its right side may start with `-`: `2^-1` is a valid expression". So it's a valid expression syntactically. But evaluating it would give NegativeExponent. Hmm, but 2^-1 = 0.5 which isn't an integer. Let me re-read.

"- `NegativeExponent`;" — so a negative exponent is an error. So `2^-1` is syntactically valid but evaluates to NegativeExponent error. OK.

Actually wait, let me reconsider. The spec says `2^-1` is a valid expression. It's valid syntactically. When evaluated, it would trigger NegativeExponent. That's fine.

Let me double check the power grammar. `power := primary ('^' unary)?`. Right associative because the right side is `unary` which can contain another power.

Let me verify `-2^2` = -4 again. 
- unary: sees '-', then power.
- power: primary = 2, then '^', then unary.
- unary: power = 2... wait no.

Let me redo. `-2^2`:
- addsub -> muldiv -> unary
- unary: sees '-', consume it. Now unary = '-' unary'.
- unary': power
- power: primary = 2. Then sees '^'. So power = 2 '^' unary''.
- unary': power = 2 '^' unary. unary = '-' power = '-' 2 = -2. So power = 2 ^ -2.

Wait, that gives 2 ^ -2 which is negative exponent. That's wrong!

Hmm, let me reconsider. `-2^2` should be -4.

Let me reconsider the grammar. The issue is how unary minus interacts with power.

`-2^2` = -(2^2) = -4. So the unary minus applies to the whole `2^2`, not just to 2.

So the grammar should be:
```
unary := ('-')* power
power := primary ('^' unary)?
```

Wait let me redo with this. `-2^2`:
- unary: sees '-', consume. unary = '-' unary'.
- unary': power
- power: primary = 2. sees '^'. power = 2 '^' unary''.
- unary': power = 2. So power = 2 ^ 2 = 4.
- unary = '-' 4 = -4. 

Wait, but I need to be careful. Let me re-examine. In `power := primary ('^' unary)?`, the right side of ^ is `unary`. For `-2^2`:
- After `2 ^`, we have `2`. So unary = power = 2 (no more ^). So power = 2 ^ 2 = 4. Then unary = -4. 

For `2^-1`:
- power: primary = 2. sees '^'. power = 2 '^' unary.
- unary: sees '-', consume. unary = '-' unary'. unary' = power = 1. So unary = -1.
- power = 2 ^ -1. This is a negative exponent, error.

OK so this grammar works. Let me double-check `2^3^2`:
- power: primary = 2. sees '^'. power = 2 '^' unary.
- unary: power. power: primary = 3. sees '^'. power = 3 '^' unary. unary = power = 2. So power = 3 ^ 2 = 9. unary = 9.
- power = 2 ^ 9 = 512. 

Now, wait. There's a subtlety. In `power := primary ('^' unary)?`, the right operand of ^ is `unary`. But `unary` can start with '-'. So `2^-1` works. But what about `2^-3^2`? Let me think. That would be 2 ^ (-3^2)? Or 2 ^ ((-3)^2)?

Hmm. unary = '-'* power. So `-3^2`: unary sees '-', then power = 3 ^ 2 = 9, so unary = -9. So `2^-3^2` = 2 ^ (-9) = negative exponent.

Actually wait, is that right? Let me think about `2^-3^2`. The right side of the first ^ is unary. unary = '-' power. power = 3 ^ 2 = 9. So unary = -9. So 2 ^ -9. Yeah.

Hmm, but actually there might be ambiguity. Let me not worry about it; the grammar is well-defined.

Let me reconsider: is the unary minus part of power's right operand, or is it separate? Let me re-read the spec.

"- `-` in front of an operand (it can repeat: `--3` is 3);" — this is the unary level.
"- `^` (power), right to left; its right side may start with `-`: `2^-1` is a valid expression;" — power level.

So the structure is:
```
addsub := muldiv (('+'|'-') muldiv)*
muldiv := unary (('*'|'|'|'%') unary)*
unary := ('-')* power
power := primary ('^' unary)?
primary := number | name | '(' expr ')'
```

Wait, but there's a question: in `power := primary ('^' unary)?`, should the right side be `unary` or `power`? If it's `unary`, then `2^-1` works because unary can be '-' power. If it's `power`, then `2^-1` wouldn't work (since power doesn't handle leading '-').

The spec says `2^-1` is valid, so the right side must be `unary`. Let me use `unary`.

But wait, there's a subtlety with `-2^2`. Let me re-examine. If power's right side is `unary`, then for `-2^2`:
- unary: '-', then power.
- power: primary = 2, '^', unary.
- unary: power = 2 (no leading '-'). So power = 2 ^ 2 = 4.
- unary = -4. Good.

Now what about `2^2^3`? 
- power: primary = 2, '^', unary.
- unary: power. power: primary = 2, '^', unary. unary: power = 3. power = 2 ^ 3 = 8. unary = 8. power = 2 ^ 8 = 256.

Wait, that's 2^(2^3) = 2^8 = 256. Right to left. Good.

Hmm wait, but I need to double-check the associativity. `2^3^2` should be 512 = 2^(3^2) = 2^9 = 512. Let me redo:
- power: primary = 2, '^', unary.
- unary: power. power: primary = 3, '^', unary. unary: power = 2. power = 3 ^ 2 = 9. unary = 9. power = 3 ^ 2 = 9. unary = 9.
- power = 2 ^ 9 = 512. 

Now let me think about the primary and parentheses.

`primary := number | name | '(' expr ')'`.

For `(1))`: after parsing `(1)`, we have `)` left. The parser for the outer expression... hmm. Let me think about how errors are detected.

Actually, let me think about the overall structure. The top-level is `expr`. After parsing `expr`, we should be at the end of tokens. If there are leftover tokens, that's a syntax error.

Let me think about `1 2`:
- expr = addsub = muldiv = unary = power = primary = 1.
- Then back in muldiv, no '*' etc. Back in addsub, no '+' etc. Back in expr, done.
- Now we have token `2` left. This is UnexpectedToken.

For `(1))`:
- expr = ... = primary = '(' expr ')' = (1).
- Back up, we have `)` left. In the top-level expr, after parsing, we check for leftover. `)` is leftover. UnexpectedToken.

Hmm, but wait. Where does the position come from? For `1 2`, the leftover token is `2` at some position. For `(1))`, the leftover `)` is at some position.

Actually, let me reconsider. Let me think about how to detect leftover tokens. After parsing the top-level expr, if there are more tokens, the first one is UnexpectedToken(position).

But actually, I realize the recursive structure might naturally produce errors. Let me think about `()`:
- primary: sees '('. Parse expr inside. expr = addsub = ... = primary. But next token is ')'. primary expects number/name/'('. It's ')'. So this is UnexpectedEnd (operand needed). Position... hmm.

Wait, `()` — after '(', we need an expr, which needs an operand. The next token is ')'. So UnexpectedEnd. But what position? Let me think. The spec lists `()` as an example of UnexpectedToken. Wait:

"UnexpectedToken(position): a token that cannot be there, for example in `1 2`, `(1))`, `* 3`, `()`."

Hmm, so `()` is UnexpectedToken, not UnexpectedEnd? Let me re-read.

"UnexpectedEnd: the text ends where an operand or a `)` is needed (also for an empty text);"
"UnexpectedToken(position): a token that cannot be there, for example in `1 2`, `(1))`, `* 3`, `()`."

So `()` is UnexpectedToken. But `()` — after '(', we need an operand, but we have ')'. Is ')' an "unexpected token" or is it "unexpected end"?

Hmm. Let me think. The difference: UnexpectedEnd is when the text ENDS where an operand or ')' is needed. In `()`, the text doesn't end after '('; there's a ')'. So it's not "text ends". Instead, there's a ')' token that can't be there. So it's UnexpectedToken.

Wait, but the ')' is a token. So when we're parsing an operand (primary) and we see ')', that's an unexpected token. Whereas if we see end-of-text, that's UnexpectedEnd.

Let me reconsider. In primary, we expect a number, name, or '('. If we see:
- end of tokens: UnexpectedEnd
- ')' or any other token: UnexpectedToken(position)

Hmm, but actually let me reconsider `* 3`. That's `*` then `3`. 
- expr = addsub = muldiv = unary = power = primary. primary expects number/name/'/'. It's '*'. So UnexpectedToken(position of '*').

OK so the rule is: when we need an operand (in primary) or a ')', and we find:
- end of tokens: UnexpectedEnd
- some token: UnexpectedToken(position)

Wait, but for the ')' case. Let me reconsider. When parsing `expr` inside parentheses, after parsing the inner expr, we expect ')'. If we find end of tokens, that's UnexpectedEnd. If we find some other token, that's UnexpectedToken.

Hmm, let me reconsider `()`. After '(', parse expr. expr = addsub = ... = primary. primary sees ')'. Since it's not end of tokens (there's a ')'), it's UnexpectedToken. Position of ')'.

Wait, but actually, let me reconsider. Is ')' treated as "end of tokens" in some sense? No. ')' is a token. So it's UnexpectedToken.

Let me reconsider the case where we need a ')' but text ends. E.g., `(1`. 
- primary: '(', parse expr = 1. Then expect ')'. But text ends. So UnexpectedEnd.

And `(` alone:
- primary: '(', parse expr. expr = primary. Sees end of tokens. UnexpectedEnd.

And empty text:
- expr = addsub = ... = primary. Sees end of tokens. UnexpectedEnd.

OK let me now think about the structure of the parser more carefully.

I'll write a recursive descent parser that returns `Result<AST, EvalError>`.

Let me define the AST:

```rust
enum Expr {
    Num(i64),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Mod(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
}
```

Then evaluate the AST.

Actually, I could evaluate on the fly during parsing, but the spec says "The left operand is computed before the right one, and the first error stops everything". So I need left-to-right evaluation. If I parse first then evaluate, the evaluation order is determined by the AST traversal, which I can make left-to-right. That's fine.

But wait, there's a subtlety. Overflow during tokenization. If I store numbers as strings and parse during evaluation, then overflow is detected during evaluation. But the spec says overflow is an evaluation error. Let me store numbers as strings.

Hmm, but actually, let me reconsider. Let me store the number as a string in the token, and during evaluation, parse it. Actually, I could parse it during parsing (building AST) and store as i64, checking overflow then. But the order of operations... Let me think.

Actually, the cleanest is: tokenizer produces tokens with number strings. Parser builds AST. Evaluator evaluates AST, parsing numbers and checking overflow.

But wait, there's a subtlety about when overflow is checked. Consider `9223372036854775808` (2^63). This overflows i64. It should be an Overflow error. When? During evaluation. But actually, it doesn't matter much when it's checked as long as it's checked. Let me parse numbers during evaluation.

Hmm, but actually, let me reconsider. Let me parse numbers during tokenization or parsing, and store as i64 with overflow check. Actually, let me just store as string and parse during evaluation to keep it simple and ensure overflow is an evaluation error.

Wait, but there's a subtle issue. Let me re-read: "Overflow when a number in the text or any result does not fit in an i64 (this includes 9223372036854775808 even when it follows a -)."

So `9223372036854775808` overflows. And `-9223372036854775808` — the number 9223372036854775808 overflows even before applying the minus. So we check the number itself.

OK let me parse numbers as i64. `i64::from_str`. `9223372036854775808` = 2^63 which is > i64::MAX (2^63 - 1). So `i64::from_str("9223372036854775808")` fails. Good, Overflow.

For `-9223372036854775808`: the number token is `9223372036854775808`, which overflows. So even though `-9223372036854775808` = -2^63 which fits in i64 (i64::MIN = -2^63), the number itself overflows. So we get Overflow. Good, that matches "even when it follows a -".

So I parse the number string as i64, and if it fails, Overflow.

Now, let me think about the evaluation of operations.

For `+`, `-`, `*`: use checked_add, checked_sub, checked_mul. If overflow, return Overflow.

For `/`, `%`: check if divisor is 0, return DivisionByZero. Otherwise, use i64 division. But wait, can i64 division overflow? `i64::MIN / -1` overflows. Hmm. Let me think. `(-9223372036854775808) / -1` = 9223372036854775808 which overflows. So I should check for that too. Rust's `/` would panic. So I need to handle it. Let me use checked_div and checked_rem, but first check for zero divisor.

Actually, `i64::MIN / -1` — Rust panics in debug, wraps in release. Let me use checked_div which returns None for overflow. So:
- if divisor == 0: DivisionByZero
- else: checked_div. If None: Overflow. Else: result.

Wait, but does the spec consider `i64::MIN / -1` as Overflow? "Overflow when ... any result does not fit in an i64". `i64::MIN / -1` = 2^63 which doesn't fit. So yes, Overflow.

For `%`: similar. `i64::MIN % -1` = 0, but Rust... actually `i64::MIN % -1` — let me think. In Rust, `i64::MIN % -1` panics? Let me recall. Actually, `a % b` where b = -1... The result of `%` is `a - (a/b)*b`. For `i64::MIN % -1`, `i64::MIN / -1` overflows, so it panics. So checked_rem would return None. Hmm, but actually the mathematical result would be 0. Let me just use checked_rem and if None, Overflow.

Actually wait, let me reconsider. Let me check Rust semantics. `i64::MIN % -1`:
- Rust docs: "This will panic if self == i64::MIN and rhs == -1".

So yes, it panics. So I use checked_rem. If None, Overflow. But mathematically `i64::MIN % -1 = 0`. Hmm. But the spec says "/ and % work like the Rust operators on i64". So if Rust panics, we should... return Overflow? I think Overflow is the reasonable interpretation. Let me use checked operations.

Actually, let me reconsider. The spec says "/ and % work like the Rust operators on i64". This suggests using the Rust operators. But Rust operators panic on overflow (in debug) or wrap (in release). Since we want to detect overflow, we should use checked operations and return Overflow. For the zero divisor, we return DivisionByZero.

Let me handle:
- `/`: if rhs == 0, DivisionByZero. Else checked_div. If None, Overflow. Else result.
- `%`: if rhs == 0, DivisionByZero. Else checked_rem. If None, Overflow. Else result.

For `^` (power): 
- If exponent is negative: NegativeExponent.
- Compute power. Need to check overflow.
- `0^0` is 1.
- Use a safe power function that checks overflow.

Let me write a power function:

```rust
fn pow(base: i64, exp: i64) -> Result<i64, EvalError> {
    if exp < 0 {
        return Err(EvalError::NegativeExponent);
    }
    // compute base^exp with overflow check
    let mut result: i64 = 1;
    let mut b = base;
    let mut e = exp as u32; // exp >= 0
    // but exp could be large... exp as u32 might overflow if exp > u32::MAX. But exp is i64, and if exp is huge, base^exp overflows anyway (unless base is 0 or 1).
    ...
}
```

Hmm, let me think. exp is i64 and >= 0. If exp is very large (like 2^62), then base^exp overflows unless base is 0, 1, or -1 (or base is 0 and exp > 0 gives 0). Let me handle carefully.

Actually, let me use a loop with checked_mul:

```rust
fn pow(base: i64, exp: i64) -> Result<i64, EvalError> {
    if exp < 0 {
        return Err(EvalError::NegativeExponent);
    }
    let mut result: i64 = 1;
    let mut b = base;
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            result = result.checked_mul(b).ok_or(EvalError::Overflow)?;
        }
        e >>= 1;
        if e > 0 {
            b = b.checked_mul(b).ok_or(EvalError::Overflow)?;
        }
    }
    Ok(result)
}
```

Wait, but there's an issue. If base is 0 and exp is 0, result = 1. Good (0^0 = 1). If base is 0 and exp > 0, result = 0. Good.

But there's a subtle issue with the exponent being huge. If exp is like 1000000000000, the loop runs about 40 times (log2). That's fine. But b = b*b would overflow quickly and return Overflow. Good.

Wait, but what if base is 1? Then b stays 1, result stays 1. No overflow. Good. If base is -1, b alternates between -1 and 1. result is ±1. Good.

Hmm, but there's a subtle issue: what if exp is i64::MIN? exp < 0, so NegativeExponent. Good.

Actually wait, `e >>= 1` where e is i64. If e is positive, this is fine (logical shift for positive). Good.

Let me double check the power function with `2^10`:
- result = 1, b = 2, e = 10.
- e & 1 = 0. e = 5. b = 4.
- e & 1 = 1. result = 4. e = 2. b = 16.
- e & 1 = 0. e = 1. b = 256.
- e & 1 = 1. result = 4 * 256 = 1024. e = 0. Done.
- result = 1024 = 2^10. 

Now, let me reconsider the evaluation order. The spec says "The left operand is computed before the right one, and the first error stops everything". So in `a + b`, evaluate a first, then b. In my AST traversal, I'll evaluate left child first, then right child. Good.

Now let me think about the tokenizer and positions.

Let me write the tokenizer:

```rust
fn tokenize(text: &str) -> Result<Vec<(TokenKind, usize)>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b' ' {
            i += 1;
            continue;
        }
        let start = i;
        if c.is_ascii_digit() {
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            tokens.push((TokenKind::Num(text[start..i].to_string()), start));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < bytes.len() && (bytes[i].is_ascii_alphabetic() || bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
            tokens.push((TokenKind::Name(text[start..i].to_string()), start));
        } else {
            let tok = match c {
                b'+' => TokenKind::Plus,
                b'-' => TokenKind::Minus,
                b'*' => TokenKind::Star,
                b'/' => TokenKind::Slash,
                b'%' => TokenKind::Percent,
                b'^' => TokenKind::Caret,
                b'(' => TokenKind::LParen,
                b')' => TokenKind::RParen,
                _ => return Err(EvalError::UnexpectedChar(start)),
            };
            tokens.push((tok, start));
            i += 1;
        }
    }
    Ok(tokens)
}
```

Wait, the spec says "spaces are skipped". Does it mean only space character ' ' (0x20), or all whitespace? Let me re-read: "The text is first split into tokens, from left to right; spaces are skipped." I'll interpret "spaces" as the space character ' '. But maybe it means all whitespace. Hmm. Let me be safe and only skip ' ' (space). Actually, let me reconsider. The spec says "spaces are skipped". I'll skip only ' '. But what about tabs, newlines? The spec doesn't mention them. Let me only skip ' '. Actually, to be safe, maybe I should skip all ASCII whitespace. Hmm.

Actually, let me reconsider. The UnexpectedChar error is for "Any other character". If I skip only ' ', then a tab would be UnexpectedChar. If I skip all whitespace, then a tab is skipped. The spec is ambiguous. Let me go with only ' ' (space) to be literal. Actually, wait, let me reconsider. Let me think about what's most likely intended.

Hmm, "spaces are skipped" — I think this means the space character. Let me only skip ' '. If there are tests with tabs, they'd expect UnexpectedChar. But I'm not sure. Let me go with only ' '.

Actually, you know what, let me reconsider. Let me think about it more carefully. The problem is from a competitive programming / test-driven context. Let me just skip ' ' (0x20). That's the most literal interpretation.

Hmm, but actually, I realize I should double-check: are there other whitespace characters that might appear? Let me just handle ' ' for now. If needed, I can expand.

Wait, actually, let me reconsider. Let me skip only ' '. Let me move on.

Now the parser. Let me write a recursive descent parser.

```rust
struct Parser {
    tokens: Vec<(TokenKind, usize)>,
    pos: usize,  // index into tokens
}
```

Methods:
- `peek(&self) -> Option<&(TokenKind, usize)>`
- `next(&mut self) -> Option<(TokenKind, usize)>`

Grammar:
```
expr := addsub
addsub := muldiv (('+' | '-') muldiv)*
muldiv := unary (('*' | '/' | '%') unary)*
unary := ('-')* power
power := primary ('^' unary)?
primary := number | name | '(' expr ')'
```

Let me write:

```rust
impl Parser {
    fn parse_expr(&mut self) -> Result<Expr, EvalError> {
        self.parse_addsub()
    }
    
    fn parse_addsub(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_muldiv()?;
        loop {
            match self.peek() {
                Some((TokenKind::Plus, _)) => {
                    self.next();
                    let right = self.parse_muldiv()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Some((TokenKind::Minus, _)) => {
                    self.next();
                    let right = self.parse_muldiv()?;
                    left = Expr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }
    
    fn parse_muldiv(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some((TokenKind::Star, _)) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Some((TokenKind::Slash, _)) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                Some((TokenKind::Percent, _)) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Expr::Mod(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }
    
    fn parse_unary(&mut self) -> Result<Expr, EvalError> {
        let mut neg = false;
        let mut count = 0;
        while matches!(self.peek(), Some((TokenKind::Minus, _))) {
            self.next();
            count += 1;
        }
        neg = count % 2 == 1;
        let mut expr = self.parse_power()?;
        if neg {
            expr = Expr::Neg(Box::new(expr));
        }
        Ok(expr)
    }
    
    fn parse_power(&mut self) -> Result<Expr, EvalError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some((TokenKind::Caret, _))) {
            self.next();
            let exp = self.parse_unary()?;
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }
    
    fn parse_primary(&mut self) -> Result<Expr, EvalError> {
        match self.peek() {
            Some((TokenKind::Num(s), _)) => {
                self.next();
                let n: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
                Ok(Expr::Num(n))
            }
            Some((TokenKind::Name(s), _)) => {
                self.next();
                Ok(Expr::Var(s.clone()))
            }
            Some((TokenKind::LParen, _)) => {
                self.next();
                let expr = self.parse_expr()?;
                match self.next() {
                    Some((TokenKind::RParen, _)) => Ok(expr),
                    _ => Err(EvalError::UnexpectedToken(...)),  // need position
                }
            }
            Some((_, pos)) => {
                // unexpected token
                Err(EvalError::UnexpectedToken(pos))
            }
            None => {
                Err(EvalError::UnexpectedEnd)
            }
        }
    }
}
```

Wait, there's an issue with the primary parsing. When we're in primary and we see ')', should it be UnexpectedToken or UnexpectedEnd? Let me reconsider.

For `()`: after '(', we parse expr -> addsub -> ... -> primary. primary sees ')'. Since ')' is a token (not end), it's UnexpectedToken. Position of ')'.

But wait, the spec says `()` is UnexpectedToken. Let me double check with my logic. In primary, we see ')' which is Some((TokenKind::RParen, pos)). So we return UnexpectedToken(pos). Good.

But hold on. Let me reconsider the case where primary sees end of tokens. E.g., `(1` — after '(', parse expr = 1. Then expect ')'. We call parse_expr which goes to primary. primary sees end of tokens (None). Returns UnexpectedEnd. Good.

And `

Time is up. Stop thinking and write the final answer now.