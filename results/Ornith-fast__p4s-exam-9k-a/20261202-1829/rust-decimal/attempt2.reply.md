The errors are:
1. Need `Eq` (required by `Ord`) — add `#[derive(Eq)]`.
2. The `match (sa, sb)` used `i32` so it wasn't exhaustive — I'll use `bool` signs instead.
3. Need `Debug` for `assert_eq!` — I'll implement `Debug`/`Display` nicely too.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Sub, Mul};

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Internally a Decimal is stored as:
///   * `is_negative` : sign of the number
///   * `mantissa`    : the digits of the number as a little-endian base-10
///                     big integer (no leading zeros, at least one digit)
///   * `scale`       : the number of digits after the decimal point
///
/// The represented value is `(+/-) mantissa * 10^(-scale)`.
#[derive(Eq)]
pub struct Decimal {
    is_negative: bool,
    mantissa: Vec<u8>,
    scale: usize,
}

impl Decimal {
    /// Create a new decimal from a string such as `"123.456"`, `"-0.001"`,
    /// `"100"`, `".5"`, `"5."`. Returns `None` for malformed input.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0;

        let mut is_negative = false;
        if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
            if bytes[idx] == b'-' {
                is_negative = true;
            }
            idx += 1;
        }
        if idx >= bytes.len() {
            return None;
        }

        // Collect digits (big-endian order) and count fractional digits.
        let mut digits: Vec<u8> = Vec::new();
        let mut scale = 0usize;
        let mut seen_dot = false;
        let mut after_dot = false;
        let mut has_digit = false;

        while idx < bytes.len() {
            let c = bytes[idx];
            if c == b'.' {
                if seen_dot {
                    return None; // more than one decimal point
                }
                seen_dot = true;
                after_dot = true;
                idx += 1;
            } else if c.is_ascii_digit() {
                digits.push(c - b'0');
                if after_dot {
                    scale += 1;
                }
                has_digit = true;
                idx += 1;
            } else {
                return None; // invalid character
            }
        }

        if !has_digit {
            return None;
        }

        // Convert to little-endian and drop leading zeros.
        digits.reverse();
        trim_mantissa(&mut digits);

        // Normalize negative zero to positive zero.
        if is_zero(&digits) {
            is_negative = false;
        }

        Some(Decimal {
            is_negative,
            mantissa: digits,
            scale,
        })
    }
}

impl Decimal {
    /// Build a Decimal from raw parts, normalizing leading zeros and negative zero.
    fn from_parts(is_negative: bool, mut mantissa: Vec<u8>, scale: usize) -> Decimal {
        trim_mantissa(&mut mantissa);
        if is_zero(&mantissa) {
            return Decimal {
                is_negative: false,
                mantissa: vec![0],
                scale: 0,
            };
        }
        Decimal {
            is_negative,
            mantissa,
            scale,
        }
    }

    /// Bring both operands to a common scale, returning their aligned mantissas
    /// and the shared scale.
    fn align(&self, other: &Decimal) -> (Vec<u8>, Vec<u8>, usize) {
        let scale = self.scale.max(other.scale);
        let ma = mul_pow10(&self.mantissa, scale - self.scale);
        let mb = mul_pow10(&other.mantissa, scale - other.scale);
        (ma, mb, scale)
    }
}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Decimal) -> Decimal {
        let (ma, mb, scale) = self.align(&rhs);
        let (mantissa, is_negative) = if self.is_negative == rhs.is_negative {
            // Same sign: magnitudes add, sign is preserved.
            (big_add(&ma, &mb), self.is_negative)
        } else {
            // Different signs: magnitudes subtract, result takes the sign of
            // the operand with the larger magnitude.
            match big_cmp(&ma, &mb) {
                Ordering::Greater => (big_sub(&ma, &mb), self.is_negative),
                Ordering::Less => (big_sub(&mb, &ma), rhs.is_negative),
                Ordering::Equal => (vec![0], false),
            }
        };
        Decimal::from_parts(is_negative, mantissa, scale)
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Decimal) -> Decimal {
        let mut negated = rhs;
        negated.is_negative = !negated.is_negative;
        self + negated
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Decimal) -> Decimal {
        let mantissa = big_mul(&self.mantissa, &rhs.mantissa);
        let scale = self.scale + rhs.scale;
        let is_negative = self.is_negative != rhs.is_negative;
        Decimal::from_parts(is_negative, mantissa, scale)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let (ma, mb, _scale) = self.align(other);
        let magnitude = big_cmp(&ma, &mb);
        match (self.is_negative, other.is_negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => magnitude,
            (true, true) => magnitude.reverse(),
        }
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl Decimal {
    /// Render the decimal as a human-readable string such as `"0.3"` or `"-6.0"`.
    fn to_string(&self) -> String {
        let digits: String = self
            .mantissa
            .iter()
            .rev()
            .map(|d| (b'0' + d) as char)
            .collect();
        let mut s = String::new();
        if self.is_negative {
            s.push('-');
        }
        if self.scale == 0 {
            s.push_str(&digits);
        } else {
            let n = digits.len();
            if n <= self.scale {
                // e.g. mantissa "1", scale 3 -> "0.001"
                s.push('0');
                s.push('.');
                for _ in 0..(self.scale - n) {
                    s.push('0');
                }
                s.push_str(&digits);
            } else {
                s.push_str(&digits[..n - self.scale]);
                s.push('.');
                s.push_str(&digits[n - self.scale..]);
            }
        }
        s
    }
}

// ---------------------------------------------------------------------------
// Little-endian base-10 big integer helpers.
// ---------------------------------------------------------------------------

fn is_zero(d: &[u8]) -> bool {
    d.iter().all(|&x| x == 0)
}

fn trim_mantissa(d: &mut Vec<u8>) {
    while d.len() > 1 && *d.last().unwrap() == 0 {
        d.pop();
    }
}

/// Multiply a little-endian base-10 number by 10^k (prepend k zero digits).
fn mul_pow10(d: &[u8], k: usize) -> Vec<u8> {
    if k == 0 {
        return d.to_vec();
    }
    let mut result = vec![0u8; k];
    result.extend_from_slice(d);
    result
}

/// Compare the magnitudes of two little-endian base-10 numbers.
fn big_cmp(a: &[u8], b: &[u8]) -> Ordering {
    let la = significant_len(a);
    let lb = significant_len(b);
    if la != lb {
        return la.cmp(&lb);
    }
    for i in (0..la).rev() {
        let ca = a[i];
        let cb = b[i];
        if ca != cb {
            return ca.cmp(&cb);
        }
    }
    Ordering::Equal
}

fn significant_len(d: &[u8]) -> usize {
    d.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1)
}

/// Add two non-negative little-endian base-10 numbers.
fn big_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut carry = 0u32;
    let mut i = 0;
    let (n, m) = (a.len(), b.len());
    while i < n || i < m || carry > 0 {
        let da = a.get(i).copied().unwrap_or(0) as u32;
        let db = b.get(i).copied().unwrap_or(0) as u32;
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result
}

/// Subtract two non-negative little-endian base-10 numbers, assuming a >= b.
fn big_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut borrow = 0i32;
    let mut i = 0;
    let n = a.len();
    while i < n {
        let da = a.get(i).copied().unwrap_or(0) as i32;
        let db = b.get(i).copied().unwrap_or(0) as i32;
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i += 1;
    }
    trim_mantissa(&mut result);
    result
}

/// Multiply two non-negative little-endian base-10 numbers.
fn big_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if is_zero(a) || is_zero(b) {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0u32;
        for j in 0..b.len() {
            let cur = result[i + j] as u32 + a[i] as u32 * b[j] as u32 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        result[i + b.len()] += carry as u8;
    }
    trim_mantissa(&mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Decimal {
        Decimal::try_from(s).unwrap()
    }

    #[test]
    fn basic_arithmetic() {
        assert_eq!(d("0.1") + d("0.2"), d("0.3"));
        assert_eq!(d("1.5") - d("0.5"), d("1.0"));
        assert_eq!(d("2.5") * d("2.0"), d("5.0"));
    }

    #[test]
    fn negatives() {
        assert_eq!(d("-0.1") + d("0.1"), d("0"));
        assert_eq!(d("-3.0") * d("2.0"), d("-6.0"));
        assert!(d("-1.0") < d("1.0"));
    }

    #[test]
    fn invalid() {
        assert!(Decimal::try_from("").is_none());
        assert!(Decimal::try_from("abc").is_none());
        assert!(Decimal::try_from("1.2.3").is_none());
        assert!(Decimal::try_from("-").is_none());
    }
}
```