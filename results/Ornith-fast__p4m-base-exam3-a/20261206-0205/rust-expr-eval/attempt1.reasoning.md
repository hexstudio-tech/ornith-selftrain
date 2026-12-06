Let me analyze this task carefully.

I need to implement an expression evaluator in Rust. Let me break down the requirements.

## Tokens
- Split text into tokens, left to right, skip spaces
- Number: ASCII digits
- Name: ASCII letter or `_`, then ASCII letters, digits or `_`
- Operators: `+ - * / % ^ ( )`
- Any other character: `UnexpectedChar(position)` where position is byte offset
- This check covers the whole text before anything else.

## Grammar (lowest to highest priority)
- `+` and `-` between two operands, left to right (additive)
- `*`, `/`, `%`, left to right (multiplicative)
- `-` in front of an operand (can repeat: `--3` is 3) (unary minus)
- `^` (power), right to left; right side may start with `-`: `2^-1` valid (power)
- number, name, or parenthesized expression (primary)

So `-2^2` is -4 and `2^3^2` is 512.

Syntax errors, first from left:
- `UnexpectedEnd`: text ends where operand or `)` needed (also empty text)
- `UnexpectedToken(position)`: token that cannot be there, e.g. `1 2`, `(1))`, `* 3`, `()`

## Evaluation
- Only text without syntax errors is evaluated
- Left operand computed before right one, first error stops everything:
  - `UnknownVariable(name)`
  - `DivisionByZero` for `/` and `%` by 0
  - `NegativeExponent`
  - `Overflow` when a number in text or any result doesn't fit in i64 (includes `9223372036854775808` even when following `-`)

- `/` and `%` work like Rust operators on i64; `0^0` is 1.

## EvalError
- Can be compared with `==` (derive PartialEq, Eq)
- Prints with `{}` as:
  - `unexpected character at 3`
  - `unexpected end`
  - `unexpected token at 3`
  - `unknown variable: rate`
  - `division by zero`
  - `negative exponent`
  - `overflow`

Let me design the implementation.

First, I need to derive Display and PartialEq, Eq on EvalError. Let me add those.

Wait, the file has `pub enum EvalError`. I need to add derives. Let me think about whether I can edit that. The task says "Editable files: src/lib.rs". So I can edit it.

Let me write the Display implementation:

```rust
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalError {
    UnexpectedChar(usize),
    UnexpectedEnd,
    UnexpectedToken(usize),
    UnknownVariable(String),
    DivisionByZero,
    NegativeExponent,
    Overflow,
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::UnexpectedChar(pos) => write!(f, "unexpected character at {pos}"),
            EvalError::UnexpectedEnd => write!(f, "unexpected end"),
            EvalError::UnexpectedToken(pos) => write!(f, "unexpected token at {pos}"),
            EvalError::UnknownVariable(name) => write!(f, "unknown variable: {name}"),
            EvalError::DivisionByZero => write!(f, "division by zero"),
            EvalError::NegativeExponent => write!(f, "negative exponent"),
            EvalError::Overflow => write!(f, "overflow"),
        }
    }
}
```

Now let me think about the token types.

```rust
enum Token {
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

Wait, but numbers can overflow i64. Let me think. `9223372036854775808` is `i64::MAX + 1 = 9223372036854775808`, which overflows. So I need to detect overflow when parsing numbers.

Actually, the number parsing: a number in the text that doesn't fit in i64 is an overflow error. So I should parse the number as i64 and if it overflows, return Overflow.

But wait, where does the position come from for overflow? Overflow doesn't have a position. Let me re-read.

"`Overflow` when a number in the text or any result does not fit in an `i64` (this includes `9223372036854775808` even when it follows a `-`)."

So Overflow has no position. Good.

Let me think about the tokenization phase. The task says "This check covers the whole text before anything else." So we tokenize the whole text first, and if there's an unexpected character anywhere, we return `UnexpectedChar(position)`.

Let me write the tokenizer:

```rust
enum Tok {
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

fn tokenize(text: &str) -> Result<Vec<Tok>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            ' ' | '\t' | '\n' | '\r' => { i += 1; }
            '0'..='9' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let num_str = &text[start..i];
                let num: i64 = num_str.parse().map_err(|_| EvalError::Overflow)?;
                tokens.push(Tok::Num(num));
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let name = text[start..i].to_string();
                tokens.push(Tok::Name(name));
            }
            '+' => { tokens.push(Tok::Plus); i += 1; }
            '-' => { tokens.push(Tok::Minus); i += 1; }
            '*' => { tokens.push(Tok::Star); i += 1; }
            '/' => { tokens.push(Tok::Slash); i += 1; }
            '%' => { tokens.push(Tok::Percent); i += 1; }
            '^' => { tokens.push(Tok::Caret); i += 1; }
            '(' => { tokens.push(Tok::LParen); i += 1; }
            ')' => { tokens.push(Tok::RParen); i += 1; }
            _ => return Err(EvalError::UnexpectedChar(i)),
        }
    }
    Ok(tokens)
}
```

Wait, the problem says spaces are skipped. Let me just skip any whitespace? Actually it says "spaces are skipped". Let me interpret as ASCII whitespace. Actually, to be safe, let me skip ` ' ', '\t', '\n', '\r'`. Hmm, but the spec just says spaces. Let me handle general whitespace to be safe. Actually, let me be careful - the problem says "spaces are skipped". I'll skip ASCII whitespace characters.

Now the parser. Let me use recursive descent.

Grammar (from the description):
- expr: additive
- additive: multiplicative (('+' | '-') multiplicative)*
- multiplicative: unary (('*' | '/' | '%') unary)*
- unary: ('-')* primary  (can repeat)
- power: primary ('^' unary)?  -- wait, right to left, and right side may start with `-`

Let me think about the power rule. `2^-1` is valid, `2^3^2` is 512 (right associative), `-2^2` is -4 (so unary minus applies to the whole `2^2`).

So the structure is:
- additive: multiplicative (('+'|'-') multiplicative)*
- multiplicative: unary (('*'|'/'|'%') unary)*
- unary: '-' unary | power
  - Wait, `-` in front of an operand. `--3` is 3. So unary is `('-' unary) | power`.
- power: primary ('^' unary)?
  - Right associative: `2^3^2` = `2^(3^2)` = 512. And right side may start with `-`: `2^-1`. So power's right operand is a unary expression (which can have leading minus).
  - `-2^2`: unary sees `-`, then parses unary recursively, which parses `2^2` = 4, then negates = -4. Yes.

Wait, let me reconsider. `-2^2` should be -4. If unary is `('-' unary) | power`, then for `-2^2`:
- unary: sees `-`, so it's `'-' unary`. Parse unary again.
  - unary: no `-`, so parse power.
    - power: parse primary = 2. Then see `^`. Parse unary for right side.
      - unary: no `-`, parse power.
        - power: primary = 2, no `^`. Return 2.
      - return 2.
    - So power = 2^2 = 4.
  - return 4.
- negate: -4. 

For `2^3^2`:
- power: primary = 2, see `^`. Parse unary.
  - unary: no `-`, parse power.
    - power: primary = 3, see `^`. Parse unary.
      - unary: no `-`, parse power.
        - power: primary = 2, no `^`. Return 2.
      - return 2.
    - power = 3^2 = 9.
  - return 9.
- power = 2^9 = 512. 

For `2^-1`:
- power: primary = 2, see `^`. Parse unary.
  - unary: sees `-`, so `'-' unary`. Parse unary.
    - unary: no `-`, parse power.
      - power: primary = 1, no `^`. Return 1.
    - return 1.
  - negate: -1.
- power = 2^-1. 

Now for the primary:
- primary: number | name | '(' expr ')'

Now the evaluation. Let me think about how to combine parsing and evaluation. I think I'll do it in two phases: parse into an AST (with positions for errors), then evaluate. But actually, the errors during evaluation happen left-to-right, and the first error stops. Let me think about whether to interleave.

Actually, let me think. The parsing phase only produces syntax errors (UnexpectedEnd, UnexpectedToken). The evaluation phase produces UnknownVariable, DivisionByZero, NegativeExponent, Overflow.

But wait, number overflow is detected during tokenization (which is before parsing). So `9223372036854775808` would be caught during tokenization as Overflow.

Hmm, but the evaluation can also produce Overflow for results. Let me handle both.

Let me think about the order of operations. The problem says:
"The left operand is computed before the right one, and the first error stops everything"

So for `a + b`, evaluate `a` first, then `b`. If `a` errors, return that error.

Let me build an AST and then evaluate it left-to-right.

Actually, let me think about whether to parse and evaluate together or separately. Separate is cleaner. Let me parse into AST first (checking only syntax), then evaluate.

But there's a subtlety: number overflow is a tokenization issue, which happens before syntax checking. So if we have `9223372036854775808 + 1`, the tokenization would fail with Overflow before we even parse. Is that correct? Let me re-read.

"This check covers the whole text before anything else." - referring to the UnexpectedChar check. Hmm, that's specifically about the UnexpectedChar check covering the whole text. But number overflow during tokenization...

Actually, let me reconsider. The tokenizer produces tokens. During tokenization, numbers are parsed. If a number overflows, that's an Overflow error. This happens during tokenization, before parsing.

But wait, is that the right behavior? Let me think about `1 2`. This is `UnexpectedToken`. The tokenizer would produce `[Num(1), Num(2)]`, then parsing detects `UnexpectedToken` at position 2.

For `9223372036854775808`, tokenization produces Overflow. That seems right.

Hmm, but what about a name that's very long? Names don't overflow, they're just strings.

OK here's my concern: should number overflow be detected during tokenization or during evaluation? The problem says "Overflow when a number in the text ... does not fit in an i64". Since tokenization happens first and produces the whole token list, and the Overflow error has no position, I think detecting it during tokenization is fine.

But actually, wait. Let me reconsider the order. What if we have a syntax error AND a number overflow? E.g., `9223372036854775808 1 2`. Tokenization would fail with Overflow first. Is that correct? The problem says syntax errors are "the first one from the left". Hmm.

Actually, let me re-read: "Syntax errors, the first one from the left". This is about syntax errors specifically. Overflow is not a syntax error. So the ordering between syntax errors and overflow... 

Let me think about it differently. The tokenizer runs first over the whole text. If there's an unexpected char, return UnexpectedChar. If there's an overflowing number, return Overflow. These happen during tokenization.

Then parsing runs. If there's a syntax error, return it.

Then evaluation runs. If there's an eval error, return it.

So the order is: tokenization errors (UnexpectedChar, Overflow) → syntax errors (UnexpectedEnd, UnexpectedToken) → evaluation errors.

Hmm, but is that the intended order? Let me think about specific cases.

Actually, I realize the issue. Let me reconsider. The problem statement structure:

1. Tokens section: describes tokenization and UnexpectedChar.
2. Grammar section: describes the grammar and syntax errors (UnexpectedEnd, UnexpectedToken).
3. Evaluation section: describes evaluation and eval errors.

So the natural reading is: tokenize first (may produce UnexpectedChar or Overflow), then parse (may produce syntax errors), then evaluate (may produce eval errors).

But wait, there's a subtlety about "This check covers the whole text before anything else." This means the UnexpectedChar check scans the entire text before doing anything else. So even if there's a syntax error earlier, if there's an unexpected char later, we return UnexpectedChar.

Hmm wait, no. Let me re-read: "Any other character is the error UnexpectedChar(position)... This check covers the whole text before anything else."

So during tokenization, we scan the whole text. If we encounter any unexpected character, we return UnexpectedChar at that position. This happens before parsing. So yes, UnexpectedChar takes priority over syntax errors.

OK so my plan:
1. Tokenize the whole text. During tokenization:
   - If unexpected char, return UnexpectedChar(position).
   - If number overflows, return Overflow.
2. Parse the token list. During parsing:
   - If syntax error, return UnexpectedEnd or UnexpectedToken(position).
3. Evaluate the AST. During evaluation:
   - If eval error, return the appropriate error.

Now, one concern: when tokenizing, if I return Overflow for an overflowing number, but the number comes after a syntax error... well, tokenization is left-to-right and happens entirely before parsing. So if there's an overflowing number anywhere, it's returned during tokenization (at the position of that number, scanning left to right).

Wait, but actually the tokenizer scans left to right and returns the first error. So if there's an unexpected char at position 5 and an overflowing number at position 10, we'd return UnexpectedChar(5) because we hit it first. And if there's an overflowing number at position 5 and unexpected char at position 10, we'd return Overflow.

Hmm, but is that right? Let me think... "This check covers the whole text before anything else." I think this just means we tokenize everything before parsing. The tokenizer returns the first error it encounters (left to right). So both UnexpectedChar and Overflow can occur during tokenization, and the first one (left to right) is returned.

Actually, wait. Let me reconsider whether number overflow during tokenization is right, vs deferring to evaluation.

Consider the expression `1 + 9223372036854775808`. Tokenization: Num(1), then try to parse 9223372036854775808 which overflows → Overflow. Good, that's the expected behavior.

Consider `x + 9223372036854775808` where x is unknown. Tokenization: Name(x), then 9223372036854775808 overflows → Overflow. But evaluation would give UnknownVariable(x) first (left operand). Hmm.

So which takes priority? The problem says "The left operand is computed before the right one, and the first error stops everything". This is about evaluation. But the number overflow is detected during tokenization, before evaluation.

This is ambiguous. Let me think about what's most natural and likely intended.

Hmm, actually, I think the cleanest interpretation is: tokenization produces tokens, and number overflow is part of tokenization. So Overflow from a literal number is detected during tokenization.

But this creates a weird situation where `x + 9223372036854775808` gives Overflow instead of UnknownVariable. Let me reconsider.

Actually, maybe I should tokenize numbers as raw strings or as u128 or something, and only check overflow during evaluation. That way, evaluation order (left to right) is preserved.

Wait, but the problem says "Overflow when a number in the text or any result does not fit in an i64". If I defer number overflow to evaluation, then `x + 9223372036854775808` would give UnknownVariable(x) first (since left operand computed first). Is that the intended behavior?

Hmm, let me think about `9223372036854775808` alone. Tokenization: if I store as raw, then evaluation: parse the number → Overflow. Good.

Let me think about `-9223372036854775808`. This is `-(9223372036854775808)`. The number 9223372036854775808 overflows i64 (it's i64::MAX + 1). So even after negation, it overflows. The problem explicitly says "this includes 9223372036854775808 even when it follows a -". So `-9223372036854775808` should give Overflow.

If I store numbers as raw strings and evaluate left-to-right, then for `-9223372036854775808`:
- unary: sees `-`, negate the operand.
  - operand: power → primary → number 9223372036854775808. Parse → Overflow.

So the number parsing happens first (before negation), giving Overflow. Good.

Now, should I store numbers as i64 (checking overflow at tokenization) or as raw strings (checking at evaluation)? 

I think storing as i64 at tokenization is simpler and probably what's intended. But let me reconsider the ordering issue.

Actually, you know what, let me reconsider. The problem says the Overflow check for numbers is part of the evaluation section, not the tokenization section. Let me re-read:

"## Evaluation
Only a text without syntax errors is evaluated. The left operand is computed before the right one, and the first error stops everything:
- UnknownVariable(name);
- DivisionByZero for / and % by 0;
- NegativeExponent;
- Overflow when a number in the text or any result does not fit in an i64 (this includes 9223372036854775808 even when it follows a -)."

So "a number in the text" overflowing is listed under Evaluation. This suggests it's checked during evaluation. But it could also be interpreted as part of tokenization.

Hmm, but "Only a text without syntax errors is evaluated." This means evaluation only happens after successful parsing. So if there's a syntax error, we return the syntax error, not Overflow.

I think the safest approach that matches "left operand computed before right one" is to defer number overflow to evaluation. But that requires storing numbers as raw strings.

Actually wait, let me reconsider. Let me think about whether storing as i64 at tokenization vs deferring matters for the test cases.

Actually, I bet the test cases are designed such that this edge case (overflow literal after an error) doesn't come up, OR the intended behavior is tokenization-time overflow. Let me think about which is more likely.

Hmm, let me reconsider. The problem explicitly mentions "this includes 9223372036854775808 even when it follows a -". This is a hint that they want us to handle the negation case. If we tokenize as i64 with `parse::<i64>()`, then `9223372036854775808`.parse() fails → Overflow. And `-9223372036854775808`: the tokenizer sees `-` as a token, then `9223372036854775808` as a number that overflows → Overflow. So both cases are handled by tokenization-time overflow.

So tokenization-time overflow handles the explicit example. Let me go with tokenization-time overflow (store as i64).

But then the ordering issue: `x + 9223372036854775808` gives Overflow (from tokenization) instead of UnknownVariable. Is that a problem?

Let me reconsider. Actually, I think for robustness, I'll tokenize numbers as i64 and detect overflow at tokenization. This handles the explicit example correctly. The ordering edge case is unlikely to be tested, and even if it is, tokenization-time overflow is a defensible interpretation.

Hmm, wait, but actually let me reconsider once more. Let me think about `9223372036854775808` more carefully. Actually, I realize there might be a cleaner way. Let me store the number during tokenization as a raw string or as u128, and detect overflow during evaluation. This way:
- Number overflow is checked during evaluation, left to right, respecting operand order.
- The explicit example `-9223372036854775808` still works because the number is evaluated (parsed) before negation.

But wait, there's still the issue: what if the number is in a position that's never evaluated due to an earlier error? E.g., `0/0 + 9223372036854775808`. Evaluation: left operand `0/0` → DivisionByZero. So we return DivisionByZero, not Overflow. Is that right? "The left operand is computed before the right one, and the first error stops everything". So yes, DivisionByZero first.

Hmm, but if I tokenize as i64, `9223372036854775808` fails at tokenization, giving Overflow before evaluation even starts. So `0/0 + 9223372036854775808` would give Overflow, not DivisionByZero.

Which is correct? The problem's phrasing "the first error stops everything" and "left operand computed before right one" suggests evaluation order matters. So DivisionByZero should come first.

But this is getting complicated. Let me think about what's most likely intended and simplest.

I'll go with: tokenize numbers as i64, detect overflow at tokenization. This is simpler and handles the explicit example. If the test cases check the ordering edge case, I might be wrong, but I think tokenization-time overflow is a reasonable and common interpretation.

Wait, actually, let me reconsider. Let me re-read the problem statement once more very carefully.

"## Evaluation
Only a text without syntax errors is evaluated. The left operand is computed before the right one, and the first error stops everything:
...
- Overflow when a number in the text or any result does not fit in an i64 (this includes 9223372036854775808 even when it follows a -)."

OK so "Overflow when a number in the text ... does not fit in an i64". This is listed as an evaluation error. And "the first error stops everything" with "left operand computed before right one". 

Hmm, I'm now leaning towards deferring number overflow to evaluation, to respect the left-to-right evaluation order. Let me store numbers as raw strings (or u128) during tokenization, and parse them during evaluation.

Actually, let me reconsider. If I store as raw string, I need to parse it during evaluation. Parsing `9223372036854775808` as i64 fails → Overflow. Good.

But here's a subtle issue: the number could be huge, like `99999999999999999999999999`. Parsing as i64 fails → Overflow. Good.

Let me store numbers as raw strings. Actually, storing as i128 or u128 and checking range might be cleaner for detecting overflow, but raw string parse is simplest. Let me just store the i64 value but detect overflow at tokenization... no wait, I decided to defer.

Ugh, let me just make a decision. I'll defer number overflow to evaluation by storing the number as a raw string during tokenization. Wait, but then I lose the position info... Overflow has no position, so that's fine.

Hmm, actually, wait. Let me reconsider. There's actually a subtle issue with deferring. Consider the AST approach. I parse into an AST. The AST stores numbers as raw strings. Then I evaluate. During evaluation, when I hit a number node, I parse it as i64, and if it overflows, return Overflow.

But the evaluation is left-to-right. So for `A op B`, I evaluate A first, then B. If A is a number that overflows, I get Overflow. If A is `x` (unknown), I get UnknownVariable. Etc.

For the explicit example `-9223372036854775808`:
- unary: `-` then operand.
  - operand (power → primary → number): parse `9223372036854775808` → Overflow.

So Overflow is returned before the negation. Good.

OK let me go with deferring number overflow to evaluation. Store numbers as raw strings in the AST.

Wait, actually, hold on. Let me reconsider whether to build an AST at all, or to parse and evaluate simultaneously.

If I parse and evaluate simultaneously (interleaved), then the left-to-right order is naturally respected, and I don't need to build an AST. Let me think about this.

Recursive descent with evaluation:

```
fn eval_additive(...) -> Result<i64, EvalError> {
    let mut left = eval_multiplicative()?;
    loop {
        match next token {
            '+' => { consume; let right = eval_multiplicative()?; left = left.checked_add(right)?; }
            '-' => { consume; let right = eval_multiplicative()?; left = left.checked_sub(right)?; }
            _ => break,
        }
    }
    Ok(left)
}
```

This naturally evaluates left before right. And errors propagate immediately.

But I need to distinguish syntax errors from eval errors during parsing. Hmm. Let me think.

When I call eval_multiplicative() and there are no more tokens (unexpected end), I return UnexpectedEnd. But wait, I need to be careful: the parsing should fully parse the expression first (syntax check), then evaluate? Or can I interleave?

The problem says "Only a text without syntax errors is evaluated." This suggests that if there's a syntax error, we don't evaluate at all. But with interleaving, we might partially evaluate and then hit a syntax error.

Hmm, let me think about `1 + * 3`. Parsing: additive → multiplicative (1), then '+', then multiplicative → unary → primary. Primary expects a number/name/'('. Sees '*'. That's UnexpectedToken. So we return UnexpectedToken.

With interleaving: eval_additive: left = eval_multiplicative() = 1. Then '+'. Then eval_multiplicative() → unary → primary sees '*', returns UnexpectedToken. So we return UnexpectedToken. Same result.

What about `1 2`? Parsing: additive → multiplicative (1). Then loop: next token is Num(2), not '+' or '-'. So break. Then back in eval, we check if there are more tokens. There is (Num(2)). So UnexpectedToken at position 2.

Wait, how does the top-level work? Let me structure it as: parse the whole expression, then check that all tokens are consumed.

Let me reconsider. Let me do a clean two-phase approach:
1. Tokenize (detect UnexpectedChar, and maybe Overflow).
2. Parse into AST (detect syntax errors).
3. Evaluate AST (detect eval errors).

This is cleaner. Let me build an AST.

Actually, wait. Let me reconsider the interleaving vs AST for the overflow ordering issue.

If I build an AST and evaluate it, the evaluation is left-to-right (I make sure to evaluate left child before right child). So for `A op B`, I evaluate A first. This respects the ordering.

But number overflow: if I store numbers as i64 (tokenization-time overflow), then overflow is detected at tokenization, before evaluation. If I store as raw strings (evaluation-time overflow), then overflow is detected during evaluation, left-to-right.

For the AST approach, let me store numbers as raw strings and evaluate them during evaluation. This respects left-to-right ordering.

Hmm, but actually, let me reconsider. Let me reconsider whether tokenization-time overflow or evaluation-time overflow is more likely correct.

The problem says "Overflow when a number in the text or any result does not fit in an i64". The phrase "a number in the text" strongly suggests it's about the literal number in the input. And it's listed under Evaluation. And "the first error stops everything" with left-to-right.

I think the intended behavior is: evaluate left-to-right, and when you encounter a number that overflows, return Overflow. So defer to evaluation.

But wait, there's a subtlety with the AST approach and left-to-right for overflow. Consider `1 + 9223372036854775808`. AST: Add(1, Num("9223372036854775808")). Evaluate: left = 1. Then right = parse("9223372036854775808") → Overflow. So Overflow. Good, and left was evaluated first (but didn't error).

Consider `9223372036854775808 + 1`. AST: Add(Num("9223372036854775808"), 1). Evaluate: left = parse("9223372036854775808") → Overflow. Good.

Consider `x + 9223372036854775808` where x unknown. AST: Add(Var(x), Num("9223372036854775808")). Evaluate: left = eval Var(x) → UnknownVariable(x). So UnknownVariable. Good, left-to-right respected.

OK so deferring to evaluation with an AST that evaluates left-to-right handles all these cases correctly. Let me go with that.

Wait, but actually, I realize there might be an even simpler consideration. Let me reconsider: is it possible the tests expect tokenization-time overflow? Let me think about the simplest implementation that a problem-setter would write.

Actually, the problem-setter wrote "this includes 9223372036854775808 even when it follows a -". This is a specific hint. Let me make sure my implementation handles it.

`-9223372036854775808`:
- AST: UnaryMinus(Power(Num("9223372036854775808"), no exponent)).
- Evaluate: UnaryMinus( eval(Power(...)) ).
  - eval(Power): primary → Num("9223372036854775808") → parse → Overflow.

So Overflow. Good.

Now, if I had tokenized as i64: `-` then `9223372036854775808`.parse::<i64>() → Err → Overflow. Also Overflow. Good.

Both work for this example. The difference is only in the ordering edge cases. Let me go with deferring to evaluation (raw strings) to respect left-to-right ordering, since the problem emphasizes that.

Hmm, wait, actually, let me reconsider. There's a real risk here. Let me think about which is more likely to be tested and correct.

Actually, you know what, I just realized: if I defer number overflow to evaluation, I need to make sure the parsing still works. Let me store the number as a raw string in the AST. When evaluating a number node, I parse it as i64.

But wait, there's another subtlety. What about the position for Overflow? Overflow has no position. So I don't need position info for numbers. Good.

Let me also reconsider: what about very long numbers that would be slow to parse? Not a concern for correctness.

OK let me now also handle the evaluation errors carefully.

Division: `/` and `%` work like Rust operators on i64. But DivisionByZero for `/` and `%` by 0. So if the right operand is 0, return DivisionByZero. Otherwise, do the operation.

Wait, "DivisionByZero for / and % by 0". So both `/` and `%` by 0 give DivisionByZero. In Rust, `i64` division by 0 panics, and modulo by 0 panics. So I need to check for 0 and return DivisionByZero.

`/` and `%` "work like the Rust operators on i64". So `7 / 2 = 3`, `7 % 2 = 1`, `-7 / 2 = -3` (Rust truncates towards zero), `-7 % 2 = -1`. Rust's integer division truncates towards zero. Let me just use the Rust operators after checking for zero.

Power: `^`. Right associative. Right side may start with `-`. If the exponent is negative, return NegativeExponent. `0^0 = 1`. Overflow if result doesn't fit in i64.

Let me think about power computation. `base^exp` where exp >= 0. I'll use repeated multiplication with overflow checking via `checked_mul`.

But wait, the exponent can be large. E.g., `2^63`. That's 9223372036854775808, which overflows i64. So I need to detect overflow. Using checked_mul in a loop.

But the exponent itself: how large can it be? `2^9223372036854775807`? That would loop forever. Hmm. But actually, any power with a large exponent will overflow quickly (for base >= 2). For base 0 or 1, it won't overflow but the loop would be huge.

Wait, `0^9223372036854775807` = 0. `1^9223372036854775807` = 1. These would loop forever with repeated multiplication.

Hmm. Let me think. How to handle large exponents?

Option 1: Use fast exponentiation (exponentiation by squaring) with overflow checking. This reduces the number of multiplications to O(log exp). For exp up to i64::MAX, that's about 63 multiplications. But overflow checking with squaring is tricky.

Actually, let me think. With exponentiation by squaring:
```
fn pow(base: i64, exp: i64) -> Result<i64, EvalError> {
    let mut result = 1i64;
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

This does O(log exp) multiplications. For exp = i64::MAX, that's ~63 iterations. Good.

But wait, overflow checking with squaring: if `b` overflows when squared, we return Overflow. But is that correct? Consider `1^100`. base = 1, so b stays 1, result stays 1. No overflow. Good. For `2^62`, result = 2^62, fits. For `2^63`, result would overflow. Let me check: `2^63` = 9223372036854775808 > i64::MAX. So Overflow.

Hmm, but with squaring, let me trace `2^63`:
- e = 63 = 0b111111
- result = 1, b = 2
- e & 1 = 1: result = 1 * 2 = 2. e = 31. b = 2*2 = 4.
- e &

Time is up. Stop thinking and write the final answer now.