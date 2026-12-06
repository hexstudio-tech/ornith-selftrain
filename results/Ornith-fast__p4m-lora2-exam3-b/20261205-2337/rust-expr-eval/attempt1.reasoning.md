Let me analyze this task carefully.

I need to implement an expression evaluator in Rust. Let me break down the requirements.

## Tokens
- Split text into tokens left to right, skip spaces.
- A token is:
  - a number (ASCII digits)
  - a name (ASCII letter or `_`, then ASCII letters, digits or `_`)
  - one of `+ - * / % ^ ( )`
- Any other character is `UnexpectedChar(position)` where position is byte offset.
- This check covers the whole text before anything else.

## Grammar (lowest to highest priority)
- `+` and `-` between two operands, left to right
- `*`, `/`, `%`, left to right
- `-` in front of an operand (can repeat: `--3` is 3)
- `^` (power), right to left; right side may start with `-`: `2^-1` is valid
- a number, a name, or expression in parentheses

So `-2^2` is -4 (because `-` binds looser than `^`, so it's `-(2^2)` = -4).
`2^3^2` is 512 (right to left: `2^(3^2)` = `2^9` = 512).

Syntax errors, first from left:
- `UnexpectedEnd`: text ends where operand or `)` is needed (also empty text)
- `UnexpectedToken(position)`: token that cannot be there, e.g. `1 2`, `(1))`, `* 3`, `()`

## Evaluation
- Only text without syntax errors is evaluated.
- Left operand computed before right one, first error stops everything.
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

First, I need to implement `Display` and `PartialEq` (and `Eq`) for `EvalError`. Since the enum has fields, I can derive `PartialEq` and `Eq`. For `Display`, I need to implement it manually.

Wait, the task says "Editable files: src/lib.rs". The `EvalError` enum is defined in `src/lib.rs`. So I can add `#[derive(PartialEq, Eq)]` and implement `Display`.

Let me now design the parser.

### Tokenizer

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

Wait, but numbers can overflow. Let me store the raw digits and parse later, or store as i64 with overflow detection. Actually, let me store the number as the parsed i64, detecting overflow. But overflow should be an `Overflow` error during evaluation. Hmm, but the tokenizer check happens first ("This check covers the whole text before anything else"). 

Let me re-read: "Any other character is the error `UnexpectedChar(position)`... This check covers the whole text before anything else."

So the tokenizer's job is just to identify tokens. The number parsing... Let me think. A number is ASCII digits. If it overflows i64, that's an `Overflow` error. But when does that happen? During evaluation. But the tokenizer produces tokens first.

Actually, I think it's cleaner to tokenize into raw tokens (number as string of digits, name as string, operators), then parse into an AST, then evaluate. Overflow detection happens during evaluation.

But wait — the position for `UnexpectedChar` is a byte offset. Let me track positions.

Let me think about whether number overflow should be detected at tokenize time or eval time. The spec says overflow happens "when a number in the text or any result does not fit in an i64". So a number like `9223372036854775808` (which is i64::MAX + 1) causes Overflow. This should be detected. Since it's "a number in the text", it's part of evaluation. Let me detect it during evaluation when I convert the number token to i64.

Actually, let me keep it simple: tokenize numbers as strings, then during evaluation parse them.

Hmm, but actually, let me reconsider. Let me tokenize with positions so I can report positions for errors. Actually, the positions for syntax errors: `UnexpectedToken(position)`. Let me track the position of each token.

Let me design:

```rust
struct Token {
    kind: TokenKind,
    pos: usize,  // byte offset of start of token
}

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

Let me write the tokenizer:

```rust
fn tokenize(text: &str) -> Result<Vec<Token>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let pos = i;
        if c.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let s = &text[start..i];
            tokens.push(Token { kind: TokenKind::Num(s.to_string()), pos });
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphabetic() || bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
            let s = &text[start..i];
            tokens.push(Token { kind: TokenKind::Name(s.to_string()), pos });
        } else {
            let op = match c {
                '+' => TokenKind::Plus,
                '-' => TokenKind::Minus,
                '*' => TokenKind::Star,
                '/' => TokenKind::Slash,
                '%' => TokenKind::Percent,
                '^' => TokenKind::Caret,
                '(' => TokenKind::LParen,
                ')' => TokenKind::RParen,
                _ => return Err(EvalError::UnexpectedChar(pos)),
            };
            tokens.push(Token { kind: op, pos });
            i += 1;
        }
    }
    Ok(tokens)
}
```

Wait, `is_whitespace` — the spec says "spaces are skipped". Let me use `b' '` (space) only? Or any whitespace? The spec says "spaces are skipped". Let me use `c == ' '` to be safe. Actually, let me reconsider — "spaces are skipped" probably means the space character. But to be safe, maybe just space. Hmm. Let me use `c == ' '`. Actually, let me think about tabs. The spec is ambiguous. Let me just handle space character `' '`. Actually, I'll handle any ASCII whitespace to be safe... no, let me stick with the literal spec: "spaces are skipped". I'll use `c == ' '`.

Hmm, but what about other whitespace? Let me just use `c == ' '`. If tests use tabs, they'd be UnexpectedChar. Let me go with space only to match spec precisely.

Actually wait, let me reconsider. Let me use `c.is_ascii_whitespace()` — no. The spec explicitly says "spaces are skipped". I'll go with `c == ' '`.

### Parser

Now I need to parse into an AST. Let me define the grammar with recursive descent.

Grammar (lowest to highest priority):
- Expr: `Term (('+' | '-') Term)*`  (left to right)
- Term: `Unary (('*' | '/' | '%') Unary)*`  (left to right)
- Unary: `'-'* Primary`  (can repeat)
- Primary: `Power`
- Power: `Base ('^' Unary)?`  (right to left, right side may start with `-`)

Wait, let me reconsider. The precedence:
1. `+`, `-` (lowest)
2. `*`, `/`, `%`
3. unary `-`
4. `^` (right to left)
5. number/name/paren

Hmm wait, but unary `-` is higher priority than `*`? Let me re-read.

"From the lowest to the highest priority:
- `+` and `-` between two operands, left to right;
- `*`, `/` and `%`, left to right;
- `-` in front of an operand (it can repeat: `--3` is 3);
- `^` (power), right to left; its right side may start with `-`: `2^-1` is a valid expression;
- a number, a name, or an expression in parentheses."

So the order from lowest to highest priority:
1. `+`, `-` (binary)
2. `*`, `/`, `%`
3. unary `-`
4. `^`
5. primary

Wait, that's interesting. Unary `-` is higher priority than `*`? Let me check with `-2^2` = -4. 

`-2^2`: The unary `-` is higher priority than `^`. So `-2^2` = `(-2)^2`? That would be 4, not -4. But the spec says `-2^2` is -4.

Hmm, that contradicts. Let me re-read.

"So `-2^2` is -4 and `2^3^2` is 512."

So `-2^2` = -4 means `-(2^2)` = -(4) = -4. So the unary `-` binds LOOSER than `^`. So `^` is higher priority than unary `-`.

But the list says unary `-` is listed before `^` (lower priority). That's confusing.

Wait, let me re-read the list. "From the lowest to the highest priority". So the first item is lowest priority, last is highest.

1. `+`, `-` (binary) — lowest
2. `*`, `/`, `%`
3. unary `-`
4. `^`
5. primary — highest

So unary `-` (item 3) is lower priority than `^` (item 4). That means `^` binds tighter. So `-2^2` = `-(2^2)` = -4. 

And `2^-1`: the right side of `^` may start with `-`. So `2^-1` = `2^(-1)`. Here the unary `-` is part of the power's right operand.

OK so the structure is:
- Expr: `Term (('+' | '-') Term)*`
- Term: `Unary (('*' | '/' | '%') Unary)*`
- Unary: `'-'* Power`  (unary minus, repeated)
- Power: `Primary ('^' Unary)?`  (right associative, right operand is a Unary so it can have leading `-`)
- Primary: number | name | `( Expr )`

Wait, but if unary `-` is lower priority than `^`, then in `Term`, the operands should be `Unary`, and `Unary` includes the unary minus and then `Power`. And `Power` = `Primary ('^' Unary)?`.

Let me verify with `-2^2`:
- Expr → Term → Unary → `-` Power → `-` (Primary=`2` `^` Unary). 

Hmm wait, that gives `-(2^...)`. Let me trace.

Unary: `'-'* Power`. So `-2^2`: first char is `-`, so we consume it, then parse Power.
Power: `Primary ('^' Unary)?`. Primary = `2`. Then `^`, then Unary = `-` Power... wait no. Let me re-trace.

`-2^2`:
- Unary: sees `-`, consumes it (one minus). Now parse Power starting at `2^2`.
- Power: Primary = `2`. Then sees `^`. So it's `Primary ^ Unary`. Parse Unary starting at `-2`? No wait, the text is `2^2`, after `2` we have `^2`. So Unary after `^` parses `2`. So Power = `2 ^ 2` = 4.
- Then Unary returns `-(4)` = -4. 

Wait, but that means the unary minus is applied to the whole power. Let me re-check: Unary = `'-'* Power`. The `-` is consumed first, then Power parses `2^2` = 4. So Unary = `-4`. Yes! `-2^2` = -4. Correct.

Now `2^-1`:
- Expr → Term → Unary → Power (no leading `-`).
- Power: Primary = `2`. Then `^`. Then Unary. Unary sees `-`, consumes it, parses Power = `1`. So Unary = `-1`.
- Power = `2 ^ (-1)`. But wait, `2^(-1)` = 0.5, not an integer. Hmm. But the spec says `2^-1` is a valid expression. It doesn't say it evaluates to an integer. It's about syntax validity. The evaluation would give NegativeExponent error since exponent is -1. OK.

Actually wait, `2^-1` — the exponent is -1, which is negative, so it'd be a NegativeExponent error. But syntactically it's valid. Good.

Now `2^3^2`:
- Power: Primary = `2`. Then `^`. Then Unary = `3^2` (Unary parses Power = `3^2`). 

Wait, Unary = `'-'* Power`. So Unary parses Power. Power = `3 ('^' Unary)?`. Primary = `3`, then `^`, then Unary = `2`. So Power = `3^2` = 9. Then Unary returns 9. Then Power = `2 ^ 9` = 512. Correct, right associative.

Now `--3`:
- Unary: sees `-`, consumes. Parses Power. Power = Primary = `3`. So first Unary = `-3`? No wait.

Let me re-trace `--3`:
- Unary: `'-'*`. First `-` consumed. Second `-` consumed. Now parse Power = `3`. So Unary = `-(-3)`? No. `'-'*` means zero or more `-` followed by Power. So `--3` = two minuses then `3`. Unary = negate(negate(3)) = 3. Correct, `--3` is 3.

But wait, how does the negation work? If we have `--3`, that's `-(-3)` = 3. And `-3` = -3. So each `-` negates. So `--3` = 3. Good.

But hold on, there's a subtlety. In my grammar, Unary = `'-'* Power`. So for `--3`, we consume two `-`, then Power = 3. The result is negating 3 twice = 3. Good.

But what about `-2^2`? Unary consumes one `-`, then Power = `2^2` = 4. Result = -4. Good.

Now, the issue: in Unary, after consuming the `-`, we parse Power. But Power's right side (after `^`) is a Unary, which can consume more `-`. So for `2^-1`, Power = `2 ^ Unary` where Unary = `-1`. Good.

Let me now think about the Term level. Term = `Unary (('*' | '/' | '%') Unary)*`. So operands of `*`, `/`, `%` are Unary. This means `-2*3` = `(-2)*3` = -6. And `2*-3` = `2*(-3)` = -6. Both work.

Hmm wait, but is unary `-` really higher priority than `*`? Let me check `-2*3`. If unary `-` is higher priority than `*`, then `-2*3` = `(-2)*3` = -6. If unary `-` were lower priority than `*`, then `-2*3` = `-(2*3)` = -6. Same result here. 

What about `2*-3`? Term = `Unary (('*' | '/' | '%') Unary)*`. First Unary = `2`. Then `*`. Then Unary = `-3`. So `2 * (-3)` = -6. Good.

OK the grammar seems right. Let me now think about the AST.

```rust
enum Expr {
    Num(i64),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Rem(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
}
```

Now the parser. Let me use an index into the tokens vector.

```rust
struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}
```

Methods:
- `parse_expr() -> Result<Expr, EvalError>`
- `parse_term() -> Result<Expr, EvalError>`
- `parse_unary() -> Result<Expr, EvalError>`
- `parse_power() -> Result<Expr, EvalError>`
- `parse_primary() -> Result<Expr, EvalError>`

Let me write them.

```rust
fn parse_expr(&mut self) -> Result<Expr, EvalError> {
    let mut left = self.parse_term()?;
    loop {
        let op = match self.peek() {
            Some(TokenKind::Plus) => BinOp::Add,
            Some(TokenKind::Minus) => BinOp::Sub,
            _ => break,
        };
        // consume
        self.pos += 1;
        let right = self.parse_term()?;
        left = Expr::bin(op, left, right);
    }
    Ok(left)
}
```

Hmm, let me use a BinOp enum or just match directly.

Let me write it more concretely.

```rust
fn parse_expr(&mut self) -> Result<Expr, EvalError> {
    let mut left = self.parse_term()?;
    loop {
        match self.peek_kind() {
            Some(TokenKind::Plus) => {
                self.pos += 1;
                let right = self.parse_term()?;
                left = Expr::Add(Box::new(left), Box::new(right));
            }
            Some(TokenKind::Minus) => {
                self.pos += 1;
                let right = self.parse_term()?;
                left = Expr::Sub(Box::new(left), Box::new(right));
            }
            _ => break,
        }
    }
    Ok(left)
}
```

For peek, I need to handle the case where pos >= tokens.len(). Let me have a helper.

```rust
fn peek_kind(&self) -> Option<&TokenKind> {
    self.tokens.get(self.pos).map(|t| &t.kind)
}
```

parse_term:

```rust
fn parse_term(&mut self) -> Result<Expr, EvalError> {
    let mut left = self.parse_unary()?;
    loop {
        match self.peek_kind() {
            Some(TokenKind::Star) => {
                self.pos += 1;
                let right = self.parse_unary()?;
                left = Expr::Mul(Box::new(left), Box::new(right));
            }
            Some(TokenKind::Slash) => {
                self.pos += 1;
                let right = self.parse_unary()?;
                left = Expr::Div(Box::new(left), Box::new(right));
            }
            Some(TokenKind::Percent) => {
                self.pos += 1;
                let right = self.parse_unary()?;
                left = Expr::Rem(Box::new(left), Box::new(right));
            }
            _ => break,
        }
    }
    Ok(left)
}
```

parse_unary:

```rust
fn parse_unary(&mut self) -> Result<Expr, EvalError> {
    if self.peek_kind() == Some(TokenKind::Minus) {
        self.pos += 1;
        let operand = self.parse_unary()?;
        Ok(Expr::Neg(Box::new(operand)))
    } else {
        self.parse_power()
    }
}
```

This handles repeated `-` recursively.

parse_power:

```rust
fn parse_power(&mut self) -> Result<Expr, EvalError> {
    let base = self.parse_primary()?;
    if self.peek_kind() == Some(TokenKind::Caret) {
        self.pos += 1;
        let exponent = self.parse_unary()?;
        Ok(Expr::Pow(Box::new(base), Box::new(exponent)))
    } else {
        Ok(base)
    }
}
```

parse_primary:

```rust
fn parse_primary(&mut self) -> Result<Expr, EvalError> {
    match self.peek_kind() {
        Some(TokenKind::Num(s)) => {
            self.pos += 1;
            Ok(Expr::Num(...))  // parse s to i64
        }
        Some(TokenKind::Name(s)) => {
            self.pos += 1;
            Ok(Expr::Var(s.clone()))
        }
        Some(TokenKind::LParen) => {
            self.pos += 1;
            let e = self.parse_expr()?;
            match self.peek_kind() {
                Some(TokenKind::RParen) => {
                    self.pos += 1;
                    Ok(e)
                }
                _ => Err(EvalError::UnexpectedToken(self.peek_pos())),
            }
        }
        _ => {
            // unexpected
        }
    }
}
```

Now, the error handling. Let me think about what errors can occur and where.

For parse_primary, the `_` case (no token or unexpected token):
- If we're at the end (pos >= tokens.len()), it's `UnexpectedEnd`.
- Otherwise, it's `UnexpectedToken(position)`.

But wait, there's subtlety. When is `UnexpectedEnd` vs `UnexpectedToken`?

`UnexpectedEnd`: the text ends where an operand or a `)` is needed.
`UnexpectedToken(position)`: a token that cannot be there.

So in parse_primary, if there's no token (end of input), it's UnexpectedEnd. If there's a token that's not a valid primary start (like `)`, `*`, `+`, etc.), it's UnexpectedToken.

Let me handle:

```rust
fn parse_primary(&mut self) -> Result<Expr, EvalError> {
    match self.peek() {
        Some(Token { kind: TokenKind::Num(s), .. }) => {
            self.pos += 1;
            let n = parse_number(s)?;  // may overflow
            Ok(Expr::Num(n))
        }
        Some(Token { kind: TokenKind::Name(s), .. }) => {
            self.pos += 1;
            Ok(Expr::Var(s.clone()))
        }
        Some(Token { kind: TokenKind::LParen, .. }) => {
            self.pos += 1;
            let e = self.parse_expr()?;
            match self.peek() {
                Some(Token { kind: TokenKind::RParen, .. }) => {
                    self.pos += 1;
                    Ok(e)
                }
                other => Err(self.unexpected(other)),
            }
        }
        other => Err(self.unexpected(other)),
    }
}
```

where `unexpected` converts `Option<&Token>` to an error:

```rust
fn unexpected(&self, tok: Option<&Token>) -> EvalError {
    match tok {
        None => EvalError::UnexpectedEnd,
        Some(t) => EvalError::UnexpectedToken(t.pos),
    }
}
```

Wait, but there's a subtlety with the `)` case. In parse_primary, if we see `)`, that's an UnexpectedToken. Let me check the example `(1))`. After parsing `(1)`, we have `)` left. The parse_expr returns, and then... let me trace.

`(1))`:
- parse_expr → parse_term → parse_unary → parse_power → parse_primary.
- parse_primary sees `(`, consumes. parse_expr inside: parse_term → ... → parse_primary sees `1`, returns Num(1). Then parse_expr loop: peek is `)`, not +/-, break. Returns Num(1). Then parse_primary expects `)`, sees `)`, consumes. Returns Num(1).
- Now back up the stack. parse_power: peek is `)`, not `^`, returns Num(1). parse_unary: peek is `)`, not `-`, returns Num(1). parse_term: peek is `)`, not */%, returns Num(1). parse_expr: peek is `)`, not +/-, returns Num(1).
- Back in eval: parse_expr returns Num(1). But there's still a `)` token left. So after parse_expr, we should check that all tokens are consumed. If not, it's an error.

So in `eval`, after parsing, if pos < tokens.len(), it's an error. What error? The remaining token is `)`. According to the spec, `(1))` should be `UnexpectedToken`. The position would be... the position of the second `)`. Let me check.

Actually, let me think. After a complete expression is parsed, if there are leftover tokens, we report an error. The leftover token `)` at its position → UnexpectedToken(position).

So:

```rust
pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        // leftover token
        return Err(EvalError::UnexpectedToken(parser.tokens[parser.pos].pos));
    }
    eval_expr(&expr, vars)
}
```

Wait, but what if there are leftover tokens and it's the end? No, if there are leftover tokens, pos < len, so there's a token. Let me use the token's position.

Hmm, but actually, let me reconsider. What if the leftover is unexpected? Let me just report UnexpectedToken at that position.

Let me verify with `1 2`:
- parse_expr: parse_term → ... → parse_primary = Num(1). parse_expr loop: peek is Num(2)? No, peek is `2` (a number). Not +/-, break. Returns Num(1). Then in eval, pos=1, len=2, leftover token `2` at position 2. So UnexpectedToken(2). 

Wait, position of `2` in `1 2`: `1` is at position 0, space at 1, `2` at position 2. So UnexpectedToken(2). That seems right.

Let me verify with `* 3`:
- parse_expr → parse_term → parse_unary → parse_power → parse_primary. peek is `*`. Not num/name/paren. So unexpected. tok = Some(Token Star at pos 0). So UnexpectedToken(0). 

Let me verify with `()`:
- parse_primary sees `(`, consumes. parse_expr → parse_term → ... → parse_primary. peek is `)`. unexpected. tok = Some(Token RParen at pos 1). So UnexpectedToken(1). 

Let me verify empty text:
- tokenize returns empty. parse_expr → parse_term → ... → parse_primary. peek is None. unexpected. tok = None. So UnexpectedEnd. 

Now, the number parsing. `parse_number(s)`:

```rust
fn parse_number(s: &str) -> Result<i64, EvalError> {
    // s is ASCII digits
    if s.len() > 19 {
        return Err(EvalError::Overflow);
    }
    let n: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
    Ok(n)
}
```

Wait, but a 19-digit number could still overflow. i64::MAX = 9223372036854775807 (19 digits). So 19 digits might overflow. Let me just use parse and check. Actually, `s.parse::<i64>()` returns Err if it overflows. So:

```rust
fn parse_number(s: &str) -> Result<i64, EvalError> {
    s.parse::<i64>().map_err(|_| EvalError::Overflow)
}
```

But wait, what about leading zeros? Like `007`? That parses fine to 7. The spec doesn't mention leading zeros, so I'll allow them.

Hmm, but actually, there's a subtle issue. The spec says overflow includes `9223372036854775808` even when it follows a `-`. So `parse::<i64>()` on `9223372036854775808` returns Err (overflow), giving Overflow. Good. And `-9223372036854775808` — the number part is `9223372036854775808` which overflows when parsed. So Overflow. Good, that matches "even when it follows a `-`".

Wait, but `-9223372036854775808` — is that valid? i64::MIN = -9223372036854775808. But the way we handle it: unary minus applied to number 9223372036854775808. But 9223372036854775808 overflows i64 (it's i64::MAX + 1). So parse_number fails with Overflow. So `-9223372036854775808` gives Overflow, not i64::MIN. The spec confirms: "this includes `9223372036854775808` even when it follows a `-`". So yes, Overflow. Good.

Now, evaluation.

```rust
fn eval_expr(expr: &Expr, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match expr {
        Expr::Num(n) => Ok(*n),
        Expr::Var(name) => {
            vars.get(name.as_str()).copied().ok_or(EvalError::UnknownVariable(name.clone()))
        }
        Expr::Add(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            a.checked_add(b).ok_or(EvalError::Overflow)
        }
        Expr::Sub(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            a.checked_sub(b).ok_or(EvalError::Overflow)
        }
        Expr::Mul(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            a.checked_mul(b).ok_or(EvalError::Overflow)
        }
        Expr::Div(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            if b == 0 { return Err(EvalError::DivisionByZero); }
            Ok(a / b)  // Rust's division
        }
        Expr::Rem(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            if b == 0 { return Err(EvalError::DivisionByZero); }
            Ok(a % b)  // Rust's remainder
        }
        Expr::Neg(a) => {
            let a = eval_expr(a, vars)?;
            a.checked_neg().ok_or(EvalError::Overflow)
        }
        Expr::Pow(base, exp) => {
            let base = eval_expr(base, vars)?;
            let exp = eval_expr(exp, vars)?;
            if exp < 0 { return Err(EvalError::NegativeExponent); }
            base.checked_pow(exp as u32).ok_or(EvalError::Overflow)
        }
    }
}
```

Wait, for `checked_pow`, the exponent is u32. exp is i64 and non-negative, so `exp as u32` is fine (exp fits in u32 range since it's a valid i64 and non-negative; but could exp be larger than u32::MAX? exp is i64, non-negative. If exp > u32::MAX, then `exp as u32` truncates. Hmm. But checked_pow would still compute base^(exp as u32). Actually if exp is huge, base^exp would overflow anyway (unless base is 0 or 1). Let me think.

Actually, `checked_pow` takes u32. If exp is like 5000000000, then `exp as u32` would be some truncated value. That's a bug. But realistically, if exp is that large, the result overflows. Let me handle it: if exp > some threshold, it overflows.

Hmm, but let me think. If base is 0 and exp is large, 0^large = 0. If base is 1, 1^large = 1. If base is -1, (-1)^large = ±1. Otherwise, base^large overflows for large exp.

Let me be careful. Let me cap: if exp as i64 > 63 or so, and base is not 0, 1, -1, it overflows. Actually, let me just handle the conversion carefully.

Actually, `i64::checked_pow` — wait, there's `i64::checked_pow(self, rhs: u32)`. So I need exp as u32. If exp > u32::MAX, I can't directly convert. Let me check: if exp >= 2^32, then for |base| >= 2, base^exp definitely overflows. For base in {0, 1, -1}, it doesn't. Let me handle:

```rust
Expr::Pow(base, exp) => {
    let base = eval_expr(base, vars)?;
    let exp = eval_expr(exp, vars)?;
    if exp < 0 { return Err(EvalError::NegativeExponent); }
    if exp > 63 && base.abs() >= 2 {
        return Err(EvalError::Overflow);
    }
    base.checked_pow(exp as u32).ok_or(EvalError::Overflow)
}
```

Hmm, but actually even exp up to 63 could overflow. checked_pow handles that. And for exp > 63 with |base| >= 2, it definitely overflows. Let me use a safer threshold. Actually, 2^63 = 9223372036854775808 which overflows i64. So if base = 2 and exp = 63, 2^63 overflows. checked_pow returns None. Good. If base = 2 and exp = 62, 2^62 = 4611686018427387904, fits. Good.

So for exp > 63 and |base| >= 2, definitely overflow. Let me set threshold. Actually, let me just handle the u32 conversion issue. If exp > u32::MAX as i64, then... Let me just do:

```rust
if exp < 0 { return Err(EvalError::NegativeExponent); }
if exp > 63 {
    // base^exp for exp > 63
    match base {
        0 => return Ok(0),
        1 => return Ok(1),
        -1 => return Ok(if exp % 2 == 0 { 1 } else { -1 }),
        _ => return Err(EvalError::Overflow),
    }
}
base.checked_pow(exp as u32).ok_or(EvalError::Overflow)
```

Wait, but 0^0 = 1. Let me check: base=0, exp=0. exp is not > 63. checked_pow(0, 0) = 1. Good.

Hmm, but what about base=0 and exp>63? 0^large = 0. My code returns Ok(0). Good.

Actually, let me reconsider. Is `exp > 63` the right threshold? For |base| >= 2, the smallest is 2^64 which overflows. 2^63 = 9223372036854775808 > i64::MAX. So 2^63 overflows. So for exp >= 63 and |base| >= 2, overflow. Let me use exp > 62? Hmm, 2^62 fits. 2^63 overflows. So for exp >= 63 and |base| >= 2, overflow. Let me just use the checked_pow for exp <= 62 and handle exp >= 63 specially.

Actually, simpler: since checked_pow handles everything up to u32::MAX correctly (returns None on overflow), the only issue is converting exp (i64) to u32 when exp > u32::MAX. Let me handle:

```rust
if exp < 0 { return Err(EvalError::NegativeExponent); }
if exp > u32::MAX as i64 {
    // exp is huge
    match base {
        0 => return Ok(0),
        1 => return Ok(1),
        -1 => return Ok(if (exp % 2) == 0 { 1 } else { -1 }),
        _ => return Err(EvalError::Overflow),
    }
}
base.checked_pow(exp as u32).ok_or(EvalError::Overflow)
```

This is cleaner. u32::MAX as i64 = 4294967295. If exp > that, handle specially. Otherwise convert to u32 and use checked_pow.

But wait, is there a case where exp is between 63 and u32::MAX and base is 0/1/-1? Yes, handled by the special case. And for |base| >= 2, overflow. Good.

Actually, let me reconsider the -1 case. (-1)^exp where exp is even = 1, odd = -1. exp % 2 — but exp is i64, and exp >= 0 here. exp % 2 works. Good.

Hmm, but actually, do

Time is up. Stop thinking and write the final answer now.