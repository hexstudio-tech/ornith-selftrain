Looking at this problem, I need to implement an arbitrary-precision `Decimal` using a scaled integer representation: `value = sign * mantissa * 10^exponent`, where the mantissa is a big unsigned integer I implement myself.

Let me write out the complete implementation:

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Mul, PartialOrd, Sub};

/// Base used for the internal big-integer representation (10^9 fits in u32).
const BASE: u64 = 1_000_000_000;

/// A non-negative arbitrary-precision integer stored as little-endian
/// digits in base 10^9.
struct BigUint {
    digits: Vec<u32>,
}

impl BigUint {
    fn zero() -> Self {
        BigUint { digits: vec![] }
    }

    fn is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == 0)
    }

    /// Remove leading (most-significant) zero digits.
    fn normalize(&mut self) {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
    }

    /// self = self * mul + add
    fn mul_add_u32(&mut self, mul: u32, add: u32) {
        let mut carry = add as u64;
        for d in &mut self.digits {
            let cur = *d as u64 * mul as u64 + carry;
            *d = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        while carry > 0 {
            self.digits.push(carry as u32);
            carry /= BASE;
        }
        self.normalize();
    }

    fn cmp(&self, other: &BigUint) -> Ordering {
        let a_len = self.digits.len();
        let b_len = other.digits.len();
        if a_len != b_len {
            return a_len.cmp(&b_len);
        }
        for i in (0..a_len).rev() {
            if self.digits[i] != other.digits[i] {
                return self.digits[i].cmp(&other.digits[i]);
            }
        }
        Ordering::Equal
    }

    fn add(&self, other: &BigUint) -> BigUint {
        let mut result: Vec<u32> = vec![];
        let mut carry = 0u64;
        let len = self.digits.len().max(other.digits.len());
        for i in 0..len {
            let a = *self.digits.get(i).unwrap_or(&0) as u64;
            let b = *other.digits.get(i).unwrap_or(&0) as u64;
            let sum = a + b + carry;
            result.push((sum % BASE) as u32);
            carry = sum / BASE;
        }
        if carry > 0 {
            result.push(carry as u32);
        }
        let mut r = BigUint { digits: result };
        r.normalize();
        r
    }

    /// self - other, assuming self >= other.
    fn sub(&self, other: &BigUint) -> BigUint {
        let mut result: Vec<u32> = vec![];
        let mut borrow = 0i64;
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
        let mut r = BigUint { digits: result };
        r.normalize();
        r
    }

    fn mul_u32(&self, factor: u32) -> BigUint {
        let mut result: Vec<u32> = vec![];
        let mut carry = 0u64;
        for &d in &self.digits {
            let prod = d as u64 * factor as u64 + carry;
            result.push((prod % BASE) as u32);
            carry = prod / BASE;
        }
        while carry > 0 {
            result.push(carry as u32);
            carry /= BASE;
        }
        let mut r = BigUint { digits: result };
        r.normalize();
        r
    }

    fn mul(&self, other: &BigUint) -> BigUint {
        let mut result = BigUint::zero();
        for (i, &od) in other.digits.iter().enumerate() {
            if od == 0 {
                continue;
            }
            let mut partial = self.mul_u32(od);
            // Shift left by i base-10^9 digits (i.e., multiply by BASE^i).
            for _ in 0..i {
                partial.digits.insert(0, 0);
            }
            result = result.add(&partial);
        }
        result
    }
}

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// The value stored is `sign * mantissa * 10^exponent`.
pub struct Decimal {
    /// false means negative.
    sign: bool,
    mantissa: BigUint,
    exponent: i32,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        parse(input)
    }

    fn is_zero(&self) -> bool {
        self.mantissa.is_zero()
    }

    /// Put both operands onto a common (larger) exponent so their mantissas
    /// are directly comparable / combinable.
    fn aligned_mantissas(a: &Decimal, b: &Decimal) -> (BigUint, BigUint) {
        let max_exp = a.exponent.max(b.exponent);
        let mut am = a.mantissa.clone();
        let mut bm = b.mantissa.clone();
        let diff_a = (max_exp - a.exponent) as usize;
        let diff_b = (max_exp - b.exponent) as usize;
        for _ in 0..diff_a {
            am = am.mul_u32(10);
        }
        for _ in 0..diff_b {
            bm = bm.mul_u32(10);
        }
        (am, bm)
    }

    fn normalize(&mut self) {
        if self.mantissa.is_zero() {
            self.sign = true;
            self.exponent = 0;
            return;
        }
        // Strip trailing zeros from the mantissa, raising the exponent.
        while self.mantissa.digits.last() == Some(&0) {
            self.mantissa.digits.pop();
            self.exponent += 1;
        }
    }
}

/// Returns the ordering of two decimals, taking sign and scale into account.
fn decimal_cmp(a: &Decimal, b: &Decimal) -> Ordering {
    if a.is_zero() || b.is_zero() {
        if a.is_zero() && b.is_zero() {
            return Ordering::Equal;
        }
        if a.is_zero() {
            // b is nonzero
            return if b.sign { Ordering::Less } else { Ordering::Greater };
        }
        // a is nonzero
        return if a.sign { Ordering::Greater } else { Ordering::Less };
    }
    if a.sign != b.sign {
        return if a.sign { Ordering::Greater } else { Ordering::Less };
    }
    let (am, bm) = Decimal::aligned_mantissas(a, b);
    let c = am.cmp(&bm);
    if a.sign {
        c
    } else {
        c.reverse()
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        decimal_cmp(self, other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(decimal_cmp(self, other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        decimal_cmp(self, other)
    }
}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Decimal) -> Decimal {
        let (am, bm) = Decimal::aligned_mantissas(&self, &rhs);
        let mut result = Decimal {
            sign: self.sign,
            mantissa: BigUint::zero(),
            exponent: self.exponent,
        };
        if self.sign == rhs.sign {
            result.mantissa = am.add(&bm);
            result.sign = self.sign;
        } else {
            match am.cmp(&bm) {
                Ordering::Equal => {
                    result.mantissa = BigUint::zero();
                    result.sign = true;
                }
                Ordering::Greater => {
                    result.mantissa = am.sub(&bm);
                    result.sign = self.sign;
                }
                Ordering::Less => {
                    result.mantissa = bm.sub(&am);
                    result.sign = rhs.sign;
                }
            }
        }
        result.normalize();
        result
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            sign: !rhs.sign,
            mantissa: rhs.mantissa,
            exponent: rhs.exponent,
        };
        self + negated
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Decimal) -> Decimal {
        let mut result = Decimal {
            sign: self.sign != rhs.sign,
            mantissa: self.mantissa.mul(&rhs.mantissa),
            exponent: self.exponent + rhs.exponent,
        };
        result.normalize();
        result
    }
}

fn parse(input: &str) -> Option<Decimal> {
    let bytes = input.as_bytes();
    let n = bytes.len();
    let mut idx = 0usize;
    let mut sign = true;

    if idx < n && (bytes[idx] == b'+' || bytes[idx] == b'-') {
        if bytes[idx] == b'-' {
            sign = false;
        }
        idx += 1;
    }
    if idx >= n {
        return None;
    }

    let mut int_part: Vec<u8> = Vec::new();
    while idx < n && bytes[idx].is_ascii_digit() {
        int_part.push(bytes[idx] - b'0');
        idx += 1;
    }

    let mut frac_part: Vec<u8> = Vec::new();
    if idx < n && bytes[idx] == b'.' {
        idx += 1;
        while idx < n && bytes[idx].is_ascii_digit() {
            frac_part.push(bytes[idx] - b'0');
            idx += 1;
        }
    }

    if int_part.is_empty() && frac_part.is_empty() {
        return None;
    }

    // Value so far: (int_part ++ frac_part) * 10^(-frac_len)
    let mut exponent: i32 = -(frac_part.len() as i32);

    if idx < n && (bytes[idx] == b'e' || bytes[idx] == b'E') {
        idx += 1;
        let mut exp_sign = 1i32;
        if idx < n && (bytes[idx] == b'+' || bytes[idx] == b'-') {
            if bytes[idx] == b'-' {
                exp_sign = -1;
            }
            idx += 1;
        }
        if idx >= n || !bytes[idx].is_ascii_digit() {
            return None;
        }
        let mut exp_val: i32 = 0;
        while idx < n && bytes[idx].is_ascii_digit() {
            exp_val = exp_val * 10 + (bytes[idx] - b'0') as i32;
            idx += 1;
        }
        exponent += exp_sign * exp_val;
    }

    if idx != n {
        return None;
    }

    let mut digits: Vec<u8> = Vec::with_capacity(int_part.len() + frac_part.len());
    digits.extend_from_slice(&int_part);
    digits.extend_from_slice(&frac_part);

    // Strip leading zeros.
    while digits.len() > 1 && digits.first() == Some(&0) {
        digits.remove(0);
    }

    let mut mantissa = BigUint::zero();
    for &d in &digits {
        mantissa.mul_add_u32(10, d);
    }

    let mut decimal = Decimal {
        sign,
        mantissa,
        exponent,
    };
    decimal.normalize();
    Some(decimal)
}
```

Cargo.toml
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

**Design summary:**

- **Representation:** `Decimal = sign * mantissa * 10^exponent`, where `mantissa` is a `BigUint` (a little-endian `Vec<u32>` in base 10⁹). This gives arbitrary precision with no fixed width.
- **`BigUint`** implements the needed big-integer primitives: comparison, addition, subtraction (assuming `self ≥ other`), multiplication, and `mul_u32`/`mul_add_u32` used while parsing.
- **Comparison** aligns both operands to a common exponent (multiplying the mantissa by 10 for each exponent step), then compares magnitudes and applies sign logic. This makes `1.5` and `1.50` compare equal.
- **Arithmetic:** `Add`/`Sub` align exponents and add/subtract magnitudes with sign handling; `Mul` multiplies mantissas and adds exponents. All results are normalized (trailing zeros stripped, `-0` becomes `0`).
- **Parsing** handles optional sign, integer/fractional parts, and scientific notation (`e`/`E`), returning `None` for malformed input.
- Implemented `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Add`, `Sub`, `Mul` so the type behaves like a number.