Looking at this task, I need to implement an arbitrary-precision decimal type with exact arithmetic.

My approach:
- Store a decimal as `sign`, a big integer coefficient (as `Vec<u8>`, least-significant digit first), and a `scale` (number of fractional digits)
- Value = `sign × coefficient × 10^(-scale)`
- Implement big-integer add/sub/mul helpers, then build comparison and operator traits on top

Key insight: aligning scales means prepending zeros (multiply coefficient by 10), and I normalize by stripping trailing zeros from the coefficient.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Sub, Mul};

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Internal representation:
///   value = (negative ? -1 : 1) * coefficient * 10^(-scale)
/// where `coeff` is a least-significant-digit-first base-10 vector
/// (already normalized: no trailing zeros, except the single `[0]` for zero).
pub struct Decimal {
    negative: bool,
    coeff: Vec<u8>,
    scale: usize,
}

impl Decimal {
    /// Create a new decimal from a string such as "123.45", "-0.005", ".5", "5."
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        let bytes = s.as_bytes();
        if bytes.is_empty() {
            return None;
        }

        let mut idx = 0usize;
        let mut negative = false;
        match bytes[idx] {
            b'+' => idx += 1,
            b'-' => {
                negative = true;
                idx += 1;
            }
            _ => {}
        }
        if idx >= bytes.len() {
            return None; // only a sign
        }

        // Locate the decimal point.
        let mut dot_pos: Option<usize> = None;
        for i in idx..bytes.len() {
            if bytes[i] == b'.' {
                dot_pos = Some(i);
                break;
            }
        }

        let int_end = dot_pos.unwrap_or(bytes.len());
        let frac_start = dot_pos.map(|d| d + 1).unwrap_or(bytes.len());

        // Collect significant digits (integer part then fractional part).
        let mut sig: Vec<u8> = Vec::new();
        let mut scale = 0usize;

        for i in idx..int_end {
            match bytes[i] {
                b'0'..=b'9' => sig.push(bytes[i] - b'0'),
                _ => return None,
            }
        }

        if dot_pos.is_some() {
            scale = bytes.len() - frac_start;
            for i in frac_start..bytes.len() {
                match bytes[i] {
                    b'0'..=b'9' => sig.push(bytes[i] - b'0'),
                    _ => return None,
                }
            }
        }

        if sig.is_empty() {
            return None; // no digits at all
        }

        // Reverse so index 0 is the least significant digit, and strip
        // leading zeros (which are at the high end after reversal).
        sig.reverse();
        while sig.len() > 1 && sig.last() == Some(&0) {
            sig.pop();
        }

        let is_zero = sig == [0];
        Some(Decimal {
            negative: is_zero || negative,
            coeff: sig,
            scale: if is_zero { 0 } else { scale },
        })
    }
}

/// Build a normalized Decimal, stripping trailing zeros from the coefficient.
fn from_parts(negative: bool, mut coeff: Vec<u8>, scale: usize) -> Decimal {
    while coeff.len() > 1 && coeff.last() == Some(&0) {
        coeff.pop();
    }
    let is_zero = coeff == [0];
    Decimal {
        negative: is_zero || negative,
        coeff,
        scale: if is_zero { 0 } else { scale },
    }
}

/// Compare two non-negative coefficients (least-significant-first).
fn cmp_coeff(a: &[u8], b: &[u8]) -> Ordering {
    let mut ia = a.len();
    while ia > 0 && a[ia - 1] == 0 {
        ia -= 1;
    }
    let mut ib = b.len();
    while ib > 0 && b[ib - 1] == 0 {
        ib -= 1;
    }
    if ia != ib {
        return if ia > ib { Ordering::Greater } else { Ordering::Less };
    }
    for i in (0..ia).rev() {
        if a[i] != b[i] {
            return if a[i] > b[i] { Ordering::Greater } else { Ordering::Less };
        }
    }
    Ordering::Equal
}

/// Add two non-negative coefficients (least-significant-first).
fn add_coeff(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u16;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let da = if i < a.len() { a[i] as u16 } else { 0 };
        let db = if i < b.len() { b[i] as u16 } else { 0 };
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result
}

/// Subtract b from a (a >= b), both non-negative (least-significant-first).
fn sub_coeff(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len());
    let mut borrow = 0i16;
    for i in 0..a.len() {
        let da = a[i] as i16;
        let db = if i < b.len() { b[i] as i16 } else { 0 };
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    while result.len() > 1 && result.last() == Some(&0) {
        result.pop();
    }
    result
}

/// Multiply two non-negative coefficients (least-significant-first).
fn mul_coeff(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() {
        return vec![0];
    }
    if *a.last().unwrap() == 0 || *b.last().unwrap() == 0 {
        return vec![0];
    }
    let mut acc = vec![0u32; a.len() + b.len()];
    for i in 0..a.len() {
        let ai = a[i] as u32;
        for j in 0..b.len() {
            acc[i + j] += ai * (b[j] as u32);
        }
    }
    let mut carry = 0u32;
    for k in 0..acc.len() {
        let cur = acc[k] + carry;
        acc[k] = (cur % 10) as u8;
        carry = cur / 10;
    }
    while carry > 0 {
        acc.push((carry % 10) as u8);
        carry /= 10;
    }
    let mut result: Vec<u8> = acc;
    while result.len() > 1 && result.last() == Some(&0) {
        result.pop();
    }
    result
}

impl Decimal {
    /// Return the two coefficients aligned to a common scale.
    fn aligned(&self, other: &Decimal) -> (Vec<u8>, Vec<u8>) {
        if self.scale == other.scale {
            return (self.coeff.clone(), other.coeff.clone());
        }
        if self.scale < other.scale {
            let mut da = self.coeff.clone();
            for _ in 0..(other.scale - self.scale) {
                da.insert(0, 0);
            }
            (da, other.coeff.clone())
        } else {
            let mut db = other.coeff.clone();
            for _ in 0..(self.scale - other.scale) {
                db.insert(0, 0);
            }
            (self.coeff.clone(), db)
        }
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.negative != other.negative {
            return if self.negative { Ordering::Less } else { Ordering::Greater };
        }
        if self.coeff == [0] || other.coeff == [0] {
            return Ordering::Equal;
        }
        let (a, b) = self.aligned(other);
        match cmp_coeff(&a, &b) {
            Ordering::Equal => Ordering::Equal,
            ord => {
                if self.negative {
                    ord.reverse()
                } else {
                    ord
                }
            }
        }
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        PartialOrd::cmp(self, other)
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let (a, b) = self.aligned(&rhs);
        let scale = self.scale.max(rhs.scale);
        if self.negative == rhs.negative {
            from_parts(self.negative, add_coeff(&a, &b), scale)
        } else {
            match cmp_coeff(&a, &b) {
                Ordering::Equal => from_parts(false, vec![0], scale),
                Ordering::Greater => from_parts(self.negative, sub_coeff(&a, &b), scale),
                Ordering::Less => from_parts(rhs.negative, sub_coeff(&b, &a), scale),
            }
        }
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let neg = Decimal {
            negative: !rhs.negative,
            coeff: rhs.coeff.clone(),
            scale: rhs.scale,
        };
        self + neg
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let product = mul_coeff(&self.coeff, &rhs.coeff);
        from_parts(self.negative ^ rhs.negative, product, self.scale + rhs.scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        let chars: Vec<char> = self.coeff.iter().rev().map(|d| (b'0' + d) as char).collect();
        let start = chars.iter().position(|&c| c != '0').unwrap_or(chars.len() - 1);
        let digits: String = chars[start..].iter().collect();

        if self.scale == 0 {
            write!(f, "{}", digits)
        } else if digits.len() <= self.scale {
            write!(f, "0.{:0>width$}", &digits[..digits.len()], width = self.scale - digits.len())
        } else {
            let split = digits.len() - self.scale;
            write!(f, "{}.{}", &digits[..split], &digits[split..])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Decimal {
        Decimal::try_from(s).unwrap()
    }

    #[test]
    fn parse_basic() {
        assert_eq!(d("123.45").to_string(), "123.45");
        assert_eq!(d("-0.005").to_string(), "-0.005");
        assert_eq!(d(".5").to_string(), "0.5");
        assert_eq!(d("5.").to_string(), "5");
        assert_eq!(d("0007.80").to_string(), "7.8");
        assert_eq!(d("-0").to_string(), "0");
        assert_eq!(d("0.0").to_string(), "0");
    }

    #[test]
    fn parse_invalid() {
        assert!(Decimal::try_from("").is_none());
        assert!(Decimal::try_from("abc").is_none());
        assert!(Decimal::try_from(".").is_none());
        assert!(Decimal::try_from("1.2.3").is_none());
        assert!(Decimal::try_from("-").is_none());
    }

    #[test]
    fn famous() {
        assert_eq!(d("0.1") + d("0.2"), d("0.3"));
    }

    #[test]
    fn comparisons() {
        assert!(d("1.5") > d("1.45"));
        assert!(d("-2") < d("1.5"));
        assert!(d("-2") < d("-1.5"));
        assert_eq!(d("3.14"), d("3.140"));
        assert!(d("100") > d("99.999"));
    }

    #[test]
    fn arithmetic() {
        assert_eq!(d("1.5") - d("0.5"), d("1.0"));
        assert_eq!(d("-1.5") - d("0.5"), d("-2.0"));
        assert_eq!(d("6") * d("7"), d("42"));
        assert_eq!(d("1.5") * d("2.0"), d("3.0"));
        assert_eq!(d("0.1") * d("0.2"), d("0.02"));
        assert_eq!(d("-1.5") * d("2"), d("-3.0"));
    }
}
```