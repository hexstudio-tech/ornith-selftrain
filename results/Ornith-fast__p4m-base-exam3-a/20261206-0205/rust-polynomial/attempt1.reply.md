Looking at this task, I need to implement a polynomial type with coefficients stored in a `Vec<i64>` (index = exponent), normalization for equality, arithmetic ops in all ref/owned combos, Display formatting, and manual Debug.

Let me verify the Display rules against the examples:
- `3x^2 - x + 1` (coeffs [1,-1,3]): `3x^2` + ` - x` + ` + 1` ✓
- `-x^3 + 2` (coeffs [2,0,0,-1]): `-x^3` + ` + 2` ✓
- `x` ✓, `-5` ✓, `2x - 1` ✓

```rust
/// A polynomial in x with integer coefficients.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Poly {
    /// Build from `&[c0, c1, c2, ...]`, representing `c0 + c1 x + c2 x^2 + ...`.
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs = coefficients.to_vec();
        while matches!(coeffs.last(), Some(&0)) {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    /// Build the single term `coefficient * x^exponent`.
    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0i64; (exponent + 1) as usize];
        coeffs[exponent as usize] = coefficient;
        Poly::new(&coeffs)
    }

    /// Coefficient of `x^exponent` (0 if absent).
    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    /// Degree: `None` for the zero polynomial, else the largest exponent with nonzero coefficient.
    pub fn degree(&self) -> Option<u32> {
        self.coeffs.iter().rposition(|&c| c != 0).map(|i| i as u32)
    }

    /// Evaluate the polynomial at `x` using Horner's method.
    pub fn eval(&self, x: i64) -> i64 {
        let mut acc = 0i64;
        for &c in self.coeffs.iter().rev() {
            acc = acc * x + c;
        }
        acc
    }

    /// The formal derivative.
    pub fn derivative(&self) -> Poly {
        let coeffs: Vec<i64> = self
            .coeffs
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, &c)| c * (i as i64))
            .collect();
        Poly::new(&coeffs)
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
    let len = a.len() + b.len() - 1;
    let mut coeffs = vec![0i64; len];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            coeffs[i + j] += x * y;
        }
    }
    coeffs
}

fn var_part(n: u32) -> String {
    match n {
        0 => String::new(),
        1 => "x".to_string(),
        _ => format!("x^{}", n),
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let deg = match self.degree() {
            Some(d) => d,
            None => return write!(f, "0"),
        };
        let mut first = true;
        for n in (0..=deg).rev() {
            let c = self.coeff(n);
            if c == 0 {
                continue;
            }
            let negative = c < 0;
            let abs = c.unsigned_abs();
            let mag: String = if n == 0 {
                abs.to_string()
            } else if abs == 1 {
                var_part(n)
            } else {
                format!("{}{}", abs, var_part(n))
            };
            if first {
                if negative {
                    write!(f, "-{}", mag)?;
                } else {
                    write!(f, "{}", mag)?;
                }
                first = false;
            } else if negative {
                write!(f, " - {}", mag)?;
            } else {
                write!(f, " + {}", mag)?;
            }
        }
        Ok(())
    }
}

impl std::fmt::Debug for Poly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        <Self as fmt::Display>::fmt(self, f)
    }
}

impl std::ops::Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Add<&Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Add<Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub<&Poly> for Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub<Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<&Poly> for Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| c * rhs).collect();
        Poly::new(&coeffs)
    }
}

impl std::ops::Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| c * rhs).collect();
        Poly::new(&coeffs)
    }
}

impl std::ops::Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| -c).collect();
        Poly::new(&coeffs)
    }
}

impl std::ops::Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| -c).collect();
        Poly::new(&coeffs)
    }
}

impl std::iter::Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl std::iter::Sum<&Poly> for Poly {
    fn sum<I: Iterator<Item = &Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}
```

I also need to add the `use std::fmt;` import at the top of the file. Let me provide the complete file:

src/lib.rs
```rust
use std::fmt;

/// A polynomial in x with integer coefficients.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Poly {
    /// Build from `&[c0, c1, c2, ...]`, representing `c0 + c1 x + c2 x^2 + ...`.
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs = coefficients.to_vec();
        while matches!(coeffs.last(), Some(&0)) {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    /// Build the single term `coefficient * x^exponent`.
    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0i64; (exponent + 1) as usize];
        coeffs[exponent as usize] = coefficient;
        Poly::new(&coeffs)
    }

    /// Coefficient of `x^exponent` (0 if absent).
    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    /// Degree: `None` for the zero polynomial, else the largest exponent with nonzero coefficient.
    pub fn degree(&self) -> Option<u32> {
        self.coeffs.iter().rposition(|&c| c != 0).map(|i| i as u32)
    }

    /// Evaluate the polynomial at `x` using Horner's method.
    pub fn eval(&self, x: i64) -> i64 {
        let mut acc = 0i64;
        for &c in self.coeffs.iter().rev() {
            acc = acc * x + c;
        }
        acc
    }

    /// The formal derivative.
    pub fn derivative(&self) -> Poly {
        let coeffs: Vec<i64> = self
            .coeffs
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, &c)| c * (i as i64))
            .collect();
        Poly::new(&coeffs)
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
    let len = a.len() + b.len() - 1;
    let mut coeffs = vec![0i64; len];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            coeffs[i + j] += x * y;
        }
    }
    coeffs
}

fn var_part(n: u32) -> String {
    match n {
        0 => String::new(),
        1 => "x".to_string(),
        _ => format!("x^{}", n),
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let deg = match self.degree() {
            Some(d) => d,
            None => return write!(f, "0"),
        };
        let mut first = true;
        for n in (0..=deg).rev() {
            let c = self.coeff(n);
            if c == 0 {
                continue;
            }
            let negative = c < 0;
            let abs = c.unsigned_abs();
            let mag: String = if n == 0 {
                abs.to_string()
            } else if abs == 1 {
                var_part(n)
            } else {
                format!("{}{}", abs, var_part(n))
            };
            if first {
                if negative {
                    write!(f, "-{}", mag)?;
                } else {
                    write!(f, "{}", mag)?;
                }
                first = false;
            } else if negative {
                write!(f, " - {}", mag)?;
            } else {
                write!(f, " + {}", mag)?;
            }
        }
        Ok(())
    }
}

impl std::fmt::Debug for Poly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        <Self as fmt::Display>::fmt(self, f)
    }
}

impl std::ops::Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Add<&Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Add<Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::new(&add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub<&Poly> for Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Sub<Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::new(&sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<&Poly> for Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::new(&mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl std::ops::Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| c * rhs).collect();
        Poly::new(&coeffs)
    }
}

impl std::ops::Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| c * rhs).collect();
        Poly::new(&coeffs)
    }
}

impl std::ops::Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| -c).collect();
        Poly::new(&coeffs)
    }
}

impl std::ops::Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        let coeffs: Vec<i64> = self.coeffs.iter().map(|&c| -c).collect();
        Poly::new(&coeffs)
    }
}

impl std::iter::Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl std::iter::Sum<&Poly> for Poly {
    fn sum<I: Iterator<Item = &Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}
```

Key design decisions:
- **Normalization**: `new`/`term` trim trailing zero coefficients, so polynomials built any way with equal coefficients compare equal (via derived `PartialEq`/`Eq`), and `degree`/`Display` work off the trimmed form.
- **Storage**: `coeffs[i]` is the coefficient of `x^i`; empty vec = zero polynomial (degree `None`).
- **Equality**: derived `PartialEq`/`Eq` works because of normalization.
- **Arithmetic**: all four `Add`/`Sub`/`Mul` ref/owned combinations plus `Mul<i64>` and both `Neg` variants, so every expression form in the spec type-checks.
- **`sum`**: both `Sum` and `Sum<&Poly>` so `.sum::<Poly>()` works on iterators of either.
- **`Debug`** mirrors `Display` so both `{}` and `{:?}` render the polynomial.