Looking at this task, I need to implement an arbitrary-precision `Decimal` type that stores numbers as `(sign, mantissa, scale)` where `value = sign × mantissa × 10^(-scale)`. I'll use a base-10^9 representation for the mantissa with custom big-integer helpers.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul};

const BASE: u64 = 1_000_000_000; // 10^9

/// Type implementing arbitrary-precision decimal arithmetic
///
/// A decimal is stored as `sign * mantissa * 10^(-scale)`, where
/// `mantissa` is a big integer represented as little-endian base-10^9 words.
pub struct Decimal {
    sign: bool,            // true = positive, false = negative
    digits: Vec<u32>,      // little-endian base-10^9 mantissa (no leading zero words except [0])
    scale: u32,            // number of decimal digits after the decimal point
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut idx = 0usize;
        let mut sign = true;
        match bytes[idx] {
            b'+' => idx += 1,
            b'-' => {
                sign = false;
                idx += 1;
            }
            _ => {}
        }
        if idx >= bytes.len() {
            return None; // only a sign
        }

        let mut digits: Vec<u8> = Vec::new(); // significant decimal digits, big-endian
        let mut scale: u32 = 0;
        let mut dot_seen = false;
        while idx < bytes.len() {
            match bytes[idx] {
                b'0'..=b'9' => {
                    if dot_seen {
                        scale += 1;
                    }
                    digits.push(bytes[idx] - b'0');
                    idx += 1;
                }
                b'.' => {
                    if dot_seen {
                        return None;
                    }
                    dot_seen = true;
                    idx += 1;
                }
                _ => return None,
            }
        }

        if digits.is_empty() {
            return None;
        }

        // strip leading zeros
        while digits.len() > 1 && digits[0] == 0 {
            digits.remove(0);
        }

        // convert big-endian decimal digits into little-endian base-10^9 words
        let mut mantissa: Vec<u32> = Vec::new();
        let mut acc: u64 = 0;
        let mut acc_len: u32 = 0;
        for &d in digits.iter().rev() {
            acc += d as u64 * (10u64.pow(acc_len));
            acc_len += 1;
            if acc_len == 9 {
                mantissa.push(acc as u32);
                acc = 0;
                acc_len = 0;
            }
        }
        if acc_len > 0 {
            mantissa.push(acc as u32);
        }
        if mantissa.is_empty() {
            mantissa.push(0);
        }

        Some(Decimal::new(sign, mantissa, scale))
    }

    fn is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == 0)
    }

    fn normalize(mut self) -> Decimal {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
        if self.is_zero() {
            self.sign = true;
        }
        self
    }

    fn new(sign: bool, mut digits: Vec<u32>, scale: u32) -> Decimal {
        let mut d = Decimal { sign, digits, scale };
        d.normalize()
    }

    fn scaled_mantissa(&self, target_scale: u32) -> Vec<u32> {
        // target_scale >= self.scale guaranteed by callers
        mul_by_10_pow(&self.digits, target_scale - self.scale)
    }

    fn mag_cmp(&self, other: &Decimal) -> Ordering {
        let max_scale = self.scale.max(other.scale);
        let a = self.scaled_mantissa(max_scale);
        let b = other.scaled_mantissa(max_scale);
        cmp_big(&a, &b)
    }

    fn full_cmp(&self, other: &Decimal) -> Ordering {
        let a_zero = self.is_zero();
        let b_zero = other.is_zero();
        if a_zero && b_zero {
            return Ordering::Equal;
        }
        if a_zero {
            // self is +0
            return if other.sign { Ordering::Less } else { Ordering::Greater };
        }
        if b_zero {
            // other is +0
            return if self.sign { Ordering::Greater } else { Ordering::Less };
        }
        if self.sign != other.sign {
            return if self.sign { Ordering::Greater } else { Ordering::Less };
        }
        // same nonzero sign
        match self.mag_cmp(other) {
            Ordering::Equal => Ordering::Equal,
            o if self.sign => o,
            o => o.reverse(),
        }
    }
}

// ---- big integer helpers (non-negative, little-endian base-10^9) ----

fn cmp_big(a: &[u32], b: &[u32]) -> Ordering {
    let na = a.len();
    let nb = b.len();
    if na != nb {
        return na.cmp(&nb);
    }
    let mut i = na;
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

fn add_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry: u64 = 0;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let mut sum = carry;
        if i < a.len() {
            sum += a[i] as u64;
        }
        if i < b.len() {
            sum += b[i] as u64;
        }
        result.push((sum % BASE) as u32);
        carry = sum / BASE;
        i += 1;
    }
    result
}

fn sub_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    // assumes a >= b
    let mut result = vec![0u32; a.len()];
    let mut borrow: i64 = 0;
    for i in 0..a.len() {
        let mut diff = a[i] as i64 - borrow;
        if i < b.len() {
            diff -= b[i] as i64;
        }
        if diff < 0 {
            diff += BASE as i64;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result[i] = diff as u32;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

fn mul_by_u64(digits: &[u32], factor: u64) -> Vec<u32> {
    let mut result = vec![0u32; digits.len()];
    let mut carry: u64 = 0;
    for i in 0..digits.len() {
        let cur = result[i] as u64 + (digits[i] as u64) * factor + carry;
        result[i] = (cur % BASE) as u32;
        carry = cur / BASE;
    }
    while carry > 0 {
        result.push((carry % BASE) as u32);
        carry /= BASE;
    }
    result
}

fn mul_by_10_pow(digits: &[u32], k: u32) -> Vec<u32> {
    let mut result = digits.to_vec();
    let mut remaining = k;
    while remaining >= 9 {
        result = mul_by_u64(&result, 1_000_000_000);
        remaining -= 9;
    }
    if remaining > 0 {
        result = mul_by_u64(&result, 10u64.pow(remaining));
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

fn mul_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() || *a == [0] || *b == [0] {
        return vec![0];
    }
    let mut result = vec![0u32; a.len() + b.len()];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 {
            continue;
        }
        let mut carry: u64 = 0;
        for (j, &bj) in b.iter().enumerate() {
            let cur = result[i + j] as u64 + (ai as u64) * (bj as u64) + carry;
            result[i + j] = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        result[i + b.len()] += carry as u32;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

// ---- arithmetic ----

fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    if a.is_zero() {
        return b.normalize();
    }
    if b.is_zero() {
        return a.normalize();
    }
    if a.sign == b.sign {
        let max_scale = a.scale.max(b.scale);
        let ma = a.scaled_mantissa(max_scale);
        let mb = b.scaled_mantissa(max_scale);
        let m = add_big(&ma, &mb);
        Decimal::new(a.sign, m, max_scale)
    } else {
        let max_scale = a.scale.max(b.scale);
        let ma = a.scaled_mantissa(max_scale);
        let mb = b.scaled_mantissa(max_scale);
        match cmp_big(&ma, &mb) {
            Ordering::Equal => Decimal::new(true, vec![0], 0),
            Ordering::Greater => {
                let m = sub_big(&ma, &mb);
                Decimal::new(a.sign, m, max_scale)
            }
            Ordering::Less => {
                let m = sub_big(&mb, &ma);
                Decimal::new(b.sign, m, max_scale)
            }
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Self) -> Self {
        add_decimals(self, rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Self) -> Self {
        let neg = Decimal { sign: !rhs.sign, ..rhs };
        add_decimals(self, neg)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Self) -> Self {
        let m = mul_big(&self.digits, &rhs.digits);
        let sign = self.sign != rhs.sign;
        Decimal::new(sign, m, self.scale + rhs.scale)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.full_cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.full_cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.full_cmp(other)
    }
}
```

Cargo.toml (unchanged, but included for completeness)
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

**Design summary:**

- **Representation:** `Decimal` stores `sign × mantissa × 10^(-scale)`. The `mantissa` is an arbitrary-precision integer stored as little-endian base-10⁹ words (`Vec<u32>`), which lets me do exact arithmetic without external crates.
- **Parsing (`try_from`):** Handles optional sign, integer/fractional parts, and rejects malformed input (empty, multiple dots, non-digits) by returning `None`. Leading zeros are stripped and the decimal digits are packed into base-10⁹ words.
- **Big-int helpers:** `cmp_big`, `add_big`, `sub_big`, `mul_big`, `mul_by_u64`, and `mul_by_10_pow` implement non-negative big-integer arithmetic.
- **Comparison:** Aligns both numbers to a common scale (multiplying the smaller-scale mantissa by a power of ten), then compares magnitudes with sign handling. Zero is always normalized to positive.
- **Arithmetic:** Addition/subtraction align scales and add/subtract mantissas (with sign logic for same/different signs); multiplication adds scales and multiplies mantissas.
- **Traits:** Implemented `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Add`, `Sub`, `Mul`.