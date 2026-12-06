Let me analyze this task carefully.

I need to implement an expression evaluator in Rust. Let me break down the requirements.

## Tokens
- Split text into tokens left to right, skip spaces.
- Number: ASCII digits
- Name: ASCII letter or `_`, then ASCII letters, digits or `_`
- Operators: `+ - * / % ^ ( )`
- Any other character: `UnexpectedChar(position)` where position is byte offset. This check covers the whole text before anything else.

Wait, "This check covers the whole text before anything else." This means we scan the entire text first to check for unexpected characters? Or does it mean the tokenization checks the whole text? Let me re-read.

"Any other character is the error `UnexpectedChar(position)`, where the position is a byte offset. This check covers the whole text before anything else."

I think this means: tokenization happens first, and any unexpected character is caught. The "covers the whole text before anything else" might mean that tokenization (which includes this check) happens before parsing/evaluation. Actually, I think it means that we tokenize the whole text first, and if there's an unexpected character anywhere, we return that error. Let me think about whether we need to tokenize the whole text first or stop at the first error.

Actually, "This check covers the whole text before anything else" - I think it means the character validation is done as part of tokenization, which happens before parsing. So we tokenize first (catching unexpected chars), then parse (catching syntax errors), then evaluate (catching runtime errors).

Let me think about the order of operations:
1. Tokenize: produce a list of tokens. If any character is unexpected, return `UnexpectedChar(position)`.
2. Parse: check grammar. If syntax error, return `UnexpectedEnd` or `UnexpectedToken(position)`.
3. Evaluate: compute the value. If runtime error, return appropriate error.

## Grammar
From lowest to highest priority:
- `+` and `-` between two operands, left to right;
- `*`, `/` and `%`, left to right;
- `-` in front of an operand (unary), can repeat: `--3` is 3;
- `^` (power), right to left; its right side may start with `-`: `2^-1` is valid;
- a number, a name, or an expression in parentheses.

So:
- `expr := term (('+' | '-') term)*`
- `term := factor (('*' | '/' | '%') factor)*`
- `factor := '-' factor | power`  (unary minus, can repeat)
- `power := atom ('^' factor)?`  -- wait, need to think about this.

Let me reconsider. The power operator is right-associative and its right side may start with `-`.

`2^-1` is valid. So `2^-1` = 2^(-1). But wait, `2^-1` in integer arithmetic... `2^(-1)` = 0 (integer division) but that would be a negative exponent error? Let me check. NegativeExponent is an error. So `2^-1` would give NegativeExponent. But the grammar says it's a valid expression. So it parses but then fails evaluation with NegativeExponent.

Hmm wait, but `2^-1` - the right side of `^` may start with `-`. So the exponent is `-1`, which is negative, so NegativeExponent.

Let me define the grammar more carefully.

```
expr   := term (('+'|'-') term)*
term   := unary (('*'|'/'|'%') unary)*
unary  := '-' unary | power
power  := atom ('^' unary)?
atom   := number | name | '(' expr ')'
```

Wait, but the power's right side may start with `-`. So after `^`, we have a `unary` (which can have leading `-`). And `unary` can repeat `-`. So `2^-1` = `2` ^ `(-1)`. And `2^-^-1`? That would be `2` ^ `(-(-1))` = `2` ^ `1` = 2.

Also, the left side of `^` is an `atom` (no unary). And `-2^2` is -4, meaning unary applies first: `-(2^2)` = -4. So `unary := '-' unary | power`, and `power := atom ('^' unary)?`.

Let me verify: `-2^2`:
- expr → term → unary → '-' unary → '-' (power) → '-' (atom ('^' unary)) → '-' (2 ^ 2) → -(4) = -4. ✓

`2^3^2` is 512:
- expr → term → unary → power → atom ('^' unary) → 2 ^ (unary) → 2 ^ (power) → 2 ^ (3 ^ (unary)) → 2 ^ (3 ^ 2) → 2 ^ 9 → 512. ✓ (right associative)

`--3` is 3:
- unary → '-' unary → '-' ('-' unary) → '-' ('-' 3) → -(-3) = 3. ✓

Good.

Now let me think about the precedence again. The unary minus is higher than `*`, `/`, `%`? Let me check. Actually the grammar says:
- `+` and `-` between two operands (binary), lowest priority
- `*`, `/`, `%`, left to right
- `-` in front of an operand (unary)
- `^`
- atom

So the order from lowest to highest: `+ -` (binary), `* / %`, unary `-`, `^`, atom.

Wait, but that means unary minus is higher priority than `* / %`. Let me check with an example. `-2 * 3`. Is it `(-2) * 3 = -6` or `-(2*3) = -6`? Both give -6. What about `2 * -3`? Hmm, `-3` is a unary. So `2 * (-3)` = -6.

Actually, let me reconsider. The standard interpretation: unary minus binds tighter than `*` and `/`. So `-2 * 3` = `(-2) * 3`. And `2 * -3` = `2 * (-3)`. Both -6.

But what about `-2^2`? We said it's -4. So unary minus is applied to the result of `2^2`. So unary is higher than `^`? No wait. Let me re-examine.

`-2^2` is -4. If unary is higher than `^`, then `-2^2` = `(-2)^2` = 4. But it's -4. So unary is LOWER than `^`.

Hmm, that contradicts. Let me re-read.

"- `-` in front of an operand (it can repeat: `--3` is 3);
- `^` (power), right to left; its right side may start with `-`: `2^-1` is a valid expression;"

So the order from lowest to highest priority:
1. `+` and `-` (binary)
2. `*`, `/`, `%`
3. unary `-`
4. `^`
5. atom

So unary `-` is lower priority than `^`. That means `-2^2` = `-(2^2)` = -4. ✓

And `2^-1`: the right side of `^` may start with `-`. So `^` is followed by unary. `2 ^ (-1)`. ✓

So the grammar:
```
expr   := term (('+'|'-') term)*
term   := unary (('*'|'/'|'%') unary)*
unary  := '-' unary | power
power  := atom ('^' unary)?
atom   := number | name | '(' expr ')'
```

Wait, but this makes unary lower than `* / %`? Let me check. In `term := unary (...)`, the term is a sequence of unary separated by `* / %`. So `2 * 3` = `term` = `unary ('*' unary)` = `2 * 3`. And unary can be `-` power. So `-2 * 3` = `unary ('*' unary)` = `(-2) * 3`. Hmm, but that requires unary to parse `-2` first.

Wait, `term := unary (('*'|'/'|'%') unary)*`. So the first thing is a `unary`. `unary := '-' unary | power`. So `-2` parses as unary → '-' unary → '-' power → '-' 2. Then `* 3` → '*' unary → '*' 3. So `(-2) * 3` = -6.

But is `-2 * 3` = `(-2) * 3` or `-(2*3)`? Both are -6 numerically. Let me think of a case where they differ. Hmm, with subtraction... `-2 - 3`. expr = term ('-' term). term = unary = -2. Then '-' term = '-' 3. So `(-2) - 3` = -5. And `-(2-3)` = -(-1) = 1. So they differ. Which is correct?

The grammar says `+` and `-` are between two operands, left to right. So `-2 - 3` = `(-2) - 3` = -5. That's the natural left-to-right evaluation.

OK here's the thing. Let me reconsider whether unary is higher or lower than `* / %`.

Actually, in the grammar `term := unary (('*'|'/'|'%') unary)*`, the operands of `* / %` are `unary`. So unary minus is applied before `* / %`. This means unary is HIGHER priority than `* / %`. So `-2 * 3` = `(-2) * 3`.

But unary is LOWER priority than `^`. So `-2^2` = `-(2^2)`.

This is a bit unusual but matches the spec. Let me just implement the grammar as:
```
expr   := term (('+'|'-') term)*
term   := unary (('*'|'/'|'%') unary)*
unary  := '-' unary | power
power  := atom ('^' unary)?
atom   := number | name | '(' expr ')'
```

Let me double check `2 * -3`. term = unary ('*' unary). First unary: power → atom → 2. Then '*' unary: unary → '-' unary → '-' power → '-' 3. So `2 * (-3)` = -6. ✓

And `2 ^ -3`? power = atom ('^' unary) → 2 ^ (unary) → 2 ^ ('-' unary) → 2 ^ (-3). That's a negative exponent → NegativeExponent. ✓ (valid expression per grammar)

Now, let me think about the parsing errors.

- `UnexpectedEnd`: text ends where an operand or `)` is needed (also for empty text).
- `UnexpectedToken(position)`: a token that cannot be there.

Examples:
- `1 2`: after parsing `1`, we expect `+ - * / % ^` or end or `)`. We get a number `2`. So UnexpectedToken. Position? The position of the `2` token.
- `(1))`: after `(1)`, we have `)`. Hmm, `(1))` - the outer expression is `(1)`, then there's an extra `)`. So UnexpectedToken at the second `)`.
- `* 3`: starts with `*`. UnexpectedToken at position 0.
- `()`: empty parens. After `(`, we expect an operand but get `)`. UnexpectedEnd? Or UnexpectedToken? The spec says `()` is UnexpectedToken. Let me re-read.

"Syntax errors, the first one from the left:
- `UnexpectedEnd`: the text ends where an operand or a `)` is needed (also for an empty text);
- `UnexpectedToken(position)`: a token that cannot be there, for example in `1 2`, `(1))`, `* 3`, `()`."

So `()` is UnexpectedToken. Hmm. So when we see `(` and then `)`, the `)` is an unexpected token (can't be there because we need an operand). Actually wait, `)` is needed after a complete expression in parens. But here after `(` we immediately get `)`, which means we need an operand but got `)`. 

Hmm, but the spec lists `()` as UnexpectedToken, not UnexpectedEnd. Let me think. When parsing atom, we see `(`, then we recursively parse expr. In expr → term → unary → power → atom, we see `)` which is not a valid start of an atom. So it's UnexpectedToken at the position of `)`.

But wait, what about the empty text? Empty text → UnexpectedEnd. And `( )`? Let me think. Actually `()` - the `)` after `(`. When we're parsing the inner expr and immediately encounter `)`, we need an operand. Is it UnexpectedEnd or UnexpectedToken?

The spec explicitly says `()` is UnexpectedToken. So when we encounter a `)` where an operand is needed, it's UnexpectedToken (because `)` is a token that can't be there). But when the text ENDS where an operand is needed, it's UnexpectedEnd.

So the distinction:
- If we run out of tokens (EOF) where an operand is needed → UnexpectedEnd.
- If we encounter a token (like `)`, `*`, etc.) where an operand is needed → UnexpectedToken.

Let me verify with examples:
- `1 2`: after `1`, we're back in expr, expecting `+ - * / % ^` or end. We get `2` (a number). A number can't be there → UnexpectedToken. ✓
- `(1))`: after `(1)`, we're in expr (the outer one), expecting `+ - ...` or end. We get `)`. `)` can't be there → UnexpectedToken. ✓
- `* 3`: at the start, we need an operand (term). We get `*`. `*` can't be there → UnexpectedToken. ✓
- `()`: after `(`, we need an operand. We get `)`. `)` can't be there → UnexpectedToken. ✓

Now what about `1 -`? After `1 -`, we need an operand (term). We get EOF → UnexpectedEnd. ✓

What about `1 +`? Same, UnexpectedEnd.

What about `2 ^`? After `2 ^`, we need an operand (unary). EOF → UnexpectedEnd.

What about `()` vs empty? Empty text → UnexpectedEnd (explicitly stated). `()` → UnexpectedToken.

OK so the rule is clear. Let me now think about implementation.

Let me tokenize first. I'll create a Token enum.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Number(i64),  // hmm, but overflow check...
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

Wait, for numbers, I need to handle overflow. A number like `9223372036854775808` overflows i64. So I should parse it carefully. Let me store the number as a string or parse it with overflow check.

Actually, let me store the raw number string and parse during evaluation, OR parse during tokenization with overflow check. The spec says overflow happens "when a number in the text or any result does not fit in an i64". So number overflow is detected. Let me parse during tokenization and store i64, returning Overflow if it doesn't fit.

Hmm, but actually, let me think. Should number overflow be detected during tokenization or evaluation? The spec lists Overflow as an evaluation error. But it says "when a number in the text or any result does not fit". Let me just detect it during tokenization and return Overflow. Actually, it doesn't matter much as long as we return Overflow. But let me think about position. The Overflow error has no position. So it's fine either way.

Actually, let me reconsider. Let me store numbers as i64 in the token, parsing with checked parsing. If overflow, return Overflow.

Wait, but there's a subtlety. `-9223372036854775808` — the number `9223372036854775808` overflows even as a positive number (max i64 is 9223372036854775807). So `9223372036854775808` → Overflow. And the spec says "this includes `9223372036854775808` even when it follows a `-`". So `-9223372036854775808` → the number is `9223372036854775808` which overflows → Overflow. Good, so I parse the digits as a positive number first, check overflow, then apply unary minus.

Let me parse digits into i64 using `parse::<i64>()` or manual. `parse::<i64>()` on `9223372036854775808` would fail (return Err). I can detect that and return Overflow. But careful: `parse::<i64>()` also fails on empty string, but we won't have empty number tokens.

Actually, let me use a manual parse to distinguish overflow from other errors. Or I can use `str::parse::<i64>()` and if it errors, it's overflow (since the string is all digits and non-empty). Let me do that.

Hmm, but what about leading zeros? `007` should be 7. `parse::<i64>()` handles that fine.

Let me now think about the tokenizer.

```rust
fn tokenize(text: &str) -> Result<Vec<Token>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let c = bytes[pos] as char;
        if c.is_whitespace() {
            pos += 1;
            continue;
        }
        // Wait, "spaces are skipped". Does that mean only space character, or all whitespace?
        ...
    }
}
```

The spec says "spaces are skipped". Let me interpret "spaces" as whitespace characters. Actually, let me be careful. Let me use `c.is_whitespace()` which includes space, tab, newline, etc. Hmm, but the spec says "spaces". Let me think about what's safest. I'll use `is_whitespace()` to be safe, but actually maybe just space. Let me re-read.

"The text is first split into tokens, from left to right; spaces are skipped."

I'll interpret as whitespace. Actually, to be safe, let me consider that the test might use only spaces. `is_whitespace()` should handle spaces and more. Let me use `is_whitespace()`.

Hmm, wait. Actually, let me reconsider. The characters that are valid are: ASCII digits, ASCII letters, `_`, and the operators. "Any other character is the error UnexpectedChar". So if there's a tab, is it a space (skipped) or unexpected? The spec says "spaces are skipped". A tab is not exactly a space. But `is_whitespace()` includes tab. 

I think the safest is to skip ASCII whitespace (space, tab, newline, carriage return, form feed, vertical tab). Let me use `c.is_whitespace()`. Actually, Rust's `char::is_whitespace` includes more than ASCII. But since we're dealing with bytes, let me check specific chars. Let me just skip `b' '`, `b'\t'`, `b'\n'`, `b'\r'`, `b'\r'`, `b'\x0b'`, `b'\x0c'`. Actually, let me keep it simple and use a helper.

Hmm, let me reconsider. The problem says "spaces are skipped". I'll skip ASCII whitespace characters. Let me define:

```rust
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\x0b' | b'\x0c')
}
```

Actually, I'll just use `b.is_ascii_whitespace()`.

Now for the character check:
- If digit (b'0'..=b'9'): parse number.
- If letter (b'a'..=b'z', b'A'..=b'Z') or `_`: parse name.
- If one of `+ - * / % ^ ( )`: single-char token.
- Otherwise: UnexpectedChar(pos).

Let me write the tokenizer.

```rust
fn tokenize(text: &str) -> Result<Vec<Token>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let b = bytes[pos];
        if b.is_ascii_whitespace() {
            pos += 1;
            continue;
        }
        if b.is_ascii_digit() {
            let start = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            let s = &text[start..pos];
            let num: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
            tokens.push(Token::Number(num));
        } else if b.is_ascii_alphabetic() || b == b'_' {
            let start = pos;
            while pos < bytes.len() && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_') {
                pos += 1;
            }
            let s = &text[start..pos];
            tokens.push(Token::Name(s.to_string()));
        } else {
            let tok = match b {
                b'+' => Token::Plus,
                b'-' => Token::Minus,
                b'*' => Token::Star,
                b'/' => Token::Slash,
                b'%' => Token::Percent,
                b'^' => Token::Caret,
                b'(' => Token::LParen,
                b')' => Token::RParen,
                _ => return Err(EvalError::UnexpectedChar(pos)),
            };
            tokens.push(tok);
            pos += 1;
        }
    }
    Ok(tokens)
}
```

Wait, there's a subtlety with the number parsing. `s.parse::<i64>()` — for `9223372036854775808`, this returns Err (parse error). I map that to Overflow. Good. But what about a number like `99999999999999999999`? Also parse error → Overflow. Good.

But wait, there's an issue. What if the number is exactly `9223372036854775807` (max i64)? That parses fine. Good.

Now, one concern: the spec says "This check covers the whole text before anything else." I interpret this as: tokenization (including the UnexpectedChar check) happens before parsing. Since I tokenize the whole text first, this is satisfied. If there's an unexpected char anywhere, I return it during tokenization. Good.

But wait, there's a subtle issue. What if there's an unexpected character AND the text is otherwise fine? Like `1 @ 2`. Tokenization hits `@` at position 2 → UnexpectedChar(2). Good.

Now the parser. Let me write a recursive descent parser.

```rust
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}
```

The parser methods:
- `parse_expr` → handles `+ -`
- `parse_term` → handles `* / %`
- `parse_unary` → handles unary `-`
- `parse_power` → handles `^`
- `parse_atom` → number, name, `( expr )`

Let me write these.

```rust
impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }
    
    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    
    fn parse_expr(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.next();
                    let right = self.parse_term()?;
                    left = left.checked_add(right).ok_or(EvalError::Overflow)?;
                }
                Some(Token::Minus) => {
                    self.next();
                    let right = self.parse_term()?;
                    left = left.checked_sub(right).ok_or(EvalError::Overflow)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }
    ...
}
```

Hmm wait, but I need to be careful about evaluation order and error precedence. The spec says "The left operand is computed before the right one, and the first error stops everything." So for `a + b`, compute `a` first, then `b`. If `a` errors, return that error. If `a` is fine but `b` errors, return `b`'s error.

Also, for overflow: `left.checked_add(right)` returns None on overflow → Overflow. Good.

Let me continue with parse_term:

```rust
    fn parse_term(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = left.checked_mul(right).ok_or(EvalError::Overflow)?;
                }
                Some(Token::Slash) => {
                    self.next();
                    let right = self.parse_unary()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left.checked_div(right).ok_or(EvalError::Overflow)?;
                }
                Some(Token::Percent) => {
                    self.next();
                    let right = self.parse_unary()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left.checked_rem(right).ok_or(EvalError::Overflow)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }
```

Wait, division by zero: `left % 0` or `left / 0`. The check `right == 0` catches it. But note: `i64::MIN / -1` overflows. `checked_div` handles that → Overflow. Good.

Actually, wait. For `/` and `%`, the spec says "DivisionByZero for / and % by 0". So if the divisor is 0, DivisionByZero. Let me check `right == 0`. Good.

But there's a subtle issue with `i64::MIN / -1`. That's an overflow, handled by checked_div → Overflow. Good.

Now parse_unary:

```rust
    fn parse_unary(&mut self) -> Result<i64, EvalError> {
        if let Some(Token::Minus) = self.peek() {
            self.next();
            let val = self.parse_unary()?;
            return val.checked_neg().ok_or(EvalError::Overflow);
        }
        self.parse_power()
    }
```

Wait, `val.checked_neg()` — for `i64::MIN`, `neg` overflows. So `-i64::MIN` = Overflow. Is that correct? Hmm. `--9223372036854775808`? Well, `9223372036854775808` already overflows as a number. So we'd get Overflow at tokenization. But what about `-(-9223372036854775808)`? That's `-(i64::MIN)` which overflows → Overflow. Hmm, is that intended? The spec doesn't explicitly mention it, but `checked_neg` handles it correctly per Rust semantics. Let me keep it.

Actually wait, let me reconsider. `i64::MIN` = -9223372036854775808. Its negation is 9223372036854775808 which doesn't fit in i64. So `-i64::MIN` overflows. The spec says Overflow when "any result does not fit in an i64". So `-i64::MIN` → Overflow. Good, checked_neg handles it.

Now parse_power:

```rust
    fn parse_power(&mut self) -> Result<i64, EvalError> {
        let base = self.parse_atom()?;
        if let Some(Token::Caret) = self.peek() {
            self.next();
            let exp = self.parse_unary()?;
            if exp < 0 {
                return Err(EvalError::NegativeExponent);
            }
            let result = Self::power(base, exp)?;
            return Ok(result);
        }
        Ok(base)
    }
```

Wait, but the exponent can be negative (grammar allows `2^-1`), but evaluation gives NegativeExponent. So I check `exp < 0` → NegativeExponent. Good.

But there's a subtlety: computing the exponent. `parse_unary()` could produce a large positive number that overflows. E.g., `2^99999999999`. The exponent itself is fine (fits in i64), but the result overflows. Let me handle that in the power function.

Also, `parse_unary()` for the exponent: `2^-1` → exp = -1. `2^-^-1` → exp = -(-1) = 1. Let me make sure parse_unary handles the double negative. Yes, parse_unary recurses.

Now the power function. I need to compute `base^exp` with overflow check. Since exp is non-negative (we checked), I can use repeated multiplication with checked_mul.

```rust
    fn power(base: i64, exp: i64) -> Result<i64, EvalError> {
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

Wait, `0^0` is 1. With this function, exp=0, the loop doesn't execute, result=1. Good.

But wait, there's an issue with the fast exponentiation and overflow. Let me reconsider. Actually, let me just use simple repeated multiplication to be safe and clear, but that could be slow for large exponents. But exponents can be up to i64::MAX which is huge. Hmm. But if the result overflows quickly, we'd catch it. Let me think.

For `2^62`, that's about 4.6e18, fits in i64. `2^63` overflows. So for base 2, we'd do about 63 multiplications before overflow. For larger bases, even fewer. But what about base 1? `1^999999999` = 1, never overflows, but we'd loop 999999999 times. That's slow but not catastrophic. Base -1? `(-1)^999999999` = -1, also loops a lot.

Hmm, the fast exponentiation (binary exponentiation) would be better for large exponents. Let me use it. With binary exponentiation, `1^999999999` does about log2(999999999) ≈ 30 iterations. Much better.

But I need to be careful with the binary exponentiation overflow. Let me re-examine my implementation.

```rust
    fn power(base: i64, exp: i64) -> Result<i64, EvalError> {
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

Let me trace `2^3`:
- result=1, b=2, e=3.
- e=3, e&1=1: result = 1*2 = 2. e >>= 1 → e=1. e>0: b = 2*2 = 4.
- e=1, e&1=1: result = 2*4 = 8. e >>= 1 → e=0. e>0 false.
- result=8. ✓

`2^10` = 1024:
- result=1, b=2, e=10.
- e=10, e&1=0: result=1. e=5. b=4.
- e=5, e&1=1: result=1*4=4. e=2. b=16.
- e=2, e&1=0: result=4. e=1. b=256.
- e=1, e&1=1: result=4*256=1024. e=0. 
- result=1024. ✓

Good. The binary exponentiation works.

But wait, there's a subtle overflow issue. When we square `b` even if the final result would overflow, we might get a false overflow or miss it. Let me think. Actually, checked_mul catches any overflow, so if any intermediate step overflows, we return Overflow. That's correct per spec ("any result does not fit"). 

But could there be a case where the final result fits but an intermediate step overflows? For positive bases, no, because the intermediate squares are larger than the final result... hmm, actually not necessarily. Let me think. In binary exponentiation, `b` squares each time. The final `b` used is at most `base^(2^floor(log2(exp)))`. And `result` accumulates products. All intermediate values are ≤ the final result in magnitude for positive bases? Not exactly, but for the purpose of overflow detection, if any intermediate overflows, the true result also overflows (for positive bases). Actually, this is getting complicated. Let me just trust checked_mul. If any intermediate multiplication overflows, return Overflow. This is a conservative approach but matches "any result does not fit in i64".

Hmm, but actually there's a subtle case. Consider base = -1, exp = large. `(-1)^exp` is either 1 or -1. In binary exponentiation, b = -1, b*b = 1, b*b = 1, ... never overflows. result = 1 or -1. Good.

Consider base = 1, exp = large. b = 1, b*b = 1. result = 1. Good.

Consider base = 65536, exp = 4. 65536^4 = 2^32 = 4294967296, fits. 
- result=1, b=65536, e=4.
- e=4, e&1=0: result=1. e=2. b = 65536*65536 = 4294967296.
- e=2, e&1=0: result=1. e=1. b = 4294967296*4294967296 = overflow! → Overflow.

But the true result 65536^4 = 4294967296 fits in i64! So this is a false overflow. Hmm.

Wait, 65536^4 = (2^16)^4 = 2^64. That's 18446744073709551616, which does NOT fit in i64 (max ~9.2e18). So it does overflow. My trace was wrong. 65536^2 = 2^32, 65536^4 = 2^64. Yes, 2^64 overflows i64. So Overflow is correct.

Let me reconsider. Is there a case where binary exponentiation overflows but the true result fits? 

The intermediate `b` values are `base^1, base^2, base^4, base^8, ...`. The largest is `base^(2^k)` where `2^k ≤ exp`. The final result is `base^exp`. Since `2^k ≤ exp`, we have `base^(2^k) ≤ base^exp` (for base ≥ 1). So the intermediate `b` is ≤ the final result. So if `b` overflows, the final result also overflows. For the `result` accumulation, it's a product of some `b` values, each ≤ final result, and the product is ≤ final result. So no false overflow for base ≥ 1.

For base = 0: 0^exp = 0 (exp > 0). b = 0, b*b = 0. result stays 1 until e&1... wait. Let me trace 0^3:
- result=1, b=0, e=3.
- e=3, e&1=1: result = 1*0 = 0. e=1. b = 0*0 = 0.
- e=1, e&1=1: result = 0*0 = 0. e=0.
- result=0. ✓

For negative base: magnitude behaves like positive base. `b` squares, magnitude is `|base|^(2^k)`. Same analysis. The result magnitude is `|base|^exp`. So no false overflow.

Actually wait, there's still a subtle issue. When base is negative and we square it, `b*b` is positive. The magnitude is correct. And result accumulates. Let me not worry; the magnitude analysis holds.

Actually, hold on. Let me reconsider the case where the final result fits but an intermediate `b` overflows. I argued `base^(2^k) ≤ base^exp` for base ≥ 1. This is true. So intermediate ≤ final. If intermediate overflows (exceeds i64::MAX), then final > intermediate > i64::MAX, so

Time is up. Stop thinking and write the final answer now.