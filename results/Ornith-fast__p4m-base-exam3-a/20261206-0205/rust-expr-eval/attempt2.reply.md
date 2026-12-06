The errors are straightforward: `TokenInfo` needs `Clone`, `Node` needs an `Empty` variant, and `eval_node` needs to handle it. Let me fix these.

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

#[derive(Debug, Clone)]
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
    Empty,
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