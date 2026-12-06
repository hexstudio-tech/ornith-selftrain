Looking at this task, I need to implement a tokenizer, recursive descent parser, and evaluator following the specified grammar and error semantics.

Let me carefully work through the grammar precedence:
- `expr := term (('+'|'-') term)*`
- `term := unary (('*'|'/'|'%') unary)*`
- `unary := '-' unary | power`
- `power := atom ('^' unary)?`
- `atom := number | name | '(' expr ')'`

Key insight: unary `-` is *below* `^` (so `-2^2 = -4`) but *above* `* / %`.

src/lib.rs
```rust
use std::collections::HashMap;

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

#[derive(Debug, Clone, PartialEq, Eq)]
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

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<Token> {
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
                    self.bump();
                    let right = self.parse_term()?;
                    left = left.checked_add(right).ok_or(EvalError::Overflow)?;
                }
                Some(Token::Minus) => {
                    self.bump();
                    let right = self.parse_term()?;
                    left = left.checked_sub(right).ok_or(EvalError::Overflow)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<i64, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = left.checked_mul(right).ok_or(EvalError::Overflow)?;
                }
                Some(Token::Slash) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    if right == 0 {
                        return Err(EvalError::DivisionByZero);
                    }
                    left = left.checked_div(right).ok_or(EvalError::Overflow)?;
                }
                Some(Token::Percent) => {
                    self.bump();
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

    fn parse_unary(&mut self) -> Result<i64, EvalError> {
        if let Some(Token::Minus) = self.peek() {
            self.bump();
            let val = self.parse_unary()?;
            return val.checked_neg().ok_or(EvalError::Overflow);
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<i64, EvalError> {
        let base = self.parse_atom()?;
        if let Some(Token::Caret) = self.peek() {
            self.bump();
            let exp = self.parse_unary()?;
            if exp < 0 {
                return Err(EvalError::NegativeExponent);
            }
            return Self::power(base, exp);
        }
        Ok(base)
    }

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

    fn parse_atom(&mut self) -> Result<i64, EvalError> {
        match self.peek().cloned() {
            Some(Token::Number(n)) => {
                self.bump();
                Ok(n)
            }
            Some(Token::Name(name)) => {
                self.bump();
                match self.tokens.len() {
                    _ => {
                        // resolved in eval via captured vars; but we need value here
                        // We'll handle variable lookup in eval by storing names.
                        // Simpler: store name tokens and resolve later.
                        Err(EvalError::UnknownVariable(name))
                    }
                }
            }
            Some(Token::LParen) => {
                self.bump();
                let inner = self.parse_expr()?;
                match self.bump() {
                    Some(Token::RParen) => Ok(inner),
                    _ => Err(EvalError::UnexpectedToken(self.pos)),
                }
            }
            Some(Token::RParen) => Err(EvalError::UnexpectedToken(self.pos)),
            Some(_) => Err(EvalError::UnexpectedToken(self.pos)),
            None => Err(EvalError::UnexpectedEnd),
        }
    }
}

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    if tokens.is_empty() {
        return Err(EvalError::UnexpectedEnd);
    }
    // We need to resolve variables during evaluation, so parse into an AST.
    let ast = parse_ast(&tokens)?;
    eval_ast(&ast, vars)
}
```

Wait, I realize storing variables requires an AST rather than evaluating during parse (since variable lookup must happen at eval time with the correct precedence of errors). Let me rewrite cleanly with an AST.

src/lib.rs
```rust
use std::collections::HashMap;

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

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expr {
    Number(i64),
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

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<Expr, EvalError> {
        let mut left = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.bump();
                    let right = self.parse_term()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Some(Token::Minus) => {
                    self.bump();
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
            match self.peek() {
                Some(Token::Star) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Some(Token::Slash) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                Some(Token::Percent) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Expr::Rem(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, EvalError> {
        if let Some(Token::Minus) = self.peek() {
            self.bump();
            let val = self.parse_unary()?;
            return Ok(Expr::Neg(Box::new(val)));
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Expr, EvalError> {
        let base = self.parse_atom()?;
        if let Some(Token::Caret) = self.peek() {
            self.bump();
            let exp = self.parse_unary()?;
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn parse_atom(&mut self) -> Result<Expr, EvalError> {
        match self.peek().cloned() {
            Some(Token::Number(n)) => {
                self.bump();
                Ok(Expr::Number(n))
            }
            Some(Token::Name(name)) => {
                self.bump();
                Ok(Expr::Var(name))
            }
            Some(Token::LParen) => {
                self.bump();
                let inner = self.parse_expr()?;
                match self.bump() {
                    Some(Token::RParen) => Ok(inner),
                    _ => Err(EvalError::UnexpectedToken(self.pos)),
                }
            }
            _ => Err(EvalError::UnexpectedToken(self.pos)),
        }
    }
}

fn parse_ast(tokens: &[Token]) -> Result<Expr, EvalError> {
    let mut parser = Parser {
        tokens: tokens.to_vec(),
        pos: 0,
    };
    let expr = parser.parse_expr()?;
    if parser.pos != parser.tokens.len() {
        return Err(EvalError::UnexpectedToken(parser.pos));
    }
    Ok(expr)
}

fn eval_expr(expr: &Expr, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match expr {
        Expr::Number(n) => Ok(*n),
        Expr::Var(name) => match vars.get(name.as_str()) {
            Some(v) => Ok(*v),
            None => Err(EvalError::UnknownVariable(name.clone())),
        },
        Expr::Add(a, b) => {
            let l = eval_expr(a, vars)?;
            let r = eval_expr(b, vars)?;
            l.checked_add(r).ok_or(EvalError::Overflow)
        }
        Expr::Sub(a, b) => {
            let l = eval_expr(a, vars)?;
            let r = eval_expr(b, vars)?;
            l.checked_sub(r).ok_or(EvalError::Overflow)
        }
        Expr::Mul(a, b) => {
            let l = eval_expr(a, vars)?;
            let r = eval_expr(b, vars)?;
            l.checked_mul(r).ok_or(EvalError::Overflow)
        }
        Expr::Div(a, b) => {
            let l = eval_expr(a, vars)?;
            let r = eval_expr(b, vars)?;
            if r == 0 {
                return Err(EvalError::DivisionByZero);
            }
            l.checked_div(r).ok_or(EvalError::Overflow)
        }
        Expr::Rem(a, b) => {
            let l = eval_expr(a, vars)?;
            let r = eval_expr(b, vars)?;
            if r == 0 {
                return Err(EvalError::DivisionByZero);
            }
            l.checked_rem(r).ok_or(EvalError::Overflow)
        }
        Expr::Neg(a) => {
            let v = eval_expr(a, vars)?;
            v.checked_neg().ok_or(EvalError::Overflow)
        }
        Expr::Pow(a, b) => {
            let base = eval_expr(a, vars)?;
            let exp = eval_expr(b, vars)?;
            if exp < 0 {
                return Err(EvalError::NegativeExponent);
            }
            power(base, exp)
        }
    }
}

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

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let tokens = tokenize(text)?;
    if tokens.is_empty() {
        return Err(EvalError::UnexpectedEnd);
    }
    let ast = parse_ast(&tokens)?;
    eval_expr(&ast, vars)
}
```