Looking at this task, I need to implement a tokenizer, a recursive-descent parser following the given grammar, and careful evaluation with error handling.

Let me analyze the key requirements:
- Tokenization with byte-offset positions, checking whole text first
- Grammar with specific precedence: additive < multiplicative < unary-minus < exponent < primary
- Careful overflow detection (numbers parsed as positive, `i64::MIN / -1` overflow, etc.)
- `Display` and `std::error::Error` implementations

Let me write the complete implementation:

src/lib.rs
```rust
use std::collections::HashMap;
use std::error::Error;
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
            EvalError::UnexpectedChar(p) => write!(f, "unexpected character at {p}"),
            EvalError::UnexpectedEnd => write!(f, "unexpected end"),
            EvalError::UnexpectedToken(p) => write!(f, "unexpected token at {p}"),
            EvalError::UnknownVariable(name) => write!(f, "unknown variable: {name}"),
            EvalError::DivisionByZero => write!(f, "division by zero"),
            EvalError::NegativeExponent => write!(f, "negative exponent"),
            EvalError::Overflow => write!(f, "overflow"),
        }
    }
}

impl Error for EvalError {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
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

struct Parser {
    toks: Vec<(Tok, usize)>,
    pos: usize,
}

fn tokenize(text: &str) -> Result<Vec<(Tok, usize)>, EvalError> {
    let bytes = text.as_bytes();
    let mut toks = Vec::new();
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
            toks.push((Tok::Num(String::from_utf8_lossy(&bytes[start..i]).into_owned()), start));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < bytes.len()
                && (bytes[i].is_ascii_alphabetic()
                    || bytes[i].is_ascii_digit()
                    || bytes[i] == b'_')
            {
                i += 1;
            }
            toks.push((Tok::Name(String::from_utf8_lossy(&bytes[start..i]).into_owned()), start));
        } else {
            let tok = match c {
                b'+' => Tok::Plus,
                b'-' => Tok::Minus,
                b'*' => Tok::Star,
                b'/' => Tok::Slash,
                b'%' => Tok::Percent,
                b'^' => Tok::Caret,
                b'(' => Tok::LParen,
                b')' => Tok::RParen,
                _ => return Err(EvalError::UnexpectedChar(start)),
            };
            toks.push((tok, start));
            i += 1;
        }
    }
    Ok(toks)
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|(t, _)| t)
    }

    fn next_pos(&self) -> Option<usize> {
        self.toks.get(self.pos).map(|(_, p)| *p)
    }

    fn eat(&mut self) -> Option<&Tok> {
        let r = self.peek();
        if r.is_some() {
            self.pos += 1;
        }
        r
    }

    fn parse_number(&mut self, num: &str) -> Result<i64, EvalError> {
        num.parse::<i64>()
            .map_err(|_| EvalError::Overflow)
    }

    fn eval_power(&mut self) -> Result<i64, EvalError> {
        let base = self.eval_primary()?;
        if self.peek() == Some(&Tok::Caret) {
            self.eat();
            let exp = self.eval_unary()?;
            compute_power(base, exp)
        } else {
            Ok(base)
        }
    }

    fn eval_unary(&mut self) -> Result<i64, EvalError> {
        if self.peek() == Some(&Tok::Minus) {
            self.eat();
            let v = self.eval_unary()?;
            v.checked_neg().ok_or(EvalError::Overflow)
        } else {
            self.eval_power()
        }
    }

    fn eval_multiplicative(&mut self) -> Result<i64, EvalError> {
        let mut left = self.eval_unary()?;
        while matches!(self.peek(), Some(&Tok::Star) | Some(&Tok::Slash) | Some(&Tok::Percent)) {
            let op = self.peek().cloned().unwrap();
            self.eat();
            let right = self.eval_unary()?;
            left = match op {
                Tok::Star => left.checked_mul(right).ok_or(EvalError::Overflow)?,
                Tok::Slash => {
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    if left == i64::MIN && right == -1 {
                        return Err(EvalError::Overflow);
                    }
                    left / right
                }
                Tok::Percent => {
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    if left == i64::MIN && right == -1 {
                        return Err(EvalError::Overflow);
                    }
                    left % right
                }
                _ => unreachable!(),
            };
        }
        Ok(left)
    }

    fn eval_additive(&mut self) -> Result<i64, EvalError> {
        let mut left = self.eval_multiplicative()?;
        while matches!(self.peek(), Some(&Tok::Plus) | Some(&Tok::Minus)) {
            let op = self.peek().cloned().unwrap();
            self.eat();
            let right = self.eval_multiplicative()?;
            left = match op {
                Tok::Plus => left.checked_add(right).ok_or(EvalError::Overflow)?,
                Tok::Minus => left.checked_sub(right).ok_or(EvalError::Overflow)?,
                _ => unreachable!(),
            };
        }
        Ok(left)
    }

    fn eval_primary(&mut self) -> Result<i64, EvalError> {
        match self.eat() {
            None => Err(EvalError::UnexpectedEnd),
            Some(Tok::Num(n)) => self.parse_number(n),
            Some(Tok::Name(name)) => match vars.get(name.as_str()) {
                Some(&v) => Ok(v),
                None => Err(EvalError::UnknownVariable(name.clone())),
            },
            Some(Tok::LParen) => {
                let v = self.eval_additive()?;
                match self.eat() {
                    Some(Tok::RParen) => Ok(v),
                    _ => Err(EvalError::UnexpectedToken(
                        self.next_pos().unwrap_or(0),
                    )),
                }
            }
            _ => Err(EvalError::UnexpectedToken(
                self.next_pos().unwrap_or(0),
            )),
        }
    }

    fn eval(&mut self) -> Result<i64, EvalError> {
        if self.toks.is_empty() {
            return Err(EvalError::UnexpectedEnd);
        }
        let v = self.eval_additive()?;
        if self.pos != self.toks.len() {
            return Err(EvalError::UnexpectedToken(self.next_pos().unwrap_or(0)));
        }
        Ok(v)
    }
}

fn compute_power(base: i64, exp: i64) -> Result<i64, EvalError> {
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

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let toks = tokenize(text)?;
    let mut parser = Parser { toks, pos: 0 };
    parser.eval()
}
```

The key design decisions:

1. **Tokenizer** scans left-to-right using byte offsets, returning the first `UnexpectedChar` (covering the whole text before syntax analysis, since tokenization runs first).

2. **Grammar** implemented as recursive descent in the exact precedence order given. The `power` rule uses `unary` on its right side (`primary ('^' unary)?`), which correctly handles both `-2^2 = -(2^2) = -4` and `2^-1` (valid syntax, yields `NegativeExponent`).

3. **Overflow handling**:
   - Number tokens are parsed as positive `i64`, so `9223372036854775808` overflows even after a unary minus.
   - Unary minus uses `checked_neg`.
   - All arithmetic uses `checked_*` operations.
   - Division/remainder check `b == 0` (DivisionByZero) and `i64::MIN / -1` (Overflow), matching Rust's panic conditions.
   - Power uses binary exponentiation with `checked_mul`, which keeps all intermediates ≤ the true magnitude, so overflow is detected correctly.

4. **Error reporting**: first error from the left wins; trailing tokens after a valid expression produce `UnexpectedToken`.