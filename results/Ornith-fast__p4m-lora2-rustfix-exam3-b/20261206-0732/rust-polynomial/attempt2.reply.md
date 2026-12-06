src/lib.rs
```rust
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Poly {
    fn from_coeffs(mut coeffs: Vec<i64>) -> Self {
        while coeffs.last().copied().unwrap_or(0) == 0 {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn new(coefficients: &[i64]) -> Self {
        Poly::from_coeffs(coefficients.to_vec())
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0i64; exponent as usize + 1];
        coeffs[exponent as usize] = coefficient;
        Poly::from_coeffs(coeffs)
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.last().map(|_| (self.coeffs.len() - 1) as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        self.coeffs.iter().rev().fold(0i64, |acc, &c| acc * x + c)
    }

    pub fn derivative(&self) -> Poly {
        let coeffs: Vec<i64> = self
            .coeffs
            .iter()
            .skip(1)
            .enumerate()
            .map(|(i, &c)| (i as i64 + 1) * c)
            .collect();
        Poly::from_coeffs(coeffs)
    }
}

fn add_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len)
        .map(|i| a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0))
        .collect()
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len)
        .map(|i| a.get(i).copied().unwrap_or(0) - b.get(i).copied().unwrap_or(0))
        .collect()
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut result = vec![0i64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            result[i + j] += ai * bj;
        }
    }
    result
}

impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<&Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<&Poly> for Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<Poly> for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<&Poly> for Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<Poly> for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| -c).collect())
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| -c).collect())
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| c * rhs).collect())
    }
}

impl Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| c * rhs).collect())
    }
}

impl Sum<Poly> for Poly {
    fn sum<I>(iter: I) -> Poly
    where
        I: Iterator<Item = Poly>,
    {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl<'a> Sum<&'a Poly> for Poly {
    fn sum<I>(iter: I) -> Poly
    where
        I: Iterator<Item = &'a Poly>,
    {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }

        let terms: Vec<(i64, u32)> = self
            .coeffs
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c != 0)
            .map(|(i, &c)| (c, i as u32))
            .collect();

        let mut first = true;
        for &(c, n) in terms.iter().rev() {
            let abs_c = c.abs();
            if first {
                if c < 0 {
                    write!(f, "-")?;
                }
                write_term(f, abs_c, n)?;
                first = false;
            } else {
                if c < 0 {
                    write!(f, " - ")?;
                } else {
                    write!(f, " + ")?;
                }
                write_term(f, abs_c, n)?;
            }
        }
        Ok(())
    }
}

fn write_term(f: &mut fmt::Formatter<'_>, abs_c: i64, n: u32) -> fmt::Result {
    if n == 0 {
        write!(f, "{}", abs_c)
    } else {
        if abs_c != 1 {
            write!(f, "{}", abs_c)?;
        }
        if n == 1 {
            write!(f, "x")
        } else {
            write!(f, "x^{}", n)
        }
    }
}
```