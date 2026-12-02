Looking at the test output, I can see the key issues:
1. `Debug` is not implemented (needed for `assert_eq!`)
2. `Add`/`Sub` appear not implemented — this indicates my `lib.rs` failed to compile (likely `s.split_once('.')` isn't available in the test environment's Rust version), which cascades so the test crate only sees the stub struct.

I'll replace `split_once` with a manual scan, and add a `Debug` implementation.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Sub, Mul};

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Internally the value is stored as `sign * coefficient * 10^(-scale)`,
/// where `coefficient` is a little-endian base-10 digit vector.
pub struct Decimal {
    /// false = non-negative, true = negative
    sign: bool,
    /// significant digits, least-significant first, normalized (no leading/trailing zeros)
    digits: Vec<u8>,
    /// number of digits to the right of the decimal point
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let mut s = input;
        let mut negative = false;
        if s.starts_with('+') {
            s = &s[1..];
        } else if s.starts_with('-') {
            negative = true;
            s = &s[1..];
        }

        let dot_pos = s.find('.');
        let (int_part, frac_part) = match dot_pos {
            Some(pos) => (&s[..pos], &s[pos + 1..]),
            None => (s, ""),
        };

        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if int_part.chars().any(|c| !c.is_ascii_digit())
            || frac_part.chars().any(|c| !c.is_ascii_digit())
        {
            return None;
        }

        // Collect digits most-significant-first, then reverse to least-significant-first.
        let mut digits: Vec<u8> = int_part
            .chars()
            .chain(frac_part.chars())
            .map(|c| c.to_digit(10).unwrap() as u8)
            .collect();
        digits.reverse();

        let mut result = Decimal {
            sign: negative,
            digits,
            scale: frac_part.len(),
        };
        result.normalize();
        Some(result)
    }

    /// Normalize: remove leading/trailing zeros and ensure zero has positive sign.
    fn normalize(&mut self) {
        // Remove trailing zeros (highest-order digits).
        while self.digits.last() == Some(&0) {
            self.digits.pop();
        }
        // Remove leading zeros (lowest-order digits) by shrinking the scale.
        let mut leading_zeros = 0;
        while leading_zeros < self.digits.len() && self.digits[leading_zeros] == 0 {
            leading_zeros += 1;
        }
        if leading_zeros > 0 {
            self.digits.drain(0..leading_zeros);
            self.scale = self.scale.saturating_sub(leading_zeros);
        }
        if self.digits.is_empty() {
            self.scale = 0;
            self.sign = false;
        }
    }

    /// Represent `digits` (at `from_scale`) at a larger `to_scale` by prepending zeros.
    fn to_scale(digits: &[u8], from_scale: usize, to_scale: usize) -> (Vec<u8>, usize) {
        if to_scale <= from_scale {
            (digits.to_vec(), from_scale)
        } else {
            let mut new_digits = vec![0u8; to_scale - from_scale];
            new_digits.extend_from_slice(digits);
            (new_digits, to_scale)
        }
    }

    /// Compare the magnitudes |a| and |b|.
    fn magnitude_cmp(a: &Decimal, b: &Decimal) -> Ordering {
        let s = a.scale.max(b.scale);
        let (ad, _) = Decimal::to_scale(&a.digits, a.scale, s);
        let (bd, _) = Decimal::to_scale(&b.digits, b.scale, s);
        cmp_digits(&ad, &bd)
    }
}

/// Compare two little-endian digit vectors as non-negative integers
/// (ignoring any leading/trailing zeros).
fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    let mut ai = a.len();
    let mut bi = b.len();
    while ai > 0 && a[ai - 1] == 0 {
        ai -= 1;
    }
    while bi > 0 && b[bi - 1] == 0 {
        bi -= 1;
    }
    if ai != bi {
        return ai.cmp(&bi);
    }
    for i in 0..ai {
        let ca = a[ai - 1 - i];
        let cb = b[bi - 1 - i];
        if ca != cb {
            return ca.cmp(&cb);
        }
    }
    Ordering::Equal
}

fn add_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut carry = 0;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry
            + if i < a.len() { a[i] as u32 } else { 0 }
            + if i < b.len() { b[i] as u32 } else { 0 };
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result
}

/// Assumes `a >= b` (by magnitude).
fn sub_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut borrow = 0;
    for i in 0..a.len() {
        let mut diff = a[i] as i32 - borrow;
        if i < b.len() {
            diff -= b[i] as i32;
        }
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    while result.last() == Some(&0) {
        result.pop();
    }
    result
}

fn mul_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0;
        for j in 0..b.len() {
            let idx = i + j;
            let prod = a[i] as u32 * b[j] as u32 + result[idx] as u32 + carry;
            result[idx] = (prod % 10) as u8;
            carry = prod / 10;
        }
        if carry > 0 {
            result[i + b.len()] += carry;
        }
    }
    while result.last() == Some(&0) {
        result.pop();
    }
    result
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        if self.digits.is_empty() {
            return rhs;
        }
        if rhs.digits.is_empty() {
            return self;
        }

        if self.sign == rhs.sign {
            // Same sign: add magnitudes, keep the sign.
            let s = self.scale.max(rhs.scale);
            let (ad, _) = Decimal::to_scale(&self.digits, self.scale, s);
            let (bd, _) = Decimal::to_scale(&rhs.digits, rhs.scale, s);
            let sum = add_digits(&ad, &bd);
            let mut result = Decimal {
                sign: self.sign,
                digits: sum,
                scale: s,
            };
            result.normalize();
            result
        } else {
            // Different signs: subtract smaller magnitude from larger,
            // taking the sign of the larger magnitude.
            let s = self.scale.max(rhs.scale);
            let (ad, _) = Decimal::to_scale(&self.digits, self.scale, s);
            let (bd, _) = Decimal::to_scale(&rhs.digits, rhs.scale, s);
            let cmp = cmp_digits(&ad, &bd);
            let (larger, smaller) = match cmp {
                Ordering::Greater => (ad, bd),
                Ordering::Less => (bd, ad),
                Ordering::Equal => (ad, bd),
            };
            let diff = sub_digits(&larger, &smaller);
            let sign = if cmp == Ordering::Less { rhs.sign } else { self.sign };
            let mut result = Decimal {
                sign,
                digits: diff,
                scale: s,
            };
            result.normalize();
            result
        }
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let mut neg = rhs;
        neg.sign = !neg.sign;
        Decimal::add(self, neg)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let product = mul_digits(&self.digits, &rhs.digits);
        let mut result = Decimal {
            sign: self.sign != rhs.sign,
            digits: product,
            scale: self.scale + rhs.scale,
        };
        result.normalize();
        result
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        Self::cmp(self, other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(Self::cmp(self, other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.sign != other.sign {
            // Signs differ; the negative value is smaller (zeros are non-negative).
            return if self.sign { Ordering::Less } else { Ordering::Greater };
        }
        let m = Decimal::magnitude_cmp(self, other);
        if self.sign {
            m.reverse()
        } else {
            m
        }
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.digits.is_empty() {
            return write!(f, "0");
        }
        let mut s = String::new();
        if self.sign {
            s.push('-');
        }
        // Whole part
        let whole_len = self.scale.min(self.digits.len());
        let mut whole = self.digits[..whole_len].to_vec();
        whole.reverse();
        let whole_str: String = whole.iter().map(|d| (b'0' + d) as char).collect();
        let whole_str = whole_str.trim_start_matches('0');
        if whole_str.is_empty() {
            s.push('0');
        } else {
            s.push_str(&whole_str);
        }
        // Fractional part
        if self.scale > 0 {
            s.push('.');
            let frac = &self.digits[whole_len..];
            let mut frac_digits: Vec<u8> = frac.to_vec();
            frac_digits.reverse();
            for &d in &frac_digits {
                s.push((b'0' + d) as char);
            }
            // Trim trailing zeros from the fractional representation for readability
            while s.ends_with('0') {
                s.pop();
            }
            if s.ends_with('.') {
                s.pop();
            }
        }
        write!(f, "{s}")
    }
}
```

Cargo.toml
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```