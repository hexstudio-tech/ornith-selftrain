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

pub struct Lexer<'a> {
    src: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        todo!("{src}")
    }
}

pub fn tokenize(src: &str) -> Result<Vec<Spanned<'_>>, LexError> {
    todo!("{src}")
}
