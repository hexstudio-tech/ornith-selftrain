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
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EvalError::UnexpectedChar(p) => write!(f, "unexpected character at {p}"),
            EvalError::UnexpectedEnd => write!(f, "unexpected end"),
            EvalError::UnexpectedToken(p) => write!(f, "unexpected token at {p}"),
            EvalError::UnknownVariable(n) => write!(f, "unknown variable: {n}"),
            EvalError::DivisionByZero => write!(f, "division by zero"),
            EvalError::NegativeExponent => write!(f, "negative exponent"),
            EvalError::Overflow => write!(f, "overflow"),
        }
    }
}

impl std::error::Error for EvalError {}

use EvalError::*;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(Option<i64>), // None: does not fit
    Name(String),
    Op(char),
}

enum Expr {
    Num(Option<i64>),
    Var(String),
    Neg(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
}

fn tokens(text: &str) -> Result<Vec<(usize, Tok)>, EvalError> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let start = i;
        if c == b' ' {
            i += 1;
            continue;
        } else if c.is_ascii_digit() {
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push((start, Tok::Num(text[start..i].parse().ok())));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push((start, Tok::Name(text[start..i].to_string())));
        } else if b"+-*/%^()".contains(&c) {
            i += 1;
            out.push((start, Tok::Op(c as char)));
        } else {
            return Err(UnexpectedChar(start));
        }
    }
    Ok(out)
}

struct Parser {
    toks: Vec<(usize, Tok)>,
    pos: usize,
}

impl Parser {
    fn peek_op(&self) -> Option<char> {
        match self.toks.get(self.pos) {
            Some((_, Tok::Op(c))) => Some(*c),
            _ => None,
        }
    }

    fn binary(&mut self, ops: &str, next: fn(&mut Parser) -> Result<Expr, EvalError>) -> Result<Expr, EvalError> {
        let mut left = next(self)?;
        while let Some(c) = self.peek_op().filter(|c| ops.contains(*c)) {
            self.pos += 1;
            left = Expr::Bin(c, Box::new(left), Box::new(next(self)?));
        }
        Ok(left)
    }

    fn sum(&mut self) -> Result<Expr, EvalError> {
        self.binary("+-", Parser::product)
    }

    fn product(&mut self) -> Result<Expr, EvalError> {
        self.binary("*/%", Parser::unary)
    }

    fn unary(&mut self) -> Result<Expr, EvalError> {
        if self.peek_op() == Some('-') {
            self.pos += 1;
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        let base = self.atom()?;
        if self.peek_op() == Some('^') {
            self.pos += 1;
            return Ok(Expr::Bin('^', Box::new(base), Box::new(self.unary()?)));
        }
        Ok(base)
    }

    fn atom(&mut self) -> Result<Expr, EvalError> {
        let (p, t) = self.toks.get(self.pos).cloned().ok_or(UnexpectedEnd)?;
        self.pos += 1;
        match t {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Name(n) => Ok(Expr::Var(n)),
            Tok::Op('(') => {
                let e = self.sum()?;
                match self.toks.get(self.pos) {
                    Some((_, Tok::Op(')'))) => {
                        self.pos += 1;
                        Ok(e)
                    }
                    Some((p, _)) => Err(UnexpectedToken(*p)),
                    None => Err(UnexpectedEnd),
                }
            }
            _ => Err(UnexpectedToken(p)),
        }
    }
}

fn run(e: &Expr, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    match e {
        Expr::Num(n) => n.ok_or(Overflow),
        Expr::Var(n) => vars.get(n.as_str()).copied().ok_or_else(|| UnknownVariable(n.clone())),
        Expr::Neg(x) => run(x, vars)?.checked_neg().ok_or(Overflow),
        Expr::Bin(op, l, r) => {
            let (a, b) = (run(l, vars)?, run(r, vars)?);
            match op {
                '+' => a.checked_add(b).ok_or(Overflow),
                '-' => a.checked_sub(b).ok_or(Overflow),
                '*' => a.checked_mul(b).ok_or(Overflow),
                '/' | '%' if b == 0 => Err(DivisionByZero),
                '/' => a.checked_div(b).ok_or(Overflow),
                '%' => a.checked_rem(b).ok_or(Overflow),
                _ if b < 0 => Err(NegativeExponent),
                _ => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)).ok_or(Overflow),
            }
        }
    }
}

pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    let mut p = Parser { toks: tokens(text)?, pos: 0 };
    let e = p.sum()?;
    if let Some((pos, _)) = p.toks.get(p.pos) {
        return Err(UnexpectedToken(*pos));
    }
    run(&e, vars)
}
