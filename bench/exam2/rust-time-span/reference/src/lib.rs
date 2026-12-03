use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul};
use std::str::FromStr;

/// A length of time in whole seconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    secs: u64,
}

const UNITS: [(&str, u64); 5] = [("w", 604_800), ("d", 86_400), ("h", 3_600), ("m", 60), ("s", 1)];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseSpanError {
    Empty,
    ExpectedNumber(usize),
    MissingUnit(usize),
    UnknownUnit(String),
    OutOfOrder(String),
    Overflow,
}

impl fmt::Display for ParseSpanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty span"),
            Self::ExpectedNumber(at) => write!(f, "expected a number at {at}"),
            Self::MissingUnit(at) => write!(f, "missing unit at {at}"),
            Self::UnknownUnit(unit) => write!(f, "unknown unit: {unit}"),
            Self::OutOfOrder(unit) => write!(f, "unit out of order: {unit}"),
            Self::Overflow => write!(f, "span too long"),
        }
    }
}

impl std::error::Error for ParseSpanError {}

impl Span {
    pub fn from_secs(secs: u64) -> Self {
        Span { secs }
    }

    pub fn as_secs(&self) -> u64 {
        self.secs
    }
}

impl FromStr for Span {
    type Err = ParseSpanError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() {
            return Err(ParseSpanError::Empty);
        }
        let run = |from: usize, ok: fn(&u8) -> bool| from + text.as_bytes()[from..].iter().take_while(|b| ok(b)).count();
        let (mut at, mut next_unit, mut secs) = (0, 0, 0u64);
        while at < text.len() {
            let unit_at = run(at, u8::is_ascii_digit);
            if unit_at == at {
                return Err(ParseSpanError::ExpectedNumber(at));
            }
            let end = run(unit_at, u8::is_ascii_alphabetic);
            if end == unit_at {
                return Err(ParseSpanError::MissingUnit(unit_at));
            }
            let unit = &text[unit_at..end];
            let index = UNITS
                .iter()
                .position(|(name, _)| *name == unit)
                .ok_or_else(|| ParseSpanError::UnknownUnit(unit.to_string()))?;
            if index < next_unit {
                return Err(ParseSpanError::OutOfOrder(unit.to_string()));
            }
            secs = text[at..unit_at]
                .parse::<u64>()
                .ok()
                .and_then(|n| n.checked_mul(UNITS[index].1))
                .and_then(|n| n.checked_add(secs))
                .ok_or(ParseSpanError::Overflow)?;
            next_unit = index + 1;
            at = end;
        }
        Ok(Span { secs })
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.secs == 0 {
            return write!(f, "0s");
        }
        let mut rest = self.secs;
        for (name, size) in UNITS {
            if rest >= size {
                write!(f, "{}{name}", rest / size)?;
                rest %= size;
            }
        }
        Ok(())
    }
}

impl Add for Span {
    type Output = Span;
    fn add(self, other: Span) -> Span {
        Span { secs: self.secs + other.secs }
    }
}

impl AddAssign for Span {
    fn add_assign(&mut self, other: Span) {
        *self = *self + other;
    }
}

impl Mul<u64> for Span {
    type Output = Span;
    fn mul(self, times: u64) -> Span {
        Span { secs: self.secs * times }
    }
}

impl Sum for Span {
    fn sum<I: Iterator<Item = Span>>(iter: I) -> Span {
        iter.fold(Span::default(), Add::add)
    }
}

impl<'a> Sum<&'a Span> for Span {
    fn sum<I: Iterator<Item = &'a Span>>(iter: I) -> Span {
        iter.copied().sum()
    }
}
