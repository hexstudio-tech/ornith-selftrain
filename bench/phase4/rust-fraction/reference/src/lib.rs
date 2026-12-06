use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};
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

impl fmt::Display for FracError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            FracError::ZeroDenominator => "zero denominator",
            FracError::Invalid => "invalid fraction",
        })
    }
}

impl std::error::Error for FracError {}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn make(num: i128, den: i128) -> Frac {
    if den == 0 {
        panic!("division by zero");
    }
    let g = gcd(num, den).max(1);
    let (mut n, mut d) = (num / g, den / g);
    if d < 0 {
        n = -n;
        d = -d;
    }
    match (i64::try_from(n), i64::try_from(d)) {
        (Ok(num), Ok(den)) => Frac { num, den },
        _ => panic!("overflow"),
    }
}

impl Frac {
    pub fn new(num: i64, den: i64) -> Result<Frac, FracError> {
        if den == 0 {
            return Err(FracError::ZeroDenominator);
        }
        Ok(make(num as i128, den as i128))
    }

    pub fn num(&self) -> i64 {
        self.num
    }

    pub fn den(&self) -> i64 {
        self.den
    }
}

impl From<i64> for Frac {
    fn from(n: i64) -> Frac {
        Frac { num: n, den: 1 }
    }
}

macro_rules! op {
    ($tr:ident, $m:ident, |$a:ident, $b:ident| $e:expr) => {
        impl $tr<&Frac> for &Frac {
            type Output = Frac;
            fn $m(self, o: &Frac) -> Frac {
                let ($a, $b) = (self, o);
                let (an, ad, bn, bd) = ($a.num as i128, $a.den as i128, $b.num as i128, $b.den as i128);
                let (n, d) = $e(an, ad, bn, bd);
                make(n, d)
            }
        }
        impl $tr for Frac {
            type Output = Frac;
            fn $m(self, o: Frac) -> Frac {
                (&self).$m(&o)
            }
        }
    };
}

op!(Add, add, |a, b| |an: i128, ad: i128, bn: i128, bd: i128| (an * bd + bn * ad, ad * bd));
op!(Sub, sub, |a, b| |an: i128, ad: i128, bn: i128, bd: i128| (an * bd - bn * ad, ad * bd));
op!(Mul, mul, |a, b| |an: i128, ad: i128, bn: i128, bd: i128| (an * bn, ad * bd));
op!(Div, div, |a, b| |an: i128, ad: i128, bn: i128, bd: i128| (an * bd, ad * bn));

impl Neg for Frac {
    type Output = Frac;
    fn neg(self) -> Frac {
        make(-(self.num as i128), self.den as i128)
    }
}

impl Neg for &Frac {
    type Output = Frac;
    fn neg(self) -> Frac {
        -*self
    }
}

impl Ord for Frac {
    fn cmp(&self, o: &Frac) -> Ordering {
        (self.num as i128 * o.den as i128).cmp(&(o.num as i128 * self.den as i128))
    }
}

impl PartialOrd for Frac {
    fn partial_cmp(&self, o: &Frac) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.den == 1 { write!(f, "{}", self.num) } else { write!(f, "{}/{}", self.num, self.den) }
    }
}

impl FromStr for Frac {
    type Err = FracError;
    fn from_str(s: &str) -> Result<Frac, FracError> {
        let int = |p: &str| p.trim().parse::<i64>().map_err(|_| FracError::Invalid);
        let parts: Vec<&str> = s.split('/').collect();
        match parts[..] {
            [n] => Ok(Frac::from(int(n)?)),
            [n, d] => Frac::new(int(n)?, int(d)?),
            _ => Err(FracError::Invalid),
        }
    }
}
