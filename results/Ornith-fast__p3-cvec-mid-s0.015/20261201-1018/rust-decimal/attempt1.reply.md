Looking at this task, I need to implement an arbitrary-precision decimal that stores a sign, a big-integer mantissa (as base-10 digits), and a scale (number of fractional digits). This gives exact arithmetic for `+`, `-`, `*`, plus exact comparisons.

Key design decisions:
- **Representation**: `sign × digits × 10^(-scale)` where `digits` is a big-endian base-10 vector.
- **Normalization**: strip leading/trailing zeros so equality is structural.
- **Arithmetic**: align scales for `+`/`-`, multiply mantissas and add scales for `*`, with hand-rolled big-integer add/sub/mul/cmp.

src/lib.rs
```rust
use std::cmp::Ordering;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// The value is stored as `sign * digits * 10^(-scale)`, where `digits` is a
/// big-endian base-10 representation of an arbitrary-precision integer.
#[derive(Clone)]
pub struct Decimal {
    /// true means the value is negative.
    sign: bool,
    /// Base-10 digits of the (non-negative) mantissa, most significant first.
    /// Always contains at least one digit and never has leading zeros.
    digits: Vec<u8>,
    /// Number of digits that appear after the decimal point.
    scale: usize,
}

impl Decimal {
    /// Create a `Decimal` from a string such as `"123.456"`, `"-0.001"`,
    /// `"1e3"`, `"+5.5E-2"`, etc. Returns `None` for malformed input.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }

        // Optional sign.
        let (sign, rest) = match input.chars().next() {
            Some('-') => (true, &input[1..]),
            Some('+') => (false, &input[1..]),
            _ => (false, input),
        };

        // Optional exponent part.
        let (coeff_str, exp_str) = match rest.split_once(['e', 'E']) {
            Some((c, e)) => (c, Some(e)),
            None => (rest, None),
        };

        // Parse exponent.
        let mut exp: i64 = 0;
        if let Some(e) = exp_str {
            exp = e.trim().parse::<i64>().ok()?;
        }

        // Split the coefficient into integer and fractional parts.
        let (int_part, frac_part) = match coeff_str.split_once('.') {
            Some((i, f)) => (i, f),
            None => (coeff_str, ""),
        };

        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }

        // Build the digit vector, rejecting any non-digit characters.
        let mut digits: Vec<u8> = int_part
            .chars()
            .chain(frac_part.chars())
            .map(|c| c.to_digit(10).map(|d| d as u8))
            .collect::<Option<Vec<u8>>>()?;

        // scale = fractional digits - exponent (value = digits * 10^(exp - scale)).
        let mut scale: i64 = frac_part.len() as i64 - exp;

        if scale < 0 {
            // Negative scale means we need to shift the point right (append zeros).
            let extra = (-scale) as usize;
            for _ in 0..extra {
                digits.push(0);
            }
            scale = 0;
        }

        let mut d = Decimal {
            sign,
            digits,
            scale: scale as usize,
        };
        d.normalize();
        Some(d)
    }

    /// Normalize the representation: strip leading zeros, fold trailing zeros
    /// into the scale, and force zero to be canonical (positive, scale 0).
    fn normalize(&mut self) {
        while self.digits.len() > 1 && self.digits[0] == 0 {
            self.digits.remove(0);
        }
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
            self.scale += 1;
        }
        if self.digits.len() == 1 && self.digits[0] == 0 {
            self.sign = false;
            self.scale = 0;
        }
    }

    /// The canonical zero value.
    fn zero() -> Decimal {
        Decimal {
            sign: false,
            digits: vec![0],
            scale: 0,
        }
    }

    /// Render as a human-readable decimal string.
    fn to_string_repr(&self) -> String {
        let mut s = String::new();
        if self.sign {
            s.push('-');
        }
        if self.scale == 0 {
            for d in &self.digits {
                s.push(char::from_digit(*d as u32, 10));
            }
        } else {
            let n = self.digits.len();
            if n <= self.scale {
                s.push('0');
                s.push('.');
                for _ in 0..(self.scale - n) {
                    s.push('0');
                }
                for d in &self.digits {
                    s.push(char::from_digit(*d as u32, 10));
                }
            } else {
                for (i, d) in self.digits.iter().enumerate() {
                    if i == self.scale {
                        s.push('.');
                    }
                    s.push(char::from_digit(*d as u32, 10));
                }
            }
        }
        s
    }
}

/// Align two decimals to the same scale by padding the smaller-scale one with
/// trailing zeros (which does not change its value).
fn align(a: &Decimal, b: &Decimal) -> (Decimal, Decimal) {
    if a.scale == b.scale {
        return (a.clone(), b.clone());
    }
    if a.scale > b.scale {
        let mut bb = b.clone();
        for _ in 0..(a.scale - b.scale) {
            bb.digits.push(0);
        }
        (a.clone(), bb)
    } else {
        let mut aa = a.clone();
        for _ in 0..(b.scale - a.scale) {
            aa.digits.push(0);
        }
        (aa, b.clone())
    }
}

/// Add two non-negative big integers (big-endian digit vectors).
fn bigint_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut i = a.len();
    let mut j = b.len();
    let mut carry = 0i64;
    while i > 0 || j > 0 || carry > 0 {
        let sum = carry
            + if i > 0 { a[i - 1] as i64 } else { 0 }
            + if j > 0 { b[j - 1] as i64 } else { 0 };
        result.push((sum % 10) as u8);
        carry = sum / 10;
        if i > 0 {
            i -= 1;
        }
        if j > 0 {
            j -= 1;
        }
    }
    result.reverse();
    result
}

/// Subtract two non-negative big integers, assuming `a >= b`.
fn bigint_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; a.len()];
    let mut i = a.len();
    let mut j = b.len();
    let mut borrow = 0i64;
    while i > 0 {
        let ai = a[i - 1] as i64;
        let bj = if j > 0 { b[j - 1] as i64 } else { 0 };
        let mut diff = ai - bj - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result[i - 1] = diff as u8;
        i -= 1;
        if j > 0 {
            j -= 1;
        }
    }
    while result.len() > 1 && result[0] == 0 {
        result.remove(0);
    }
    result
}

/// Multiply two non-negative big integers.
fn bigint_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for i in (0..a.len()).rev() {
        let mut carry = 0i64;
        for j in (0..b.len()).rev() {
            let idx = i + j + 1;
            let prod = a[i] as i64 * b[j] as i64 + result[idx] as i64 + carry;
            result[idx] = (prod % 10) as u8;
            carry = prod / 10;
        }
        result[i] += carry as u8;
    }
    while result.len() > 1 && result[0] == 0 {
        result.remove(0);
    }
    result
}

/// Compare two non-negative big integers, ignoring any leading zeros.
fn bigint_cmp(a: &[u8], b: &[u8]) -> Ordering {
    let mut ia = 0;
    while ia + 1 < a.len() && a[ia] == 0 {
        ia += 1;
    }
    let mut ib = 0;
    while ib + 1 < b.len() && b[ib] == 0 {
        ib += 1;
    }
    let a_eff = &a[ia..];
    let b_eff = &b[ib..];
    match a_eff.len().cmp(&b_eff.len()) {
        Ordering::Equal => {
            for k in 0..a_eff.len() {
                match a_eff[k].cmp(&b_eff[k]) {
                    Ordering::Equal => continue,
                    other => return other,
                }
            }
            Ordering::Equal
        }
        other => other,
    }
}

impl std::ops::Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let (mut a, mut b) = align(&self, &rhs);
        if a.sign == b.sign {
            // Same sign: magnitudes add, sign is preserved.
            let digits = bigint_add(&a.digits, &b.digits);
            Decimal {
                sign: a.sign,
                digits,
                scale: a.scale,
            }
        } else {
            // Different signs: magnitudes subtract, sign follows the larger.
            match bigint_cmp(&a.digits, &b.digits) {
                Ordering::Equal => Decimal::zero(),
                Ordering::Greater => Decimal {
                    sign: a.sign,
                    digits: bigint_sub(&a.digits, &b.digits),
                    scale: a.scale,
                },
                Ordering::Less => Decimal {
                    sign: b.sign,
                    digits: bigint_sub(&b.digits, &a.digits),
                    scale: a.scale,
                },
            }
        }
    }
}

impl std::ops::Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let mut neg = rhs;
        neg.sign = !neg.sign;
        self + neg
    }
}

impl std::ops::Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let digits = bigint_mul(&self.digits, &rhs.digits);
        let sign = self.sign != rhs.sign;
        let scale = self.scale + rhs.scale;
        let mut d = Decimal {
            sign,
            digits,
            scale,
        };
        d.normalize();
        d
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b) = align(self, other);
        match bigint_cmp(&a.digits, &b.digits) {
            Ordering::Equal => Ordering::Equal,
            Ordering::Greater => {
                if a.sign {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            Ordering::Less => {
                if a.sign {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            }
        }
    }
}

impl std::fmt::Debug for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string_repr())
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string_repr())
    }
}
```

Cargo.toml (unchanged, no new dependencies):
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

This implementation:
- Handles optional sign, decimal point, and `e`/`E` exponents (including negative exponents).
- Stores values exactly as `sign × mantissa × 10^(-scale)`.
- Implements `Add`, `Sub`, `Mul` with exact big-integer arithmetic.
- Implements `PartialEq`, `Eq`, `PartialOrd`, `Ord` via canonical normalization, so `0.1 + 0.2 == 0.3` holds exactly.