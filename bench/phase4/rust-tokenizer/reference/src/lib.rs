#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kw {
    Let,
    Fn,
    If,
    Else,
    Return,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok<'a> {
    Ident(&'a str),
    Keyword(Kw),
    Int(i64),
    Str(String),
    Op(&'a str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned<'a> {
    pub tok: Tok<'a>,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexError {
    Unexpected { ch: char, line: usize, col: usize },
    UnterminatedString { line: usize, col: usize },
    BadEscape { line: usize, col: usize },
    IntOverflow { line: usize, col: usize },
    BadNumber { line: usize, col: usize },
}

const OPS: [&str; 23] = [
    "==", "!=", "<=", ">=", "->", "&&", "||", "+", "-", "*", "/", "%", "=", "<", ">", "!", "(", ")", "{", "}", ",", ";", "|",
];

pub struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    line: usize,
    col: usize,
    done: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Lexer { src, pos: 0, line: 1, col: 1, done: false }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn skip(&mut self) {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\n' | '\r') => {
                    self.bump();
                }
                Some('/') if self.src[self.pos..].starts_with("//") => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                _ => return,
            }
        }
    }

    fn token(&mut self, c: char, line: usize, col: usize) -> Result<Tok<'a>, LexError> {
        let start = self.pos;
        if c.is_ascii_alphabetic() || c == '_' {
            while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                self.bump();
            }
            let w = &self.src[start..self.pos];
            return Ok(match w {
                "let" => Tok::Keyword(Kw::Let),
                "fn" => Tok::Keyword(Kw::Fn),
                "if" => Tok::Keyword(Kw::If),
                "else" => Tok::Keyword(Kw::Else),
                "return" => Tok::Keyword(Kw::Return),
                _ => Tok::Ident(w),
            });
        }
        if c.is_ascii_digit() {
            let mut v: Option<i64> = Some(0);
            loop {
                match self.peek() {
                    Some(d) if d.is_ascii_digit() => {
                        self.bump();
                        v = v.and_then(|v| v.checked_mul(10)?.checked_add(d as i64 - '0' as i64));
                    }
                    Some('_') if self.src[self.pos + 1..].starts_with(|d: char| d.is_ascii_digit()) => {
                        self.bump();
                    }
                    Some(x) if x.is_ascii_alphabetic() || x == '_' => return Err(LexError::BadNumber { line, col }),
                    _ => break,
                }
            }
            return v.map(Tok::Int).ok_or(LexError::IntOverflow { line, col });
        }
        if c == '"' {
            self.bump();
            let mut s = String::new();
            loop {
                match self.bump() {
                    None | Some('\n') => return Err(LexError::UnterminatedString { line, col }),
                    Some('"') => return Ok(Tok::Str(s)),
                    Some('\\') => {
                        let (el, ec) = (self.line, self.col - 1);
                        match self.bump() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('\\') => s.push('\\'),
                            Some('"') => s.push('"'),
                            None => return Err(LexError::UnterminatedString { line, col }),
                            Some(_) => return Err(LexError::BadEscape { line: el, col: ec }),
                        }
                    }
                    Some(ch) => s.push(ch),
                }
            }
        }
        let rest = &self.src[self.pos..];
        if let Some(op) = OPS.iter().filter(|o| **o != "|").find(|o| rest.starts_with(**o)) {
            for _ in 0..op.len() {
                self.bump();
            }
            return Ok(Tok::Op(&self.src[start..self.pos]));
        }
        Err(LexError::Unexpected { ch: c, line, col })
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Spanned<'a>, LexError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        self.skip();
        let c = self.peek()?;
        let (line, col) = (self.line, self.col);
        let r = self.token(c, line, col).map(|tok| Spanned { tok, line, col });
        self.done = r.is_err();
        Some(r)
    }
}

pub fn tokenize(src: &str) -> Result<Vec<Spanned<'_>>, LexError> {
    Lexer::new(src).collect()
}
