Looking at this task, I need to implement a tokenizer, a recursive descent parser following the given grammar, and an evaluator with proper error handling.

Let me analyze the key requirements:
- Tokenizer with byte-offset positions
- Grammar precedence: binary `+/-` < `*/%` < unary `-` < `^` (right-assoc) < primary
- `-2^2` = -4 (unary binds looser than `^`), `2^3^2` = 512
- Various runtime errors with specific Display formatting

Here's my implementation:

src/lib.rs
```rust
use std::collections::HashMap;

#[derive(PartialEq, Eq)]
pub enum EvalError {
    UnexpectedChar(usize),
    UnexpectedEnd,
    UnexpectedToken(usize),
    UnknownVariable(String),
    DivisionByZero,
    NegativeExponent,
    Overflow,
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

impl std::error::Error for EvalError {}

#[derive(Debug, PartialEq, Eq)]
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

struct Token {
    kind: TokenKind,
    pos: usize,
}

#[derive(Debug)]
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

fn tokenize(text: &str) -> Result<Vec<Token>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b' ' {
            i += 1;
            continue;
        }
        let pos = i;
        if c.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Num(text[start..i].to_string()),
                pos,
            });
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphabetic() || bytes[i].is_ascii_digit() || bytes[i] == b'_')
            {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Name(text[start..i].to_string()),
                pos,
            });
        } else {
            let kind = match c {
                b'+' => TokenKind::Plus,
                b'-' => TokenKind::Minus,
                b'*' => TokenKind::Star,
                b'/' => TokenKind::Slash,
                b'%' => TokenKind::Percent,
                b'^' => TokenKind::Caret,
                b'(' => TokenKind::LParen,
                b')' => TokenKind::RParen,
                _ => return Err(EvalError::UnexpectedChar(pos)),
            };
            tokens.push(Token { kind, pos });
            i += 1;
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn unexpected(&self, tok: Option<&Token>) -> EvalError {
        match tok {
            None => EvalError::UnexpectedEnd,
            Some(t) => EvalError::UnexpectedToken(t.pos),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_term()?;
        loop {
            match self.peek().map(|t| &t.kind) {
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

    fn parse_term(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek().map(|t| &t.kind) {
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

    fn parse_unary(&mut self) -> Result<Expr, EvalError> {
        if self.peek().map(|t| &t.kind) == Some(TokenKind::Minus) {
            self.pos += 1;
            let operand = self.parse_unary()?;
            Ok(Expr::Neg(Box::new(operand)))
        } else {
            self.parse_power()
        }
    }

    fn parse_power(&mut self) -> Result<Expr, EvalError> {
        let base = self.parse_primary()?;
        if self.peek().map(|t| &t.kind) == Some(TokenKind::Caret) {
            self.pos += 1;
            let exponent = self.parse_unary()?;
            Ok(Expr::Pow(Box::new(base), Box::new(exponent)))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, EvalError> {
        match self.peek() {
            Some(Token {
                kind: TokenKind::Num(s),
                ..
            }) => {
                self.pos += 1;
                let n: i64 = s
                    .parse()
                    .map_err(|_| EvalError::Overflow)?;
                Ok(Expr::Num(n))
            }
            Some(Token {
                kind: TokenKind::Name(s),
                ..
            }) => {
                self.pos += 1;
                Ok(Expr::Var(s.clone()))
            }
            Some(Token {
                kind: TokenKind::LParen,
                ..
            }) => {
                self.pos += 1;
                let e = self.parse_expr()?;
                match self.peek() {
                    Some(Token {
                        kind: TokenKind::RParen,
                        ..
                    }) => {
                        self.pos += 1;
                        Ok(e)
                    }
                    other => Err(self.unexpected(other)),
                }
            }
            other => Err(self.unexpected(other)),
        }
    }
}

fn eval_expr(expr: &Expr, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match expr {
        Expr::Num(n) => Ok(*n),
        Expr::Var(name) => vars
            .get(name.as_str())
            .copied()
            .ok_or_else(|| EvalError::UnknownVariable(name.clone())),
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
            if b == 0 {
                return Err(EvalError::DivisionByZero);
            }
            Ok(a / b)
        }
        Expr::Rem(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            if b == 0 {
                return Err(EvalError::DivisionByZero);
            }
            Ok(a % b)
        }
        Expr::Neg(a) => {
            let a = eval_expr(a, vars)?;
            a.checked_neg().ok_or(EvalError::Overflow)
        }
        Expr::Pow(base, exp) => {
            let base = eval_expr(base, vars)?;
            let exp = eval_expr(exp, vars)?;
            if exp < 0 {
                return Err(EvalError::NegativeExponent);
            }
            if exp > u32::MAX as i64 {
                return match base {
                    0 => Ok(0),
                    1 => Ok(1),
                    -1 => Ok(if exp % 2 == 0 { 1 } else { -1 }),
                    _ => Err(EvalError::Overflow),
                };
            }
            base.checked_pow(exp as u32).ok_or(EvalError::Overflow)
        }
    }
}

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        return Err(parser.unexpected(parser.peek()));
    }
    eval_expr(&expr, vars)
}
```