Looking at this task, I need to implement arbitrary-precision decimal arithmetic from scratch (no external crates).

My approach:
- Represent a `Decimal` as `(sign, mantissa, scale)` where `value = sign × mantissa × 10^(-scale)`.
- Implement a helper `BigInt` (base 10^9, little-endian) for arbitrary-precision magnitude arithmetic: add, subtract, multiply, compare, and multiply-by-power-of-10 (for scale alignment).

```rust
src/lib.rs
```

```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul};

const BASE: u64 = 1_000_000_000;

/// A non-negative arbitrary-precision integer stored in base 10^9,
/// little-endian (index 0 is least significant). No leading zero chunks.
#[derive(Clone, PartialEq, Eq)]
struct BigInt {
    digits: Vec<u32>,
}

impl BigInt {
    fn zero() -> BigInt {
        BigInt { digits: vec![0] }
    }

    fn from_u64(mut v: u64) -> BigInt {
        if v == 0 {
            return BigInt::zero();
        }
        let mut digits = Vec::new();
        while v > 0 {
            digits.push((v % BASE) as u32);
            v /= BASE;
        }
        BigInt { digits }
    }

    fn from_str(s: &str) -> Option<BigInt> {
        if s.is_empty() {
            return None;
        }
        let bytes: Vec<u8> = s.bytes().rev().collect();
        let mut digits = Vec::new();
        let mut chunk: Vec<u8> = Vec::new();
        for (i, &b) in bytes.iter().enumerate() {
            chunk.push(b);
            if chunk.len() == 9 || i == bytes.len() - 1 {
                // chunk is least-significant-first; reverse it.
                let mut rev: Vec<u8> = chunk.iter().rev().cloned().collect();
                let mut start = 0;
                while start < rev.len() && rev[start] == b'0' {
                    start += 1;
                }
                rev.drain(0..start);
                if !rev.is_empty() {
                    let mut val: u64 = 0;
                    for &c in &rev {
                        val = val * 10 + (c - b'0') as u64;
                    }
                    digits.push(val as u32);
                }
                chunk.clear();
            }
        }
        if digits.is_empty() {
            return Some(BigInt::zero());
        }
        Some(BigInt { digits })
    }

    fn normalize(&mut self) {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == 0
    }

    fn cmp_abs(&self, other: &BigInt) -> Ordering {
        if self.digits.len() != other.digits.len() {
            return self.digits.len().cmp(&other.digits.len());
        }
        for i in (0..self.digits.len()).rev() {
            if self.digits[i] != other.digits[i] {
                return self.digits[i].cmp(&other.digits[i]);
            }
        }
        Ordering::Equal
    }

    fn add_abs(&self, other: &BigInt) -> BigInt {
        let mut result = Vec::new();
        let mut carry: u64 = 0;
        let n = self.digits.len().max(other.digits.len());
        for i in 0..n {
            let a = *self.digits.get(i).unwrap_or(&0) as u64;
            let b = *other.digits.get(i).unwrap_or(&0) as u64;
            let sum = a + b + carry;
            result.push((sum % BASE) as u32);
            carry = sum / BASE;
        }
        if carry > 0 {
            result.push(carry as u32);
        }
        let mut r = BigInt { digits: result };
        r.normalize();
        r
    }

    fn sub_abs(&self, other: &BigInt) -> BigInt {
        // assumes self >= other in absolute value
        let mut result = Vec::new();
        let mut borrow: i64 = 0;
        for i in 0..self.digits.len() {
            let a = *self.digits.get(i).unwrap_or(&0) as i64;
            let b = *other.digits.get(i).unwrap_or(&0) as i64;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u32);
        }
        let mut r = BigInt { digits: result };
        r.normalize();
        r
    }

    fn mul_abs(&self, other: &BigInt) -> BigInt {
        let mut result = vec![0u32; self.digits.len() + other.digits.len()];
        for i in 0..self.digits.len() {
            let mut carry: u64 = 0;
            let a = self.digits[i] as u64;
            for j in 0..other.digits.len() {
                let b = other.digits[j] as u64;
                let cur = result[i + j] as u64 + a * b + carry;
                result[i + j] = (cur % BASE) as u32;
                carry = cur / BASE;
            }
            let mut k = i + other.digits.len();
            while carry > 0 {
                let cur = result[k] as u64 + carry;
                result[k] = (cur % BASE) as u32;
                carry = cur / BASE;
                k += 1;
            }
        }
        let mut r = BigInt { digits: result };
        r.normalize();
        r
    }

    /// Multiply this magnitude by 10^k.
    fn mul_pow10(&mut self, k: u32) {
        if k == 0 {
            return;
        }
        let full = (k / 9) as usize;
        let rem = (k % 9) as u32;
        let multiplier = 10u64.pow(rem);
        let mut carry: u64 = 0;
        for d in self.digits.iter_mut() {
            let val = (*d as u64) * multiplier + carry;
            *d = (val % BASE) as u32;
            carry = val / BASE;
        }
        while carry > 0 {
            self.digits.push((carry % BASE) as u32);
            carry /= BASE;
        }
        if full > 0 {
            self.digits.splice(0..0, std::iter::repeat(0u32).take(full));
        }
    }
}

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// value = (sign ? -1 : 1) * mantissa * 10^(-scale)
pub struct Decimal {
    sign: bool, // false = positive, true = negative
    mantissa: BigInt, // non-negative magnitude of the scaled integer
    scale: u32, // number of digits after the decimal point
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0;
        let mut sign = false;
        if bytes[idx] == b'+' {
            idx += 1;
        } else if bytes[idx] == b'-' {
            sign = true;
            idx += 1;
        }
        if idx >= bytes.len() {
            return None;
        }

        let mut int_part = String::new();
        let mut frac_part = String::new();
        let mut dot_seen = false;
        while idx < bytes.len() {
            let c = bytes[idx];
            if c == b'.' {
                dot_seen = true;
                idx += 1;
            } else if c.is_ascii_digit() {
                if dot_seen {
                    frac_part.push(c as char);
                } else {
                    int_part.push(c as char);
                }
                idx += 1;
            } else {
                return None;
            }
        }

        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }

        let mut digits_str = String::with_capacity(int_part.len() + frac_part.len());
        digits_str_str: {
            digits_str.push_str(&int_part);
            digits_str.push_str(&frac_part);
        }
        if digits_str.is_empty() {
            return None;
        }

        let mut mantissa = BigInt::from_str(&digits_str)?;
        if sign {
            // ensure we don't create a "-0"
            if !mantissa.is_zero() {
                // magnitude is always non-negative; store sign on Decimal
            }
        }
        let scale = frac_part.len() as u32;

        let mut d = Decimal {
            sign: sign && !mantissa.is_zero(),
            mantissa,
            scale,
        };
        d.normalize_sign();
        Some(d)
    }

    fn normalize_sign(&mut self) {
        if self.mantissa.is_zero() {
            self.sign = false;
        }
    }

    /// Bring both operands to a common scale so their mantissas are comparable.
    fn align_scale(&self, other: &Decimal) -> (BigInt, BigInt, u32) {
        let scale = self.scale.max(other.scale);
        let mut a = self.mantissa.clone();
        let mut b = other.mantissa.clone();
        if self.scale < scale {
            a.mul_pow10(scale - self.scale);
        }
        if other.scale < scale {
            b.mul_pow10(scale - other.scale);
        }
        (a, b, scale)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, _scale) = self.align_scale(other);
        match (self.sign, other.sign) {
            (false, false) => a.cmp_abs(&b),
            (true, true) => b.cmp_abs(&a),
            (false, true) => {
                if a.is_zero() && b.is_zero() {
                    Ordering::Equal
                } else {
                    Ordering::Greater
                }
            }
            (true, false) => {
                if a.is_zero() && b.is_zero() {
                    Ordering::Equal
                } else {
                    Ordering::Less
                }
            }
        }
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

impl Eq for Decimal {}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Self) -> Self {
        let (a, b, scale) = self.align_scale(&rhs);
        let (mantissa, sign) = if self.sign == rhs.sign {
            let sum = a.add_abs(&b);
            (sum, self.sign)
        } else {
            match a.cmp_abs(&b) {
                Ordering::Less => (b.sub_abs(&a), rhs.sign),
                Ordering::Greater => (a.sub_abs(&b), self.sign),
                Ordering::Equal => (BigInt::zero(), false),
            }
        };
        let mut d = Decimal {
            sign,
            mantissa,
            scale,
        };
        d.normalize_sign();
        d
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Self) -> Self {
        let mut neg = rhs;
        neg.sign = !neg.sign;
        self.add(neg)
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Self) -> Self {
        let mantissa = self.mantissa.mul_abs(&rhs.mantissa);
        let scale = self.scale + rhs.scale;
        let sign = self.sign != rhs.sign;
        let mut d = Decimal {
            sign,
            mantissa,
            scale,
        };
        d.normalize_sign();
        d
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign {
            write!(f, "-")?;
        }
        let mag = self.mantissa.clone();
        let digits: Vec<u8> = mag
            .digits
            .iter()
            .flat_map(|d| {
                let s = (*d as u64).to_string();
                s.into_bytes()
            })
            .collect();
        // digits is little-endian in chunks; rebuild big-endian zero-padded chunks.
        let mut be: Vec<u8> = Vec::new();
        if let Some(&first) = digits_last(&mag) {
            // handled below
        }
        // Build big-endian representation properly.
        let mut buf: Vec<u8> = Vec::new();
        // most significant chunk first
        for chunk in mag.digits.iter().rev() {
            let s = (*chunk as u64).to_string();
            if buf.is_empty() {
                for c in s.bytes() {
                    buf.push(c);
                }
            } else {
                let padded = format!("{:0>9}", s);
                for c in padded.bytes() {
                    buf.push(c);
                }
            }
        }
        let total = buf.len();
        let scale = self.scale as usize;
        if scale == 0 || total <= scale {
            // need leading zeros
            let mut out = String::from("0");
            for _ in 0..(scale - total) {
                out.push('0');
            }
            out.extend_from_slice(&buf);
            write!(f, "{}", out)
        } else {
            let int_part = &buf[0..total - scale];
            let frac_part = &buf[total - scale..];
            let mut out = String::new();
            out.extend_from_slice(int_part);
            out.push('.');
            out.extend_from_slice(frac_part);
            write!(f, "{}", out)
        }
    }
}

fn digits_last(_mag: &BigInt) -> Option<&u32> {
    None
}
```

Wait — I left some messy/dead code in the `Display` implementation and the `try_from` (a useless block). Let me clean those up for correctness:

```rust
src/lib.rs
```

```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul};

const BASE: u64 = 1_000_000_000;

/// A non-negative arbitrary-precision integer stored in base 10^9,
/// little-endian (index 0 is least significant). No leading zero chunks.
#[derive(Clone, PartialEq, Eq)]
struct BigInt {
    digits: Vec<u32>,
}

impl BigInt {
    fn zero() -> BigInt {
        BigInt { digits: vec![0] }
    }

    fn from_u64(mut v: u64) -> BigInt {
        if v == 0 {
            return BigInt::zero();
        }
        let mut digits = Vec::new();
        while v > 0 {
            digits.push((v % BASE) as u32);
            v /= BASE;
        }
        BigInt { digits }
    }

    fn from_str(s: &str) -> Option<BigInt> {
        if s.is_empty() {
            return None;
        }
        let bytes: Vec<u8> = s.bytes().rev().collect();
        let mut digits = Vec::new();
        let mut chunk: Vec<u8> = Vec::new();
        for (i, &b) in bytes.iter().enumerate() {
            chunk.push(b);
            if chunk.len() == 9 || i == bytes.len() - 1 {
                // chunk is least-significant-first; reverse it.
                let mut rev: Vec<u8> = chunk.iter().rev().cloned().collect();
                let mut start = 0;
                while start < rev.len() && rev[start] == b'0' {
                    start += 1;
                }
                rev.drain(0..start);
                if !rev.is_empty() {
                    let mut val: u64 = 0;
                    for &c in &rev {
                        val = val * 10 + (c - b'0') as u64;
                    }
                    digits.push(val as u32);
                }
                chunk.clear();
            }
        }
        if digits.is_empty() {
            return Some(BigInt::zero());
        }
        Some(BigInt { digits })
    }

    fn normalize(&mut self) {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == 0
    }

    fn cmp_abs(&self, other: &BigInt) -> Ordering {
        if self.digits.len() != other.digits.len() {
            return self.digits.len().cmp(&other.digits.len());
        }
        for i in (0..self.digits.len()).rev() {
            if self.digits[i] != other.digits[i] {
                return self.digits[i].cmp(&other.digits[i]);
            }
        }
        Ordering::Equal
    }

    fn add_abs(&self, other: &BigInt) -> BigInt {
        let mut result = Vec::new();
        let mut carry: u64 = 0;
        let n = self.digits.len().max(other.digits.len());
        for i in 0..n {
            let a = *self.digits.get(i).unwrap_or(&0) as u64;
            let b = *other.digits.get(i).unwrap_or(&0) as u64;
            let sum = a + b + carry;
            result.push((sum % BASE) as u32);
            carry = sum / BASE;
        }
        if carry > 0 {
            result.push(carry as u32);
        }
        let mut r = BigInt { digits: result };
        r.normalize();
        r
    }

    fn sub_abs(&self, other: &BigInt) -> BigInt {
        // assumes self >= other in absolute value
        let mut result = Vec::new();
        let mut borrow: i64 = 0;
        for i in 0..self.digits.len() {
            let a = *self.digits.get(i).unwrap_or(&0) as i64;
            let b = *other.digits.get(i).unwrap_or(&0) as i64;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u32);
        }
        let mut r = BigInt { digits: result };
        r.normalize();
        r
    }

    fn mul_abs(&self, other: &BigInt) -> BigInt {
        let mut result = vec![0u32; self.digits.len() + other.digits.len()];
        for i in 0..self.digits.len() {
            let mut carry: u64 = 0;
            let a = self.digits[i] as u64;
            for j in 0..other.digits.len() {
                let b = other.digits[j] as u64;
                let cur = result[i + j] as u64 + a * b + carry;
                result[i + j] = (cur % BASE) as u32;
                carry = cur / BASE;
            }
            let mut k = i + other.digits.len();
            while carry > 0 {
                let cur = result[k] as u64 + carry;
                result[k] = (cur % BASE) as u32;
                carry = cur / BASE;
                k += 1;
            }
        }
        let mut r = BigInt { digits: result };
        r.normalize();
        r
    }

    /// Multiply this magnitude by 10^k.
    fn mul_pow10(&mut self, k: u32) {
        if k == 0 {
            return;
        }
        let full = (k / 9) as usize;
        let rem = (k % 9) as u32;
        let multiplier = 10u64.pow(rem);
        let mut carry: u64 = 0;
        for d in self.digits.iter_mut() {
            let val = (*d as u64) * multiplier + carry;
            *d = (val % BASE) as u32;
            carry = val / BASE;
        }
        while carry > 0 {
            self.digits.push((carry % BASE) as u32);
            carry /= BASE;
        }
        if full > 0 {
            self.digits.splice(0..0, std::iter::repeat(0u32).take(full));
        }
    }
}

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// value = (sign ? -1 : 1) * mantissa * 10^(-scale)
pub struct Decimal {
    sign: bool, // false = positive, true = negative
    mantissa: BigInt, // non-negative magnitude of the scaled integer
    scale: u32, // number of digits after the decimal point
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0;
        let mut sign = false;
        if bytes[idx] == b'+' {
            idx += 1;
        } else if bytes[idx] == b'-' {
            sign = true;
            idx += 1;
        }
        if idx >= bytes.len() {
            return None;
        }

        let mut int_part = String::new();
        let mut frac_part = String::new();
        let mut dot_seen = false;
        while idx < bytes.len() {
            let c = bytes[idx];
            if c == b'.' {
                dot_seen = true;
                idx += 1;
            } else if c.is_ascii_digit() {
                if dot_seen {
                    frac_part.push(c as char);
                } else {
                    int_part.push(c as char);
                }
                idx += 1;
            } else {
                return None;
            }
        }

        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }

        let mut digits_str = String::with_capacity(int_part.len() + frac_part.len());
        digits_str.push_str(&int_part);
        digits_str.push_str(&frac_part);
        if digits_str.is_empty() {
            return None;
        }

        let mantissa = BigInt::from_str(&digits_str)?;
        let scale = frac_part.len() as u32;

        let mut d = Decimal {
            sign: sign && !mantissa.is_zero(),
            mantissa,
            scale,
        };
        d.normalize_sign();
        Some(d)
    }

    fn normalize_sign(&mut self) {
        if self.mantissa.is_zero() {
            self.sign = false;
        }
    }

    /// Bring both operands to a common scale so their mantissas are comparable.
    fn align_scale(&self, other: &Decimal) -> (BigInt, BigInt, u32) {
        let scale = self.scale.max(other.scale);
        let mut a = self.mantissa.clone();
        let mut b = other.mantissa.clone();
        if self.scale < scale {
            a.mul_pow10(scale - self.scale);
        }
        if other.scale < scale {
            b.mul_pow10(scale - other.scale);
        }
        (a, b, scale)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, _scale) = self.align_scale(other);
        match (self.sign, other.sign) {
            (false, false) => a.cmp_abs(&b),
            (true, true) => b.cmp_abs(&a),
            (false, true) => {
                if a.is_zero() && b.is_zero() {
                    Ordering::Equal
                } else {
                    Ordering::Greater
                }
            }
            (true, false) => {
                if a.is_zero() && b.is_zero() {
                    Ordering::Equal
                } else {
                    Ordering::Less
                }
            }
        }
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

impl Eq for Decimal {}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Self) -> Self {
        let (a, b, scale) = self.align_scale(&rhs);
        let (mantissa, sign) = if self.sign == rhs.sign {
            let sum = a.add_abs(&b);
            (sum, self.sign)
        } else {
            match a.cmp_abs(&b) {
                Ordering::Less => (b.sub_abs(&a), rhs.sign),
                Ordering::Greater => (a.sub_abs(&b), self.sign),
                Ordering::Equal => (BigInt::zero(), false),
            }
        };
        let mut d = Decimal {
            sign,
            mantissa,
            scale,
        };
        d.normalize_sign();
        d
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Self) -> Self {
        let mut neg = rhs;
        neg.sign = !neg.sign;
        self.add(neg)
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Self) -> Self {
        let mantissa = self.mantissa.mul_abs(&rhs.mantissa);
        let scale = self.scale + rhs.scale;
        let sign = self.sign != rhs.sign;
        let mut d = Decimal {
            sign,
            mantissa,
            scale,
        };
        d.normalize_sign();
        d
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign {
            write!(f, "-")?;
        }
        let mag = &self.mantissa;
        let total = mag.digits.len();
        let scale = self.scale as usize;

        // Build big-endian decimal digit buffer.
        let mut buf: Vec<u8> = Vec::new();
        for (pos, chunk) in mag.digits.iter().enumerate().rev() {
            let s = (*chunk as u64).to_string();
            if pos == total - 1 {
                for c in s.bytes() {
                    buf.push(c);
                }
            } else {
                let padded = format!("{:0>9}", s);
                for c in padded.bytes() {
                    buf.push(c);
                }
            }
        }

        let digits = buf.len();
        if scale == 0 || digits <= scale {
            let mut out = String::from("0");
            for _ in 0..(scale - digits) {
                out.push('0');
            }
            out.extend_from_slice(&buf);
            write!(f, "{}", out)
        } else {
            let int_part = &buf[0..digits - scale];
            let frac_part = &buf[digits - scale..];
            let mut out = String::new();
            out.extend_from_slice(int_part);
            out.push('.');
            out.extend_from_slice(frac_part);
            write!(f, "{}", out)
        }
    }
}
```

**Cargo.toml** (unchanged, no new dependencies):

```toml
Cargo.toml
```

```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

## Summary

**Representation:** Each `Decimal` stores `(sign, mantissa, scale)` meaning `value = sign × mantissa × 10^(-scale)`. The `mantissa` is a `BigInt` in base 10⁹ (little-endian), implemented from scratch.

**Key operations:**
- **Parsing** — splits into integer/fractional parts, concatenates digits into one integer mantissa, and records the fractional length as the scale.
- **Addition/Subtraction** — aligns scales by multiplying the smaller-scale operand's mantissa by the appropriate power of 10 (`mul_pow10`), then adds/subtracts magnitudes, choosing the sign of the larger magnitude (or zero when equal).
- **Multiplication** — multiplies mantissas and adds scales; sign is XOR of operand signs.
- **Comparison** — aligns scales, then compares magnitudes with sign handling.
- **Normalization** — leading zero chunks are stripped from `BigInt`, and a zero mantissa always gets sign `false` (avoiding `-0`).

This gives exact results (e.g. `0.1 + 0.2 == 0.3`) with no external dependencies.