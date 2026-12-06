Looking at this task, I need to implement a tokenizer, a recursive descent parser following the given grammar, and an evaluator with proper error handling.

Let me analyze the key requirements:
- Tokenizer with byte-offset positions
- Grammar with specific precedence (add/sub → mul/div/mod → unary minus → power → primary)
- Right-associative power where the right operand can start with `-`
- Left-to-right evaluation with first-error-stops behavior
- Proper `Display` and `PartialEq` for `EvalError`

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

#[derive(PartialEq, Eq)]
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

#[derive(PartialEq, Eq)]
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

fn tokenize(text: &str) -> Result<Vec<(Tok, usize)>, EvalError> {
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
            tokens.push((Tok::Num(text[start..i].to_string()), start));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < bytes.len()
                && (bytes[i].is_ascii_alphabetic() || bytes[i].is_ascii_digit() || bytes[i] == b'_')
            {
                i += 1;
            }
            tokens.push((Tok::Name(text[start..i].to_string()), start));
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
            tokens.push((tok, start));
            i += 1;
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(Tok, usize)>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&(Tok, usize)> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<(Tok, usize)> {
        let t = self.tokens.get(self.pos).copied();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<Expr, EvalError> {
        self.parse_addsub()
    }

    fn parse_addsub(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_muldiv()?;
        loop {
            match self.peek() {
                Some((Tok::Plus, _)) => {
                    self.next();
                    let right = self.parse_muldiv()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Some((Tok::Minus, _)) => {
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
                Some((Tok::Star, _)) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Some((Tok::Slash, _)) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                Some((Tok::Percent, _)) => {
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
        let mut count = 0;
        while matches!(self.peek(), Some((Tok::Minus, _))) {
            self.next();
            count += 1;
        }
        let mut expr = self.parse_power()?;
        if count % 2 == 1 {
            expr = Expr::Neg(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_power(&mut self) -> Result<Expr, EvalError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some((Tok::Caret, _))) {
            self.next();
            let exp = self.parse_unary()?;
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<Expr, EvalError> {
        match self.peek() {
            Some((Tok::Num(s), _)) => {
                self.next();
                let n: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
                Ok(Expr::Num(n))
            }
            Some((Tok::Name(s), _)) => {
                self.next();
                Ok(Expr::Var(s.clone()))
            }
            Some((Tok::LParen, _)) => {
                self.next();
                let expr = self.parse_expr()?;
                match self.next() {
                    Some((Tok::RParen, _)) => Ok(expr),
                    Some((_, pos)) => Err(EvalError::UnexpectedToken(pos)),
                    None => Err(EvalError::UnexpectedEnd),
                }
            }
            Some((_, pos)) => Err(EvalError::UnexpectedToken(pos)),
            None => Err(EvalError::UnexpectedEnd),
        }
    }
}

fn eval_expr(e: &Expr, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match e {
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
            a.checked_div(b).ok_or(EvalError::Overflow)
        }
        Expr::Mod(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            if b == 0 {
                return Err(EvalError::DivisionByZero);
            }
            a.checked_rem(b).ok_or(EvalError::Overflow)
        }
        Expr::Neg(a) => {
            let a = eval_expr(a, vars)?;
            a.checked_neg().ok_or(EvalError::Overflow)
        }
        Expr::Pow(a, b) => {
            let a = eval_expr(a, vars)?;
            let b = eval_expr(b, vars)?;
            pow(a, b)
        }
    }
}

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

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        if let Some((_, pos)) = parser.tokens.get(parser.pos) {
            return Err(EvalError::UnexpectedToken(*pos));
        }
    }
    eval_expr(&expr, vars)
}
```