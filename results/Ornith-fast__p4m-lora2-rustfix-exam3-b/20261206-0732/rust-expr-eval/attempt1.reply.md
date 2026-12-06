Looking at this task, I need to implement a tokenizer, recursive-descent parser/evaluator with proper precedence, and error handling with Display.

Let me analyze the grammar precedence (low to high): `+/-` → `*//%` → unary `-` → `^` (right-assoc) → primary.

Key subtleties:
- Number overflow detected during tokenization (literal value must fit in i64, even after `-`)
- `UnexpectedEnd` when text ends where operand/`)` needed; `UnexpectedToken` for stray tokens
- Left operand computed before right (natural in recursive descent)
- Overflow via `checked_*` operations

Here's my implementation:

src/lib.rs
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

impl std::error::Error for EvalError {}

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Tok {
    kind: Kind,
    pos: usize,
}

fn parse_number(s: &str) -> Result<i64, EvalError> {
    let mut val: i64 = 0;
    for c in s.chars() {
        let d = (c as u8 - b'0') as i64;
        val = val
            .checked_mul(10)
            .and_then(|v| v.checked_add(d))
            .ok_or(EvalError::Overflow)?;
    }
    Ok(val)
}

fn tokenize(text: &str) -> Result<Vec<Tok>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        match c {
            b' ' => i += 1,
            b'0'..=b'9' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let num = parse_number(&text[start..i])?;
                tokens.push(Tok { kind: Kind::Num(num), pos: start });
            }
            _ if c.is_ascii_alphabetic() || c == b'_' => {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_')
                {
                    i += 1;
                }
                let name = text[start..i].to_string();
                tokens.push(Tok { kind: Kind::Name(name), pos: start });
            }
            b'+' => {
                tokens.push(Tok { kind: Kind::Plus, pos: i });
                i += 1;
            }
            b'-' => {
                tokens.push(Tok { kind: Kind::Minus, pos: i });
                i += 1;
            }
            b'*' => {
                tokens.push(Tok { kind: Kind::Star, pos: i });
                i += 1;
            }
            b'/' => {
                tokens.push(Tok { kind: Kind::Slash, pos: i });
                i += 1;
            }
            b'%' => {
                tokens.push(Tok { kind: Kind::Percent, pos: i });
                i += 1;
            }
            b'^' => {
                tokens.push(Tok { kind: Kind::Caret, pos: i });
                i += 1;
            }
            b'(' => {
                tokens.push(Tok { kind: Kind::LParen, pos: i });
                i += 1;
            }
            b')' => {
                tokens.push(Tok { kind: Kind::RParen, pos: i });
                i += 1;
            }
            _ => return Err(EvalError::UnexpectedChar(i)),
        }
    }
    Ok(tokens)
}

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

struct Parser<'a> {
    tokens: Vec<Tok>,
    pos: usize,
    vars: &'a HashMap<&str, i64>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn parse_expr(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Tok { kind: Kind::Plus, .. }) => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = left
                        .checked_add(right)
                        .ok_or(EvalError::Overflow)?;
                }
                Some(Tok { kind: Kind::Minus, .. }) => {
                    self.advance();
                    let right = self.parse_term()?;
                    left = left
                        .checked_sub(right)
                        .ok_or(EvalError::Overflow)?;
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
                Some(Tok { kind: Kind::Star, .. }) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    left = left
                        .checked_mul(right)
                        .ok_or(EvalError::Overflow)?;
                }
                Some(Tok { kind: Kind::Slash, .. }) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left
                        .checked_div(right)
                        .ok_or(EvalError::Overflow)?;
                }
                Some(Tok { kind: Kind::Percent, .. }) => {
                    self.advance();
                    let right = self.parse_factor()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left
                        .checked_rem(right)
                        .ok_or(EvalError::Overflow)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<i64, EvalError> {
        if self.peek().map(|t| t.kind == Kind::Minus).unwrap_or(false) {
            self.advance();
            let val = self.parse_factor()?;
            return val.checked_neg().ok_or(EvalError::Overflow);
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<i64, EvalError> {
        let base = self.parse_primary()?;
        if self.peek().map(|t| t.kind == Kind::Caret).unwrap_or(false) {
            self.advance();
            let exp = self.parse_factor()?;
            if exp < 0 {
                return Err(EvalError::NegativeExponent);
            }
            return power(base, exp as u64);
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<i64, EvalError> {
        match self.peek() {
            None => Err(EvalError::UnexpectedEnd),
            Some(Tok { kind: Kind::Num(n), .. }) => {
                self.advance();
                Ok(*n)
            }
            Some(Tok { kind: Kind::Name(s), .. }) => {
                self.advance();
                match self.vars.get(s.as_str()) {
                    Some(v) => Ok(*v),
                    None => Err(EvalError::UnknownVariable(s.clone())),
                }
            }
            Some(Tok { kind: Kind::LParen, .. }) => {
                self.advance();
                let val = self.parse_expr()?;
                match self.peek() {
                    Some(Tok { kind: Kind::RParen, .. }) => {
                        self.advance();
                        Ok(val)
                    }
                    Some(t) => Err(EvalError::UnexpectedToken(t.pos)),
                    None => Err(EvalError::UnexpectedEnd),
                }
            }
            Some(t) => Err(EvalError::UnexpectedToken(t.pos)),
        }
    }
}

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        vars,
    };
    let result = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        let t = &parser.tokens[parser.pos];
        return Err(EvalError::UnexpectedToken(t.pos));
    }
    Ok(result)
}
```