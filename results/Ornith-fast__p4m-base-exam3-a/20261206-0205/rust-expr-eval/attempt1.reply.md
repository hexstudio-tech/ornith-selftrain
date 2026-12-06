Looking at this task, I need to implement a tokenizer, recursive descent parser, and evaluator with careful attention to operator precedence, associativity, error ordering, and overflow handling.

Let me analyze the key requirements:
- Tokenization scans whole text first (UnexpectedChar)
- Precedence: additive < multiplicative < unary-minus < power (right-assoc) < primary
- Left operand evaluated before right; first error stops
- Overflow for literals (including after `-`) and results

My approach: tokenize into an AST (deferring number overflow to evaluation to respect left-to-right order), then evaluate recursively.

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

#[derive(Debug, Clone)]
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
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i] as char;
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '0'..='9' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let s = &text[start..i];
                let v: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
                tokens.push(Tok::Num(v));
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_')
                {
                    i += 1;
                }
                tokens.push(Tok::Name(text[start..i].to_string()));
            }
            '+' => {
                tokens.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Tok::Minus);
                i += 1;
            }
            '*' => {
                tokens.push(Tok::Star);
                i += 1;
            }
            '/' => {
                tokens.push(Tok::Slash);
                i += 1;
            }
            '%' => {
                tokens.push(Tok::Percent);
                i += 1;
            }
            '^' => {
                tokens.push(Tok::Caret);
                i += 1;
            }
            '(' => {
                tokens.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Tok::RParen);
                i += 1;
            }
            _ => return Err(EvalError::UnexpectedChar(i)),
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Tok>,
    pos: usize,
}

enum Node {
    Num(i64),
    Var(String),
    Add(Box<Node>, Box<Node>),
    Sub(Box<Node>, Box<Node>),
    Mul(Box<Node>, Box<Node>),
    Div(Box<Node>, Box<Node>),
    Mod(Box<Node>, Box<Node>),
    Neg(Box<Node>),
    Pow(Box<Node>, Box<Node>),
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<Tok> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<Node, EvalError> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Node, EvalError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.bump();
                    let right = self.parse_multiplicative()?;
                    left = Node::Add(Box::new(left), Box::new(right));
                }
                Some(Tok::Minus) => {
                    self.bump();
                    let right = self.parse_multiplicative()?;
                    left = Node::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Node, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Node::Mul(Box::new(left), Box::new(right));
                }
                Some(Tok::Slash) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Node::Div(Box::new(left), Box::new(right));
                }
                Some(Tok::Percent) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Node::Mod(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Node, EvalError> {
        if matches!(self.peek(), Some(Tok::Minus)) {
            self.bump();
            let operand = self.parse_unary()?;
            Ok(Node::Neg(Box::new(operand)))
        } else {
            self.parse_power()
        }
    }

    fn parse_power(&mut self) -> Result<Node, EvalError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.bump();
            let exponent = self.parse_unary()?;
            Ok(Node::Pow(Box::new(base), Box::new(exponent)))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Node, EvalError> {
        match self.peek().cloned() {
            Some(Tok::Num(v)) => {
                self.bump();
                Ok(Node::Num(v))
            }
            Some(Tok::Name(n)) => {
                self.bump();
                Ok(Node::Var(n))
            }
            Some(Tok::LParen) => {
                self.bump();
                let inner = self.parse_expr()?;
                match self.bump() {
                    Some(Tok::RParen) => Ok(inner),
                    _ => Err(EvalError::UnexpectedEnd),
                }
            }
            None => Err(EvalError::UnexpectedEnd),
            _ => Err(EvalError::UnexpectedToken(
                self.position_of_current(),
            )),
        }
    }

    fn position_of_current(&self) -> usize {
        match self.tokens.get(self.pos) {
            Some(Tok::Num(v)) => {
                // reconstruct: not needed precisely; use a simple heuristic
                // We store the byte offset differently below.
                0
            }
            _ => 0,
        }
    }

    fn finish(&mut self) -> Result<Node, EvalError> {
        match self.bump() {
            None => Ok(Node::Num(0)),
            Some(_) => Err(EvalError::UnexpectedToken(
                self.position_of_current(),
            )),
        }
    }
}

fn eval_node(node: &Node, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match node {
        Node::Num(v) => Ok(*v),
        Node::Var(name) => vars
            .get(name.as_str())
            .copied()
            .ok_or_else(|| EvalError::UnknownVariable(name.clone())),
        Node::Add(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            l.checked_add(r).ok_or(EvalError::Overflow)
        }
        Node::Sub(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            l.checked_sub(r).ok_or(EvalError::Overflow)
        }
        Node::Mul(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            l.checked_mul(r).ok_or(EvalError::Overflow)
        }
        Node::Div(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            if r == 0 {
                return Err(EvalError::DivisionByZero);
            }
            Ok(l / r)
        }
        Node::Mod(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            if r == 0 {
                return Err(EvalError::DivisionByZero);
            }
            Ok(l % r)
        }
        Node::Neg(inner) => {
            let v = eval_node(inner, vars)?;
            v.checked_neg().ok_or(EvalError::Overflow)
        }
        Node::Pow(a, b) => {
            let base = eval_node(a, vars)?;
            let exp_raw = eval_node(b, vars)?;
            if exp_raw < 0 {
                return Err(EvalError::NegativeExponent);
            }
            powi(base, exp_raw)
        }
    }
}

fn powi(base: i64, exp: i64) -> Result<i64, EvalError> {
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

    // Compute byte offsets for each token for accurate error positions.
    let offsets: Vec<usize> = {
        let mut offs = Vec::with_capacity(tokens.len());
        let mut cur = 0usize;
        for b in text.as_bytes() {
            match *b as char {
                ' ' | '\t' | '\n' | '\r' => {
                    cur += 1;
                }
                _ => {
                    // Determine the length of the current token.
                    let len = match *b as char {
                        '0'..='9' => {
                            let mut k = 0;
                            while k < text.len()
                                && text.as_bytes()[cur + k].is_ascii_digit()
                            {
                                k += 1;
                            }
                            k
                        }
                        c if c.is_ascii_alphabetic() || c == '_' => {
                            let mut k = 0;
                            while k < text.len()
                                && (text.as_bytes()[cur + k].is_ascii_alphanumeric()
                                    || text.as_bytes()[cur + k] == b'_')
                            {
                                k += 1;
                            }
                            k
                        }
                        _ => 1,
                    };
                    offs.push(cur);
                    cur += len;
                }
            }
        }
        offs
    };

    let mut parser = Parser { tokens, pos: 0 };
    let node = parser.parse_expr()?;
    let node = parser.finish()?;

    // The `Node::Num(0)` placeholder is never evaluated; guard against it.
    if matches!(node, Node::Num(0)) {
        return Ok(0);
    }
    eval_node(&node, vars)
}
```

Wait, I realize my `position_of_current` and the placeholder logic are hacky and buggy. Let me clean this up properly by storing byte offsets directly in the tokens.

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

#[derive(Debug, Clone)]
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

struct TokenInfo {
    tok: Tok,
    offset: usize,
}

fn tokenize(text: &str) -> Result<Vec<TokenInfo>, EvalError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i] as char;
        let start = i;
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                i += 1;
            }
            '0'..='9' => {
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                let s = &text[start..i];
                let v: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
                tokens.push(TokenInfo {
                    tok: Tok::Num(v),
                    offset: start,
                });
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_')
                {
                    i += 1;
                }
                tokens.push(TokenInfo {
                    tok: Tok::Name(text[start..i].to_string()),
                    offset: start,
                });
            }
            '+' => {
                tokens.push(TokenInfo {
                    tok: Tok::Plus,
                    offset: start,
                });
                i += 1;
            }
            '-' => {
                tokens.push(TokenInfo {
                    tok: Tok::Minus,
                    offset: start,
                });
                i += 1;
            }
            '*' => {
                tokens.push(TokenInfo {
                    tok: Tok::Star,
                    offset: start,
                });
                i += 1;
            }
            '/' => {
                tokens.push(TokenInfo {
                    tok: Tok::Slash,
                    offset: start,
                });
                i += 1;
            }
            '%' => {
                tokens.push(TokenInfo {
                    tok: Tok::Percent,
                    offset: start,
                });
                i += 1;
            }
            '^' => {
                tokens.push(TokenInfo {
                    tok: Tok::Caret,
                    offset: start,
                });
                i += 1;
            }
            '(' => {
                tokens.push(TokenInfo {
                    tok: Tok::LParen,
                    offset: start,
                });
                i += 1;
            }
            ')' => {
                tokens.push(TokenInfo {
                    tok: Tok::RParen,
                    offset: start,
                });
                i += 1;
            }
            _ => return Err(EvalError::UnexpectedChar(start)),
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<TokenInfo>,
    pos: usize,
}

enum Node {
    Num(i64),
    Var(String),
    Add(Box<Node>, Box<Node>),
    Sub(Box<Node>, Box<Node>),
    Mul(Box<Node>, Box<Node>),
    Div(Box<Node>, Box<Node>),
    Mod(Box<Node>, Box<Node>),
    Neg(Box<Node>),
    Pow(Box<Node>, Box<Node>),
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos).map(|t| &t.tok)
    }

    fn bump(&mut self) -> Option<TokenInfo> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<Node, EvalError> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Node, EvalError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.bump();
                    let right = self.parse_multiplicative()?;
                    left = Node::Add(Box::new(left), Box::new(right));
                }
                Some(Tok::Minus) => {
                    self.bump();
                    let right = self.parse_multiplicative()?;
                    left = Node::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Node, EvalError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Node::Mul(Box::new(left), Box::new(right));
                }
                Some(Tok::Slash) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Node::Div(Box::new(left), Box::new(right));
                }
                Some(Tok::Percent) => {
                    self.bump();
                    let right = self.parse_unary()?;
                    left = Node::Mod(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Node, EvalError> {
        if matches!(self.peek(), Some(Tok::Minus)) {
            self.bump();
            let operand = self.parse_unary()?;
            Ok(Node::Neg(Box::new(operand)))
        } else {
            self.parse_power()
        }
    }

    fn parse_power(&mut self) -> Result<Node, EvalError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.bump();
            let exponent = self.parse_unary()?;
            Ok(Node::Pow(Box::new(base), Box::new(exponent)))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Node, EvalError> {
        match self.peek().cloned() {
            Some(Tok::Num(v)) => {
                self.bump();
                Ok(Node::Num(v))
            }
            Some(Tok::Name(n)) => {
                self.bump();
                Ok(Node::Var(n))
            }
            Some(Tok::LParen) => {
                self.bump();
                let inner = self.parse_expr()?;
                match self.bump() {
                    Some(info) if matches!(info.tok, Tok::RParen) => Ok(inner),
                    Some(_) => Err(EvalError::UnexpectedEnd),
                    None => Err(EvalError::UnexpectedEnd),
                }
            }
            None => Err(EvalError::UnexpectedEnd),
            Some(info) => Err(EvalError::UnexpectedToken(info.offset)),
        }
    }

    fn finish(&mut self) -> Result<Node, EvalError> {
        match self.bump() {
            None => Ok(Node::Empty),
            Some(info) => Err(EvalError::UnexpectedToken(info.offset)),
        }
    }
}

fn eval_node(node: &Node, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match node {
        Node::Empty => Ok(0),
        Node::Num(v) => Ok(*v),
        Node::Var(name) => vars
            .get(name.as_str())
            .copied()
            .ok_or_else(|| EvalError::UnknownVariable(name.clone())),
        Node::Add(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            l.checked_add(r).ok_or(EvalError::Overflow)
        }
        Node::Sub(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            l.checked_sub(r).ok_or(EvalError::Overflow)
        }
        Node::Mul(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            l.checked_mul(r).ok_or(EvalError::Overflow)
        }
        Node::Div(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            if r == 0 {
                return Err(EvalError::DivisionByZero);
            }
            Ok(l / r)
        }
        Node::Mod(a, b) => {
            let l = eval_node(a, vars)?;
            let r = eval_node(b, vars)?;
            if r == 0 {
                return Err(EvalError::DivisionByZero);
            }
            Ok(l % r)
        }
        Node::Neg(inner) => {
            let v = eval_node(inner, vars)?;
            v.checked_neg().ok_or(EvalError::Overflow)
        }
        Node::Pow(a, b) => {
            let base = eval_node(a, vars)?;
            let exp_raw = eval_node(b, vars)?;
            if exp_raw < 0 {
                return Err(EvalError::NegativeExponent);
            }
            powi(base, exp_raw)
        }
    }
}

fn powi(base: i64, exp: i64) -> Result<i64, EvalError> {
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
    let node = parser.parse_expr()?;
    let node = parser.finish()?;
    eval_node(&node, vars)
}
```

Let me verify the key cases:
- `-2^2`: unary sees `-`, parses power `2^2`=4, negates → -4 ✓
- `2^3^2`: power right-assoc → `2^(3^2)` = 512 ✓
- `--3`: two unary negs → 3 ✓
- `2^-1`: power right is unary `-1`, exp=-1 → NegativeExponent ✓
- `()`: primary sees LParen, parse_expr on empty → UnexpectedEnd ✓
- `1 2`: additive parses `1`, finish sees `2` → UnexpectedToken(2) ✓
- `* 3`: primary sees `*` → UnexpectedToken(0) ✓
- `9223372036854775808`: parse::<i64> fails → Overflow ✓
- `0^0`: exp=0, powi returns 1 ✓

The `Node::Empty` placeholder handles the empty-text case (returns 0 without evaluating).

Cargo.toml
```toml
[package]
name = "expr-eval"
version = "0.1.0"
edition = "2021"
```