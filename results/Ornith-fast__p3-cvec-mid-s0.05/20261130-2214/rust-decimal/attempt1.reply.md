I'll implement an arbitrary-precision `Decimal` class. My approach stores each number as a sign, a vector of significant decimal digits, and an integer scale (number of digits after the decimal point). I'll implement big-integer arithmetic helpers for exact results.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul};

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as `sign * digits * 10^(-scale)`, where `digits`
/// is a vector of significant decimal digits (no leading zeros, no point).
#[derive(Clone)]
pub struct Decimal {
    sign: i8,
    digits: Vec<u8>,
    scale: i32,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let len = bytes.len();
        let mut idx = 0;

        // sign
        let mut sign: i8 = 1;
        if idx < len && (bytes[idx] == b'+' || bytes[idx] == b'-') {
            if bytes[idx] == b'-' {
                sign = -1;
            }
            idx += 1;
        }

        // integer part
        let mut digits: Vec<u8> = Vec::new();
        while idx < len && bytes[idx].is_ascii_digit() {
            digits.push(bytes[idx] - b'0');
            idx += 1;
        }

        let mut scale: i32 = 0;

        // fractional part
        if idx < len && bytes[idx] == b'.' {
            idx += 1;
            let frac_start = digits.len();
            while idx < len && bytes[idx].is_ascii_digit() {
                digits.push(bytes[idx] - b'0');
                idx += 1;
            }
            scale = (digits.len() - frac_start) as i32;
        }

        // scientific notation
        if idx < len && (bytes[idx] == b'e' || bytes[idx] == b'E') {
            idx += 1;
            let mut exp_sign: i32 = 1;
            if idx < len && (bytes[idx] == b'+' || bytes[idx] == b'-') {
                if bytes[idx] == b'-' {
                    exp_sign = -1;
                }
                idx += 1;
            }
            let exp_start = idx;
            let mut exp = 0i32;
            while idx < len && bytes[idx].is_ascii_digit() {
                exp = exp * 10 + (bytes[idx] - b'0') as i32;
                idx += 1;
            }
            if exp_start == idx {
                return None;
            }
            scale = scale.saturating_sub(exp * exp_sign);
        }

        if idx != len {
            return None;
        }

        // strip leading zeros
        let mut start = 0;
        while start + 1 < digits.len() && digits[start] == 0 {
            start += 1;
        }
        digits.drain(0..start);

        if digits.is_empty() {
            return Some(Decimal { sign: 1, digits: vec![0], scale: 0 });
        }

        Some(Decimal { sign, digits, scale }.finalize())
    }

    /// Normalize: remove leading zeros, trim trailing zeros from the
    /// fractional part, and force positive sign for zero.
    fn finalize(mut self) -> Decimal {
        let mut start = 0;
        while start + 1 < self.digits.len() && self.digits[start] == 0 {
            start += 1;
        }
        self.digits = self.digits[start..].to_vec();

        if self.digits.is_empty() {
            return Decimal { sign: 1, digits: vec![0], scale: 0 };
        }

        while self.scale > 0 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
            self.scale -= 1;
        }

        if self.digits == [0] {
            self.sign = 1;
        }

        self
    }

    /// Produce the significant digits with `target` fractional digits.
    fn adjust_to_scale(&self, target: i32) -> Vec<u8> {
        let cs = self.scale;
        if cs == target {
            return self.digits.clone();
        }
        if cs < target {
            let mut v = self.digits.clone();
            for _ in 0..(target - cs) {
                v.push(0);
            }
            v
        } else {
            let remove = (cs - target) as usize;
            self.digits[..self.digits.len() - remove].to_vec()
        }
    }

    fn compare(&self, other: &Decimal) -> Ordering {
        if self.sign != other.sign {
            return if self.sign < 0 { Ordering::Less } else { Ordering::Greater };
        }
        let scale = self.scale.max(other.scale);
        let a = self.adjust_to_scale(scale);
        let b = other.adjust_to_scale(scale);
        compare_big(&a, &b)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.compare(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.compare(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compare(other)
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let scale = self.scale.max(rhs.scale);
        let a = self.adjust_to_scale(scale);
        let b = rhs.adjust_to_scale(scale);

        let result = if self.sign == rhs.sign {
            let mag = add_magnitude(&a, &b);
            Decimal { sign: self.sign, digits: mag, scale }
        } else {
            match compare_big(&a, &b) {
                Ordering::Equal => Decimal { sign: 1, digits: vec![0], scale },
                Ordering::Greater => {
                    let mag = sub_magnitude(&a, &b);
                    Decimal { sign: self.sign, digits: mag, scale }
                }
                Ordering::Less => {
                    let mag = sub_magnitude(&b, &a);
                    Decimal { sign: rhs.sign, digits: mag, scale }
                }
            }
        };
        result.finalize()
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let neg = Decimal {
            sign: if rhs.sign == 1 { -1 } else { 1 },
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self.add(neg)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let mag = mul_magnitude(&self.digits, &rhs.digits);
        let scale = self.scale + rhs.scale;
        let sign = if self.sign == rhs.sign { 1 } else { -1 };
        Decimal { sign, digits: mag, scale }.finalize()
    }
}

fn compare_big(a: &[u8], b: &[u8]) -> Ordering {
    let a_start = leading_zeros(a);
    let b_start = leading_zeros(b);
    let a_len = a.len() - a_start;
    let b_len = b.len() - b_start;
    if a_len != b_len {
        return if a_len < b_len { Ordering::Less } else { Ordering::Greater };
    }
    for i in 0..a_len {
        let da = a[a_start + i];
        let db = b[b_start + i];
        if da != db {
            return if da < db { Ordering::Less } else { Ordering::Greater };
        }
    }
    Ordering::Equal
}

fn leading_zeros(s: &[u8]) -> usize {
    let mut i = 0;
    while i < s.len() && s[i] == 0 {
        i += 1;
    }
    i
}

fn add_magnitude(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let m = b.len();
    let mut result = Vec::with_capacity(n.max(m) + 1);
    let mut carry = 0u32;
    for i in 0..n.max(m) {
        let da = if i < n { a[n - 1 - i] } else { 0 };
        let db = if i < m { b[m - 1 - i] } else { 0 };
        let sum = da as u32 + db as u32 + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
    }
    if carry > 0 {
        result.push(carry as u8);
    }
    result.reverse();
    result
}

fn sub_magnitude(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len());
    let mut borrow = 0i32;
    for i in 0..a.len() {
        let da = a[a.len() - 1 - i] as i32;
        let db = if i < b.len() { b[b.len() - 1 - i] as i32 } else { 0 };
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    result.reverse();
    result
}

fn mul_magnitude(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let m = b.len();
    let mut result = vec![0u8; n + m];
    for i in (0..n).rev() {
        let mut carry = 0u32;
        for j in (0..m).rev() {
            let idx = i + j + 1;
            let prod = a[i] as u32 * b[j] as u32 + result[idx] as u32 + carry;
            result[idx] = (prod % 10) as u8;
            carry = prod / 10;
        }
        result[i] += carry as u8;
    }
    result
}

impl std::fmt::Debug for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sign_str = if self.sign < 0 { "-" } else { "" };
        let digits_str: String = self
            .digits
            .iter()
            .map(|d| (b'0' + d) as char)
            .collect();

        if self.scale <= 0 {
            let mut s = digits_str;
            for _ in 0..(-self.scale) {
                s.push('0');
            }
            write!(f, "{}{}", sign_str, s)
        } else {
            let cut = digits_str.len().saturating_sub(self.scale as usize);
            let int_part = &digits_str[..cut];
            let frac_part = &digits_str[cut..];
            write!(f, "{}{}.{}", sign_str, int_part, frac_part)
        }
    }
}
```

Cargo.toml (unchanged)
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

Key design points:
- **Representation**: `sign * digits × 10^(-scale)`, where `digits` has no leading/trailing zeros.
- **Parsing** handles optional sign, integer/fractional parts, and scientific notation (`e`/`E`), normalizing the scale and stripping zeros.
- **Comparison** aligns scales (padding with zeros) and compares digit vectors as big integers.
- **Addition** aligns scales, then adds magnitudes (same sign) or subtracts (opposite sign, sign of larger magnitude).
- **Subtraction** negates the right operand and adds.
- **Multiplication** multiplies magnitudes and adds scales.
- Big-integer helpers (`add_magnitude`, `sub_magnitude`, `mul_magnitude`) use `Vec<u8>` base-10 arithmetic for exact results.