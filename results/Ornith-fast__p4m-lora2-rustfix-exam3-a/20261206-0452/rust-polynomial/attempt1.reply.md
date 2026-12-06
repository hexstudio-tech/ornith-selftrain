I'll implement the `Poly` struct by storing coefficients in a `Vec<i64>` (index = exponent), normalizing trailing zeros so equality works regardless of construction.

src/lib.rs
```rust
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub, Zero};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly {
    coeffs: Vec<i64>,
}

fn normalize(coeffs: &mut Vec<i64>) {
    while let Some(&0) = coeffs.last() {
        coeffs.pop();
    }
}

fn add_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x.wrapping_add(y));
    }
    coeffs
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x.wrapping_sub(y));
    }
    coeffs
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let len = a.len() + b.len() - 1;
    let mut coeffs = vec![0i64; len];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 {
            continue;
        }
        for (j, &bj) in b.iter().enumerate() {
            coeffs[i + j] = coeffs[i + j].wrapping_add(ai.wrapping_mul(bj));
        }
    }
    coeffs
}

fn scale_coeffs(a: &[i64], k: i64) -> Vec<i64> {
    a.iter().map(|&c| c.wrapping_mul(k)).collect()
}

fn neg_coeffs(a: &[i64]) -> Vec<i64> {
    a.iter().map(|&c| c.wrapping_neg()).collect()
}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs = coefficients.to_vec();
        normalize(&mut coeffs);
        Poly { coeffs }
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0i64; (exponent as usize) + 1];
        coeffs[exponent as usize] = coefficient;
        normalize(&mut coeffs);
        Poly { coeffs }
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.len().checked_sub(1).map(|n| n as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        self.coeffs
            .iter()
            .rev()
            .fold(0i64, |acc, &c| acc.wrapping_mul(x).wrapping_add(c))
    }

    pub fn derivative(&self) -> Poly {
        let mut coeffs = Vec::with_capacity(self.coeffs.len().saturating_sub(1));
        for (i, &c) in self.coeffs.iter().enumerate() {
            if i > 0 {
                coeffs.push(c.wrapping_mul(i as i64));
            }
        }
        Poly::new(&coeffs)
    }
}

impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly {
            coeffs: add_coeffs(&self.coeffs, &rhs.coeffs),
        }
    }
}

impl Add for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly {
            coeffs: add_coeffs(&self.coeffs, &rhs.coeffs),
        }
    }
}

impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly {
            coeffs: sub_coeffs(&self.coeffs, &rhs.coeffs),
        }
    }
}

impl Sub for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly {
            coeffs: sub_coeffs(&self.coeffs, &rhs.coeffs),
        }
    }
}

impl Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly {
            coeffs: mul_coeffs(&self.coeffs, &rhs.coeffs),
        }
    }
}

impl Mul for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly {
            coeffs: mul_coeffs(&self.coeffs, &rhs.coeffs),
        }
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly {
            coeffs: scale_coeffs(&self.coeffs, k),
        }
    }
}

impl Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly {
            coeffs: scale_coeffs(&self.coeffs, k),
        }
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly {
            coeffs: neg_coeffs(&self.coeffs),
        }
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly {
            coeffs: neg_coeffs(&self.coeffs),
        }
    }
}

impl Zero for Poly {
    fn zero() -> Self {
        Poly::default()
    }
    fn is_zero(&self) -> bool {
        self.coeffs.is_empty()
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }
        let mut result = String::new();
        let mut first = true;
        for n in (0..self.coeffs.len()).rev() {
            let c = self.coeffs[n];
            if c == 0 {
                continue;
            }
            let m = c.unsigned_abs();
            let mut t = String::new();
            if n == 0 {
                t.push_str(&m.to_string());
            } else {
                if m != 1 {
                    t.push_str(&m.to_string());
                }
                if n == 1 {
                    t.push_str("x");
                } else {
                    t.push_str(&format!("x^{}", n));
                }
            }
            if first {
                if c < 0 {
                    result.push('-');
                }
                result.push_str(&t);
                first = false;
            } else {
                if c < 0 {
                    result.push_str(" - ");
                } else {
                    result.push_str(" + ");
                }
                result.push_str(&t);
            }
        }
        write!(f, "{}", result)
    }
}
```