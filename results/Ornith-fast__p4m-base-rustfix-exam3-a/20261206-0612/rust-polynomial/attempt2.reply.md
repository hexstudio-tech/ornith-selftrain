The errors are because `Poly` isn't `Copy`, so I can't move `*self`/`*rhs` out of shared references. I'll refactor the operators to work directly on the inner `Vec` via slice helpers, avoiding any moves.

src/lib.rs
```rust
use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly(Vec<i64>);

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        Poly(coefficients.to_vec()).normalize()
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        if coefficient == 0 {
            return Poly::default();
        }
        let mut v = vec![0; exponent as usize + 1];
        v[exponent as usize] = coefficient;
        Poly(v)
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.0.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.0.iter().rposition(|&c| c != 0).map(|i| i as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        let mut result = 0;
        for &c in self.0.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut v = Vec::new();
        for (i, &c) in self.0.iter().enumerate() {
            if i > 0 {
                v.push(c * i as i64);
            }
        }
        Poly(v).normalize()
    }

    fn normalize(mut self) -> Self {
        while self.0.last().map_or(false, |&c| c == 0) {
            self.0.pop();
        }
        self
    }
}

fn add_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut v = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        v.push(x + y);
    }
    Poly(v).normalize()
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut v = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        v.push(x - y);
    }
    Poly(v).normalize()
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Poly::default();
    }
    let len = a.len() + b.len() - 1;
    let mut v = vec![0; len];
    for (i, &x) in a.iter().enumerate() {
        if x == 0 {
            continue;
        }
        for (j, &y) in b.iter().enumerate() {
            v[i + j] += x * y;
        }
    }
    Poly(v).normalize()
}

impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        add_coeffs(&self.0, &rhs.0)
    }
}

impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        sub_coeffs(&self.0, &rhs.0)
    }
}

impl Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        mul_coeffs(&self.0, &rhs.0)
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly(self.0.iter().map(|&c| c * rhs).collect()).normalize()
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly(self.0.iter().map(|&c| -c).collect()).normalize()
    }
}

impl AddAssign for Poly {
    fn add_assign(&mut self, rhs: Poly) {
        *self = (*self) + rhs;
    }
}

impl Add for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        add_coeffs(&self.0, &rhs.0)
    }
}

impl Sub for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        sub_coeffs(&self.0, &rhs.0)
    }
}

impl Mul for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        mul_coeffs(&self.0, &rhs.0)
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly(self.0.iter().map(|&c| -c).collect()).normalize()
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return write!(f, "0");
        }

        let terms: Vec<(u32, i64)> = (0..=self.degree().unwrap())
            .rev()
            .map(|n| (n, self.coeff(n)))
            .filter(|&(_, c)| c != 0)
            .collect();

        let mut first = true;
        for (n, c) in terms {
            let neg = c < 0;
            let a = c.unsigned_abs();

            if first {
                if neg {
                    write!(f, "-")?;
                }
            } else {
                write!(f, "{} ", if neg { "-" } else { "+" })?;
            }

            if n == 0 {
                write!(f, "{}", a)?;
            } else if n == 1 {
                if a == 1 {
                    write!(f, "x")?;
                } else {
                    write!(f, "{}x", a)?;
                }
            } else if a == 1 {
                write!(f, "x^{}", n)?;
            } else {
                write!(f, "{}x^{}", a, n)?;
            }

            first = false;
        }
        Ok(())
    }
}
```