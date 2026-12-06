Looking at this task, I need to implement a polynomial type with coefficient storage, arithmetic operations, and custom formatting.

Let me implement everything in `src/lib.rs`:

src/lib.rs
```rust
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Default for Poly {
    fn default() -> Self {
        Poly { coeffs: Vec::new() }
    }
}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs: Vec<i64> = coefficients.to_vec();
        while matches!(coeffs.last(), Some(&0)) {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        if coefficient == 0 {
            return Poly::default();
        }
        let mut coeffs = vec![0i64; (exponent + 1) as usize];
        coeffs[exponent as usize] = coefficient;
        Poly { coeffs }
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.len().checked_sub(1).map(|n| n as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        let mut result = 0i64;
        for &c in self.coeffs.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut coeffs = Vec::with_capacity(self.coeffs.len().saturating_sub(1));
        for (n, &c) in self.coeffs.iter().enumerate() {
            if n > 0 {
                coeffs.push(c * n as i64);
            }
        }
        Poly::new(&coeffs)
    }
}

fn add_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x + y);
    }
    Poly::new(&coeffs)
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x - y);
    }
    Poly::new(&coeffs)
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Poly::default();
    }
    let mut coeffs = vec![0i64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 {
            continue;
        }
        for (j, &bj) in b.iter().enumerate() {
            coeffs[i + j] += ai * bj;
        }
    }
    Poly::new(&coeffs)
}

impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        add_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        add_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        sub_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        sub_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        mul_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        mul_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly {
            coeffs: self.coeffs.iter().map(|c| -c).collect(),
        }
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly {
            coeffs: self.coeffs.iter().map(|c| -c).collect(),
        }
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|c| c * k).collect::<Vec<_>>())
    }
}

impl Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|c| c * k).collect::<Vec<_>>())
    }
}

impl Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl PartialEq for Poly {
    fn eq(&self, other: &Self) -> bool {
        let len = self.coeffs.len().max(other.coeffs.len());
        (0..len).all(|i| self.coeff(i) == other.coeff(i))
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }
        let terms: Vec<(usize, i64)> = self
            .coeffs
            .iter()
            .enumerate()
            .filter(|(_, &c)| c != 0)
            .map(|(n, &c)| (n, c))
            .collect();

        let mut result = String::new();
        for (idx, &(n, c)) in terms.iter().rev().enumerate() {
            let negative = c < 0;
            let abs_c = c.abs();
            let coeff_str = if n == 0 {
                abs_c.to_string()
            } else if abs_c == 1 {
                String::new()
            } else {
                abs_c.to_string()
            };
            let var_str = match n {
                0 => String::new(),
                1 => "x".to_string(),
                _ => format!("x^{}", n),
            };
            let term_str = format!("{}{}", coeff_str, var_str);

            if idx == 0 {
                if negative {
                    result.push('-');
                }
                result.push_str(&term_str);
            } else if negative {
                result.push_str(" - ");
                result.push_str(&term_str);
            } else {
                result.push_str(" + ");
                result.push_str(&term_str);
            }
        }
        write!(f, "{}", result)
    }
}
```