use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Frac {
    num: i64,
    den: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FracError {
    ZeroDenominator,
    Invalid,
}

impl Frac {
    pub fn new(num: i64, den: i64) -> Result<Frac, FracError> {
        todo!("{num}/{den}")
    }

    pub fn num(&self) -> i64 {
        todo!()
    }

    pub fn den(&self) -> i64 {
        todo!()
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!("{f:p}")
    }
}

impl FromStr for Frac {
    type Err = FracError;
    fn from_str(s: &str) -> Result<Frac, FracError> {
        todo!("{s}")
    }
}
