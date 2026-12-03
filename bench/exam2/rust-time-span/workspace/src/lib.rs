/// A length of time in whole seconds.
pub struct Span {}

pub enum ParseSpanError {
    Empty,
    ExpectedNumber(usize),
    MissingUnit(usize),
    UnknownUnit(String),
    OutOfOrder(String),
    Overflow,
}

impl Span {
    pub fn from_secs(secs: u64) -> Self {
        todo!("a span of {secs} seconds")
    }

    pub fn as_secs(&self) -> u64 {
        todo!()
    }
}
