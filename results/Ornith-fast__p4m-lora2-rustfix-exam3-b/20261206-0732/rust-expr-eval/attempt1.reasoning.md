Let me analyze this task carefully.

I need to implement an expression evaluator in Rust. Let me break down the requirements.

## Tokens
- Split text into tokens left to right, skip spaces
- Token types:
  - Number: ASCII digits
  - Name: ASCII letter or `_`, then ASCII letters, digits or `_`
  - Operators: `+ - * / % ^ ( )`
- Any other character → `UnexpectedChar(position)` where position is byte offset
- This check covers the whole text before anything else

## Grammar (lowest to highest priority)
- `+` and `-` between two operands, left to right
- `*`, `/`, `%`, left to right
- `-` in front of an operand (can repeat: `--3` is 3)
- `^` (power), right to left; right side may start with `-`: `2^-1` is valid
- number, name, or expression in parentheses

So:
- `-2^2` is -4 (unary minus applies to 2, then power)
- `2^3^2` is 512 (right associative)

Syntax errors, first from left:
- `UnexpectedEnd`: text ends where operand or `)` needed (also empty text)
- `UnexpectedToken(position)`: token that can't be there, e.g. `1 2`, `(1))`, `* 3`, `()`

## Evaluation
- Only text without syntax errors is evaluated
- Left operand computed before right one, first error stops everything:
  - `UnknownVariable(name)`
  - `DivisionByZero` for `/` and `%` by 0
  - `NegativeExponent`
  - `Overflow` when a number in text or any result doesn't fit in i64 (includes `9223372036854775808` even after `-`)

- `/` and `%` work like Rust operators on i64; `0^0` is 1

## EvalError display
- `UnexpectedChar(3)` → "unexpected character at 3"
- `UnexpectedEnd` → "unexpected end"
- `UnexpectedToken(3)` → "unexpected token at 3"
- `UnknownVariable("rate")` → "unknown variable: rate"
- `DivisionByZero` → "division by zero"
- `NegativeExponent` → "negative exponent"
- `Overflow` → "overflow"

Let me design the implementation.

### Step 1: Tokenization

I'll create a `Token` enum:
```rust
enum Token {
    Number(i64),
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

Wait, but numbers could overflow. Let me think. The task says `Overflow` when a number in the text doesn't fit in i64. So I should parse the number as bytes and check for overflow.

Actually, let me store the number as a string or as i64. Let me parse it carefully to detect overflow.

Let me tokenize into a vector of tokens first, checking for unexpected characters.

```rust
enum Tok {
    Num(String),  // store as string to handle overflow later, or parse to i64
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

Actually, let me parse numbers to i64 during tokenization, detecting overflow. But wait—the overflow check for numbers should happen during evaluation? Let me re-read.

"`Overflow` when a number in the text or any result does not fit in an `i64`"

Hmm, so a number in the text that doesn't fit → Overflow. This could be detected during tokenization or evaluation. Let me detect it during tokenization and store as i64, or detect during evaluation.

Actually, let me think about the order of errors. The task says "This check covers the whole text before anything else" for UnexpectedChar. So tokenization (checking for unexpected chars) happens first. Then syntax checking. Then evaluation.

But overflow of a number... should it be detected during tokenization or evaluation? Let me think about `1 2` — that's a syntax error (UnexpectedToken). And `9223372036854775808` is overflow.

I think it's cleaner to detect number overflow during tokenization since it's a property of the token itself. But let me consider: the position matters for some errors. Overflow doesn't have a position. Let me detect it during tokenization.

Actually wait, let me reconsider. Let me store numbers as i64 during tokenization and return Overflow if it doesn't fit. That seems reasonable.

Hmm, but actually there might be subtlety. Let me re-read: "Overflow when a number in the text or any result does not fit in an i64 (this includes 9223372036854775808 even when it follows a -)."

So `9223372036854775808` is `2^63` which is `i64::MAX + 1`. Even with a leading `-`, like `-9223372036854775808`, that's `-2^63` which... wait, `-2^63` = `-9223372036854775808` which IS `i64::MIN`. But the task says it's overflow. So the check is on the number itself (the literal `9223372036854775808`), not on the final signed value. So `-9223372036854775808` → the number `9223372036854775808` overflows → Overflow.

OK so I'll parse the digit sequence as an unsigned value and check if it fits in i64 (i.e., <= i64::MAX). If the digit sequence represents a value > i64::MAX, it's overflow.

Let me write a helper:
```rust
fn parse_number(s: &str) -> Result<i64, EvalError> {
    // s is the digit string
    let mut val: i64 = 0;
    for c in s.chars() {
        let d = (c as u8 - b'0') as i64;
        val = val.checked_mul(10).and_then(|v| v.checked_add(d))
            .ok_or(EvalError::Overflow)?;
    }
    Ok(val)
}
```

This handles overflow correctly since we check against i64::MAX.

Wait, but what about leading zeros? Like `007`? That should be fine, parses to 7. The task doesn't mention anything special about leading zeros.

### Step 2: Parser

Grammar (lowest to highest priority):
- `expr := term (('+' | '-') term)*`
- `term := factor (('*' | '/' | '%') factor)*`
- `factor := '-' factor | power`
- `power := unary ('^' power)?` — wait, let me think about the priority.

Let me re-read:
- `+` and `-` between two operands, left to right;
- `*`, `/` and `%`, left to right;
- `-` in front of an operand (it can repeat: `--3` is 3);
- `^` (power), right to left; its right side may start with `-`: `2^-1` is a valid expression;
- a number, a name, or an expression in parentheses.

So the precedence from lowest to highest:
1. `+`, `-` (binary)
2. `*`, `/`, `%`
3. unary `-`
4. `^` (right associative, right side may start with `-`)
5. primary (number, name, paren expr)

Wait, but there's a subtlety. Let me think about `-2^2` = -4. So unary minus has lower precedence than `^`. That means `-2^2` = `-(2^2)` = -4. Yes.

And `2^-1` is valid, so the right side of `^` may start with `-`. So `^`'s right operand is a `factor` (which can have unary minus).

Let me define the grammar:

```
expr    := term (('+' | '-') term)*
term    := factor (('*' | '/' | '%') factor)*
factor  := '-' factor | power
power   := primary ('^' factor)?
primary := number | name | '(' expr ')'
```

Wait, let me check. In `power := primary ('^' factor)?`, the right side of `^` is a `factor`, which can have unary minus. So `2^-1` → primary=2, `^`, factor = `-1` = -1. So `2^-1`. Good.

And `-2^2`: expr → term → factor → `-` factor → `-` power. power → primary=2, `^`, factor=2. So power = 2^2 = 4. Then factor = -4. Then term = -4, expr = -4. Good, -4.

And `2^3^2`: power → primary=2, `^`, factor. factor → power → primary=3, `^`, factor → primary=2. So factor = 3^2 = 9. Then power = 2^9 = 512. Good, right associative.

Let me double check `2^-1`: power → primary=2, `^`, factor. factor → `-` factor → `-` power → primary=1. So factor = -1. power = 2^-1. Good.

Now for the `power` rule, the right side is `factor`. Let me reconsider. Actually, let me make sure the right side of `^` can be a full factor (with unary minus and nested power). Yes.

Hmm wait, but what about `2^-3^2`? Let me think. power → primary=2, `^`, factor. factor → `-` factor → `-` power. power → primary=3, `^`, factor → primary=2. So inner = 3^2 = 9. factor = -9. power = 2^-9. Hmm, is that right? The right side of the first `^` is `-3^2`. Since unary minus binds tighter than... wait no. Let me reconsider.

Actually `-3^2`: factor → `-` factor → `-` power → `-` (3^2) = -9. So yes, `-3^2` = -9. And `2^-3^2` = 2^(-3^2) = 2^(-9). That seems consistent with the grammar.

OK let me now think about the parser structure. I'll write a recursive descent parser.

```rust
struct Parser {
    tokens: Vec<Tok>,
    pos: usize,
}
```

Let me define the parse functions.

```rust
fn parse_expr(&mut self) -> Result<i64, EvalError> {
    let mut left = self.parse_term()?;
    loop {
        match self.peek() {
            Some(Plus) => { self.advance(); let right = self.parse_term()?; left = left.checked_add(right).ok_or(EvalError::Overflow)?; }
            Some(Minus) => { self.advance(); let right = self.parse_term()?; left = left.checked_sub(right).ok_or(EvalError::Overflow)?; }
            _ => break,
        }
    }
    Ok(left)
}
```

Wait, but I need to handle the evaluation errors (overflow, division by zero, etc.) during parsing since they're interleaved. Let me combine parsing and evaluation.

Actually, the task says "The left operand is computed before the right one, and the first error stops everything". So I compute operands as I parse. Let me do a combined parser/evaluator.

Let me think about the structure. I'll have the parser return i64 values (computed), and propagate errors.

```rust
fn parse_expr(&mut self) -> Result<i64, EvalError> {
    let mut left = self.parse_term()?;
    loop {
        match self.peek() {
            Some(Plus) => {
                self.advance();
                let right = self.parse_term()?;
                left = left.checked_add(right).ok_or(EvalError::Overflow)?;
            }
            Some(Minus) => {
                self.advance();
                let right = self.parse_term()?;
                left = left.checked_sub(right).ok_or(EvalError::Overflow)?;
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_term(&mut self) -> Result<i64, EvalError> {
    let mut left = self.parse_factor()?;
    loop {
        match self.peek() {
            Some(Star) => {
                self.advance();
                let right = self.parse_factor()?;
                left = left.checked_mul(right).ok_or(EvalError::Overflow)?;
            }
            Some(Slash) => {
                self.advance();
                let right = self.parse_factor()?;
                if right == 0 { return Err(EvalError::DivisionByZero); }
                left = left.checked_div(right).ok_or(EvalError::Overflow)?;
            }
            Some(Percent) => {
                self.advance();
                let right = self.parse_factor()?;
                if right == 0 { return Err(EvalError::DivisionByZero); }
                left = left.checked_rem(right).ok_or(EvalError::Overflow)?;
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_factor(&mut self) -> Result<i64, EvalError> {
    if self.peek() == Some(Minus) {
        self.advance();
        let val = self.parse_factor()?;
        return val.checked_neg().ok_or(EvalError::Overflow);
    }
    self.parse_power()
}

fn parse_power(&mut self) -> Result<i64, EvalError> {
    let base = self.parse_primary()?;
    if self.peek() == Some(Caret) {
        self.advance();
        let exp = self.parse_factor()?;  // right side may start with '-'
        if exp < 0 { return Err(EvalError::NegativeExponent); }
        // compute base^exp with overflow check
        return power(base, exp);
    }
    Ok(base)
}

fn parse_primary(&mut self) -> Result<i64, EvalError> {
    match self.peek() {
        Some(Number(n)) => { self.advance(); Ok(n) }
        Some(Name(s)) => { self.advance(); match vars.get(s.as_str()) { Some(v) => Ok(*v), None => Err(EvalError::UnknownVariable(s.clone())) } }
        Some(LParen) => {
            self.advance();
            let val = self.parse_expr()?;
            match self.peek() {
                Some(RParen) => { self.advance(); Ok(val) }
                _ => Err(self.unexpected_token()),
            }
        }
        Some(RParen) => Err(self.unexpected_end_or_token()),
        None => Err(EvalError::UnexpectedEnd),
        Some(_) => Err(self.unexpected_token()),
    }
}
```

Wait, I need to be careful about the error types. Let me think about the syntax errors.

`UnexpectedEnd`: the text ends where an operand or a `)` is needed (also for empty text).
`UnexpectedToken(position)`: a token that cannot be there.

So in `parse_primary`, if we hit `None` (end of tokens), that's `UnexpectedEnd`. If we hit an `RParen`, that's... hmm. Let me think.

For `()`: we parse `LParen`, then try to parse an expr, which parses a term, factor, power, primary. Primary sees `RParen`. At this point, we need an operand but found `)`. Is this `UnexpectedEnd` or `UnexpectedToken`?

The task says for `()` — it's listed under `UnexpectedToken`. Let me re-read: "UnexpectedToken(position): a token that cannot be there, for example in 1 2, (1)), * 3, ()."

So `()` → UnexpectedToken. The position would be... the position of the `)`? Let me think.

Hmm, so when we're in `parse_primary` and we see `RParen`, that's `UnexpectedToken` with the position of the `)`.

But wait, what about when the text just ends? Like `1 +`. We parse `1`, then `+`, then try to parse a term → factor → power → primary. Primary sees `None` (end). That's `UnexpectedEnd`.

And `1 2`: parse `1`, then parse_expr loop sees... after `1`, next token is `2` (Number). It's not `+` or `-`, so we break out of parse_expr. Return to parse_term, which also doesn't match `*`, `/`, `%`, break. Return to parse_factor, no minus, parse_power, no caret, parse_primary returns 1. Then we're back up the stack. The top-level parse_expr returns 1. But there's a leftover token `2`. So we need to check at the end if there are leftover tokens.

At the top level, after parsing expr, if there are leftover tokens, that's `UnexpectedToken` with the position of the first leftover token.

So for `1 2`, after parsing `1`, leftover is `2` at position 2. → UnexpectedToken(2).

For `(1))`: parse `(1)`, then leftover is `)` at position 4. → UnexpectedToken(4).

For `* 3`: parse_expr → parse_term → parse_factor → parse_power → parse_primary sees `*`. That's not a valid primary start. So it's UnexpectedToken. Position of `*` is 0.

Wait, but `*` is a token that can't be there. In parse_primary, if we see `Star`, that's UnexpectedToken(0).

Hmm, but actually let me reconsider. The distinction between UnexpectedEnd and UnexpectedToken:
- UnexpectedEnd: we're where an operand or `)` is needed, and the text ends (None).
- UnexpectedToken: a token is there that can't be.

So in parse_primary:
- `None` → UnexpectedEnd
- `RParen` → this is a token that can't be there → UnexpectedToken. But wait, is it? Let me reconsider.

Hmm, actually for `()`, the `)` is at position 1. And the expected error is UnexpectedToken. So yes, RParen in parse_primary → UnexpectedToken.

But wait, what about a case like `1 + )`? Parse `1`, `+`, then term → factor → power → primary sees `)`. That's UnexpectedToken(3). Hmm, but is that right? The `)` is a token that can't be there as an operand. Yes, UnexpectedToken.

Actually, wait. Let me reconsider the `RParen` case more carefully. Consider `(1 + )`. Parse `LParen`, parse_expr → `1 + `, then term → ... → primary sees `)`. Now, is this UnexpectedEnd or UnexpectedToken? The text doesn't end here; there's a `)` token. So it's UnexpectedToken(5) (position of `)`).

Hmm, but actually, one could argue that `)` where an operand is needed is "UnexpectedEnd" because the operand is missing. But the task explicitly lists `()` as UnexpectedToken. And in `()`, the `)` is the token present. So I'll treat RParen in parse_primary as UnexpectedToken.

Wait, let me reconsider. Let me re-read the task:

"UnexpectedEnd: the text ends where an operand or a ) is needed (also for an empty text);"

"the text ends where an operand or a ) is needed". So UnexpectedEnd is when the text ENDS. In `()`, the text doesn't end at the `)`; there's a `)` token there. So it's not UnexpectedEnd. It's UnexpectedToken.

"UnexpectedToken(position): a token that cannot be there, for example in 1 2, (1)), * 3, ()."

So `()` → UnexpectedToken. The position is 1 (the `)`).

OK so my logic:
- In parse_primary, if `None` → UnexpectedEnd.
- If `RParen` → UnexpectedToken (position of the `)`).
- If any other operator token → UnexpectedToken.

Wait, but hold on. Let me reconsider. What about when we need a `)` but the text ends? Like `(1 + 2`. Parse `LParen`, parse_expr → `1 + 2`, then back up. At the top level after parse_expr returns 2, we're in the LParen handler. We look for `RParen` but see `None`. That's UnexpectedEnd (text ends where `)` is needed).

So in the LParen handler:
```rust
Some(LParen) => {
    self.advance();
    let val = self.parse_expr()?;
    match self.peek() {
        Some(RParen) => { self.advance(); Ok(val) }
        None => Err(EvalError::UnexpectedEnd),
        Some(_) => Err(self.unexpected_token()),
    }
}
```

Hmm wait, but actually, when parse_expr returns and we're looking for `)`, if we see `None`, that's UnexpectedEnd. If we see some other token, that's UnexpectedToken.

But wait, there's a subtlety. Consider `(1))`. Parse `LParen`, parse_expr → `1`, back up to LParen handler, see `RParen`, advance. Now we return from LParen handler with value 1. Back at top level, parse_expr loop: peek is `RParen`, not `+`/`-`, break. Top level returns 1. Leftover token is `RParen` at position 4. So UnexpectedToken(4). Good.

Now let me reconsider the primary function for RParen. Actually, I realize I should think about whether RParen in primary should be UnexpectedToken or something else.

Let me reconsider `()`. Parse LParen, advance. parse_expr → parse_term → parse_factor → parse_power → parse_primary. Peek is RParen. 

Now, the question: is RParen here "a token that cannot be there" (UnexpectedToken) or "text ends where operand needed" (UnexpectedEnd)? Since there's a token present (RParen), it's UnexpectedToken. Position 1.

So in parse_primary:
```rust
Some(RParen) => Err(EvalError::UnexpectedToken(self.current_position())),
```

Hmm, but wait. Let me reconsider. Actually, I wonder if there's a subtlety where RParen should give UnexpectedEnd in some contexts. Let me think about `(1 + 2)`. That's fine. `((1))`. Fine. 

What about just `)`? Parse expr → term → factor → power → primary sees RParen. UnexpectedToken(0). Is that right? A lone `)` — the text doesn't end, there's a `)` token. So UnexpectedToken(0). Seems right.

OK let me now think about the position tracking. I need byte offsets. Let me store the position with each token, or track it during parsing.

Let me store positions in the token list. Actually, let me store tokens with their byte positions.

```rust
struct Tok {
    kind: Kind,
    pos: usize,
}

enum Kind {
    Num(i64),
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

Then `current_position()` returns `self.tokens[self.pos].pos` if `self.pos < self.tokens.len()`, else... well for None case we return UnexpectedEnd without position.

Let me now think about the tokenizer.

```rust
fn tokenize(text: &str) -> Result<Vec<Tok>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        match c {
            b' ' | b'\t' | b'\n' | b'\r' => { i += 1; }  // skip spaces
            b'0'..=b'9' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let s = &text[start..i];
                let num = parse_number(s)?;
                tokens.push(Tok { kind: Kind::Num(num), pos: start });
            }
            _ if c.is_ascii_alphabetic() || c == b'_' => {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let s = &text[start..i];
                tokens.push(Tok { kind: Kind::Name(s.to_string()), pos: start });
            }
            b'+' => { tokens.push(Tok { kind: Kind::Plus, pos: i }); i += 1; }
            b'-' => { tokens.push(Tok { kind: Kind::Minus, pos: i }); i += 1; }
            b'*' => { tokens.push(Tok { kind: Kind::Star, pos: i }); i += 1; }
            b'/' => { tokens.push(Tok { kind: Kind::Slash, pos: i }); i += 1; }
            b'%' => { tokens.push(Tok { kind: Kind::Percent, pos: i }); i += 1; }
            b'^' => { tokens.push(Tok { kind: Kind::Caret, pos: i }); i += 1; }
            b'(' => { tokens.push(Tok { kind: Kind::LParen, pos: i }); i += 1; }
            b')' => { tokens.push(Tok { kind: Kind::RParen, pos: i }); i += 1; }
            _ => return Err(EvalError::UnexpectedChar(i)),
        }
    }
    Ok(tokens)
}
```

Wait, the task says "spaces are skipped". Does it mean only space character, or all whitespace? Let me re-read: "The text is first split into tokens, from left to right; spaces are skipped." I'll skip spaces. But what about tabs, newlines? The task says "spaces". Hmm. Let me be safe and skip all whitespace? Actually, let me just skip space character `b' '`. But actually, to be safe, maybe skip all ASCII whitespace. Hmm.

Actually, let me reconsider. The problem says "spaces are skipped". I'll interpret this as the space character. But to be safe against test cases with tabs/newlines... Let me think. The `UnexpectedChar` check covers the whole text. If there's a tab and we don't skip it, it'd be UnexpectedChar. 

Hmm, I think the safest interpretation matching the literal spec is to skip only the space character `b' '`. But many expression evaluators skip all whitespace. Let me skip all ASCII whitespace to be safe: space, tab, newline, carriage return. Actually, wait, but that might cause a test expecting UnexpectedChar for a tab to fail. 

Let me re-read once more: "spaces are skipped". I'll go with skipping just the space character to match the literal spec. Hmm, but actually, let me reconsider. If the test has something like a newline, would they expect it skipped or an error? 

Given the ambiguity, I think skipping only `' '` (space) is the most literal interpretation. But let me reconsider... Actually, I'll skip all whitespace because it's more common and robust. No wait, let me stick with the literal spec: only spaces.

Hmm, this is a tough call. Let me think about what's more likely to be tested. The spec explicitly says "spaces are skipped". I'll skip only the space character. If there's a tab, it'll be UnexpectedChar. That matches the literal reading.

Actually, you know what, let me reconsider. Let me just skip the space character `b' '`. That's the literal interpretation.

Wait, I realize I should double check: is `b' '` the only space? In Rust, `char::is_whitespace` includes space, tab, newline, etc. But the spec says "spaces". Let me go with just `b' '`.

Hmm, but actually, let me reconsider whether to be more permissive. I'll go with just space to match the spec literally. If tests fail, I'd reconsider, but I can't iterate. Let me go with space only.

Actually, let me reconsider one more time. I'll skip only `' '`. Final decision.

### Step 3: Power function

I need to compute `base^exp` where exp >= 0, with overflow checking.

```rust
fn power(base: i64, exp: u64) -> Result<i64, EvalError> {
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

Wait, `0^0` should be 1. With exp=0, the loop doesn't execute, result=1. Good.

Let me verify: `2^10` = 1024. base=2, exp=10. 
- e=10, e&1=0, so no multiply. e=5. b=4.
- e=5, e&1=1, result=1*4=4. e=2. b=16.
- e=2, e&1=0. e=1. b=256.
- e=1, e&1=1, result=4*256=1024. e=0. Done. result=1024. 

Let me verify `2^3^2` = 512. exp=9. base=2.
- e=9, e&1=1, result=1*2=2. e=4. b=4.
- e=4, e&1=0. e=2. b=16.
- e=2, e&1=0. e=1. b=256.
- e=1, e&1=1, result=2*256=512. e=0. Done. result=512. 

Now, there's a subtle issue with the exponent. The exponent is i64 and must be >= 0 (else NegativeExponent). So I convert to u64. But what if exp is exactly i64::MAX? That's fine as u64. But computing 2^i64::MAX would overflow immediately. That's handled by overflow check.

Actually wait, the exponent comes from parse_factor which returns i64. If it's negative, NegativeExponent. Otherwise, convert to u64. Since it's non-negative i64, it fits in u64. Good.

### Step 4: Display implementation

I need to implement `Display` for `EvalError`. The task says "EvalError is a standard error that can be compared with == and that prints with {} as ...". So I need `std::fmt::Display`.

```rust
use std::fmt;

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::UnexpectedChar(p) => write!(f, "unexpected character at {}", p),
            EvalError::UnexpectedEnd => write!(f, "unexpected end"),
            EvalError::UnexpectedToken(p) => write!(f, "unexpected token at {}", p),
            EvalError::UnknownVariable(name) => write!(f, "unknown variable: {}", name),
            EvalError::DivisionByZero => write!(f, "division by zero"),
            EvalError::NegativeExponent => write!(f, "negative exponent"),
            EvalError::Overflow => write!(f, "overflow"),
        }
    }
}
```

The task says "standard error", so maybe I should also implement `std::error::Error`. Let me add that too, to be safe. Actually, "standard error" might just mean it implements Display. Let me implement both Display and Error to be safe.

### Step 5: Putting it together

```rust
pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0, vars };
    let result = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        // leftover token
        return Err(EvalError::UnexpectedToken(parser.tokens[parser.pos].pos));
    }
    Ok(result)
}
```

Wait, but there's an issue. What if the text is empty? Then tokens is empty. parse_expr → parse_term → parse_factor → parse_power → parse_primary sees None → UnexpectedEnd. Good.

Let me double-check the leftover token handling. After parse_expr returns successfully, if there are leftover tokens, it's UnexpectedToken at the position of the first leftover token.

For `1 2`: parse_expr parses `1`, then sees `2` (not + or -), breaks. Returns 1. Leftover is `2` at pos 2. UnexpectedToken(2). Good.

For `(1))`: parse_expr parses `(1)`, sees `)`, breaks (not + or -). Returns 1. Leftover is `)` at pos 4. UnexpectedToken(4). Good.

For `* 3`: parse_expr → parse_term → parse_factor → parse_power → parse_primary sees `*`. This is UnexpectedToken(0) inside parse_primary. Good.

Now let me reconsider the parse_primary for various leading tokens.

parse_primary:
- Num → return value
- Name → look up
- LParen → parse paren expr
- Minus → wait, no. Minus is handled in parse_factor, not parse_primary. So parse_primary won't see Minus.

Actually wait, let me reconsider. parse_factor checks for Minus first, then calls parse_power. parse_power calls parse_primary. So parse_primary only sees non-minus tokens (well, it could see Minus if... no, parse_factor handles all leading Minus). Actually, parse_primary is only reached from parse_power, which is only reached from parse_factor (after handling Minus) or from parse_factor's minus branch. So parse_primary never sees a leading Minus. Good.

But wait, could parse_primary see Minus in some path? parse_power → parse_primary. parse_power is called from parse_factor (non-minus branch) and from parse_factor (minus branch, recursively). In both cases, if there's a Minus, parse_factor handles it before calling parse_power. So parse_primary won't see Minus as the current token. Good.

So in parse_primary, the tokens we might see:
- Num → ok
- Name → ok
- LParen → ok
- RParen → UnexpectedToken
- Minus → shouldn't happen, but if it does, treat as UnexpectedToken
- Star, Slash, Percent, Caret, Plus → UnexpectedToken
- None → UnexpectedEnd

Let me write:
```rust
fn parse_primary(&mut self) -> Result<i64, EvalError> {
    let tok = match self.peek() {
        Some(t) => t.clone(),
        None => return Err(EvalError::UnexpectedEnd),
    };
    match tok.kind {
        Kind::Num(n) => { self.advance(); Ok(n) }
        Kind::Name(s) => {
            let pos = tok.pos;
            self.advance();
            match self.vars.get(s.as_str()) {
                Some(v) => Ok(*v),
                None => Err(EvalError::UnknownVariable(s)),
            }
        }
        Kind::LParen => {
            self.advance();
            let val = self.parse_expr()?;
            match self.peek() {
                Some(t) if t.kind == Kind::RParen => { self.advance(); Ok(val) }
                Some(t) => Err(EvalError::UnexpectedToken(t.pos)),
                None => Err(EvalError::UnexpectedEnd),
            }
        }
        _ => Err(EvalError::UnexpectedToken(tok.pos)),
    }
}
```

Hmm, but I need to clone the token or handle ownership. Let me use a reference instead. Actually, let me restructure to avoid cloning.

Let me use a match on the peek result directly:

```rust
fn parse_primary(&mut self) -> Result<i64, EvalError> {
    match self.peek() {
        None => Err(EvalError::UnexpectedEnd),
        Some(Tok { kind: Kind::Num(n), pos: _ }) => { self.advance(); Ok(n) }
        Some(Tok { kind: Kind::Name(s), pos: _ }) => {
            self.advance();
            match self.vars.get(s.as_str()) {
                Some(v) => Ok(*v),
                None => Err(EvalError::UnknownVariable(s.clone())),
            }
        }
        Some(Tok { kind: Kind::LParen, pos: _ }) => {
            self.advance();
            let val = self.parse_expr()?;
            match self.peek() {
                Some(Tok { kind: Kind::RParen, .. }) => { self.advance(); Ok(val) }
                Some(t) => Err(EvalError::UnexpectedToken(t.pos)),
                None => Err(EvalError::UnexpectedEnd),
            }
        }
        Some(t) => Err(EvalError::UnexpectedToken(t.pos)),
    }
}
```

This is cleaner. `s` is moved into the match arm, and I clone it for the error. Actually, `s` is `&String` (a reference into the token). Let me be careful with borrowing. `self.peek()` returns `Option<&Tok>`. In the match, `Kind::Name(s)` binds `s: &String`. Then `self.vars.get(s.as_str())` borrows self.vars and s. Then `self.advance()` would need mutable self. But I'm using s before advance. Let me reorder:

```rust
Some(Tok { kind: Kind::Name(s), pos: _ }) => {
    match self.vars.get(s.as_str()) {
        Some(v) => { self.advance(); Ok(*v) }
        None => Err(EvalError::UnknownVariable(s.clone())),
    }
}
```

Hmm, but `self.advance()` borrows self mutably while `s` (which borrows self.tokens) is still alive. Let me think. `s` is `&String` referencing `self.tokens[self.pos].kind`. If I call `self.advance()` while `s` is alive, that's a borrow conflict. So I need to extract the value first.

Let me restructure:
```rust
Some(Tok { kind: Kind::Name(s), pos: _ }) => {
    self.advance();
    match self.vars.get(s.as_str()) {
        Some(v) => Ok(*v),
        None => Err(EvalError::UnknownVariable(s.clone())),
    }
}
```

Here, `self.advance()` is called first. But `s` is still borrowed from self.tokens. After advance, `s` is dangling. Then `

Time is up. Stop thinking and write the final answer now.