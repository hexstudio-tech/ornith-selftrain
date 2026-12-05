use std::collections::BTreeMap;
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, Mul, Neg, Sub};

/// Exponent -> coefficient, never 0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly(BTreeMap<u32, i64>);

impl Poly {
    fn from_terms(terms: impl IntoIterator<Item = (u32, i64)>) -> Self {
        let mut m = BTreeMap::new();
        for (e, c) in terms {
            *m.entry(e).or_insert(0) += c;
        }
        m.retain(|_, c| *c != 0);
        Poly(m)
    }

    pub fn new(coefficients: &[i64]) -> Self {
        Self::from_terms(coefficients.iter().enumerate().map(|(e, &c)| (e as u32, c)))
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        Self::from_terms([(exponent, coefficient)])
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.0.get(&exponent).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.0.keys().next_back().copied()
    }

    pub fn eval(&self, x: i64) -> i64 {
        self.0.iter().map(|(&e, &c)| c * x.pow(e)).sum()
    }

    pub fn derivative(&self) -> Poly {
        Self::from_terms(self.0.iter().filter(|(&e, _)| e > 0).map(|(&e, &c)| (e - 1, c * e as i64)))
    }
}

impl Add for &Poly {
    type Output = Poly;
    fn add(self, o: &Poly) -> Poly {
        Poly::from_terms(self.0.iter().chain(o.0.iter()).map(|(&e, &c)| (e, c)))
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::from_terms(self.0.iter().map(|(&e, &c)| (e, -c)))
    }
}

impl Sub for &Poly {
    type Output = Poly;
    fn sub(self, o: &Poly) -> Poly {
        self + &-o
    }
}

impl Mul for &Poly {
    type Output = Poly;
    fn mul(self, o: &Poly) -> Poly {
        Poly::from_terms(self.0.iter().flat_map(|(&e1, &c1)| o.0.iter().map(move |(&e2, &c2)| (e1 + e2, c1 * c2))))
    }
}

macro_rules! owned {
    ($($t:ident $f:ident),*) => {$(
        impl $t for Poly {
            type Output = Poly;
            fn $f(self, o: Poly) -> Poly { (&self).$f(&o) }
        }
    )*};
}
owned!(Add add, Sub sub, Mul mul);

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        -&self
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly::from_terms(self.0.into_iter().map(|(e, c)| (e, c * k)))
    }
}

impl Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.0.is_empty() {
            return write!(f, "0");
        }
        for (i, (&e, &c)) in self.0.iter().rev().enumerate() {
            let sign = match (i, c < 0) {
                (0, true) => "-",
                (0, false) => "",
                (_, true) => " - ",
                (_, false) => " + ",
            };
            let a = c.unsigned_abs();
            let num = if a == 1 && e > 0 { String::new() } else { a.to_string() };
            let var = match e {
                0 => String::new(),
                1 => "x".to_string(),
                _ => format!("x^{e}"),
            };
            write!(f, "{sign}{num}{var}")?;
        }
        Ok(())
    }
}
