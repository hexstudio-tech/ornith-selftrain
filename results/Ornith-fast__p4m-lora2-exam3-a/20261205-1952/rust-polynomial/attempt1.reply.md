Looking at this task, I need to implement a polynomial type with coefficient storage, arithmetic operators, and custom formatting.

Let me carefully work through the Display rules using the examples, then implement everything.

src/lib.rs
```rust
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly {
    coeffs: Vec<i64>,
}

fn add_poly(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x + y);
    }
    coeffs
}

fn sub_poly(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x - y);
    }
    coeffs
}

fn mul_poly(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut coeffs = vec![0i64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            coeffs[i + j] += x * y;
        }
    }
    coeffs
}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs = coefficients.to_vec();
        while matches!(coeffs.last(), Some(0)) {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0i64; exponent as usize + 1];
        coeffs[exponent as usize] = coefficient;
        Poly::new(&coeffs)
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs
            .iter()
            .enumerate()
            .rev()
            .find(|(_, &c)| c != 0)
            .map(|(i, _)| i as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        let mut result = 0i64;
        for &c in self.coeffs.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut coeffs = Vec::new();
        for (i, &c) in self.coeffs.iter().enumerate() {
            if i > 0 {
                coeffs.push(c * (i as i64));
            }
        }
        Poly::new(&coeffs)
    }
}

impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::new(&add_poly(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::new(&add_poly(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::new(&sub_poly(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::new(&sub_poly(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::new(&mul_poly(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::new(&mul_poly(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|&c| c * rhs).collect::<Vec<_>>())
    }
}

impl Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|&c| c * rhs).collect::<Vec<_>>())
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::new(&self.coeffs.iter().map(|&c| -c).collect::<Vec<_>>())
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::new(&self.coeffs.iter().map(|&c| -c).collect::<Vec<_>>())
    }
}

impl Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |acc, p| acc + p)
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }
        let mut first = true;
        for i in (0..self.coeffs.len()).rev() {
            let c = self.coeffs[i];
            if c == 0 {
                continue;
            }
            let mag = term_magnitude(c, i as u32);
            if first {
                if c < 0 {
                    write!(f, "-{}", mag)?;
                } else {
                    write!(f, "{}", mag)?;
                }
            } else if c < 0 {
                write!(f, " - {}", mag)?;
            } else {
                write!(f, " + {}", mag)?;
            }
            first = false;
        }
        Ok(())
    }
}

fn term_magnitude(c: i64, n: u32) -> String {
    let abs = c.unsigned_abs();
    if n == 0 {
        format!("{}", abs)
    } else if abs == 1 {
        var_part(n)
    } else {
        format!("{}{}", abs, var_part(n))
    }
}

fn var_part(n: u32) -> String {
    if n == 1 {
        "x".to_string()
    } else {
        format!("x^{}", n)
    }
}
```