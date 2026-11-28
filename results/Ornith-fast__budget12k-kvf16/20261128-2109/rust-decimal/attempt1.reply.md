Looking at this task, I need to implement an arbitrary-precision `Decimal` that stores values exactly. My approach: represent each decimal as `sign × mantissa × 10^(-scale)` where the mantissa is a big integer (base-10 digits) and `scale` is the number of fractional digits. I'll normalize to canonical form (strip leading/trailing zeros) so equal values have identical internal representations.

Let me implement a small internal `BigUint` for non-negative big-integer arithmetic.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

/// Internal non-negative big integer, stored as base-10 digits in little-endian order.
/// Value 0 is represented by an empty digit vector.
struct BigUint {
    // digits[0] is the least significant digit; no leading (most-significant) zeros.
    digits: Vec<u8>,
}

impl BigUint {
    /// Build from a big-endian digit string (e.g. "123456").
    fn from_digits_be(digits_be: &[u8]) -> Self {
        let mut digits: Vec<u8> = digits_be.iter().map(|&d| d).collect();
        digits.reverse(); // store little-endian
        BigUint { digits }
    }

    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    fn cmp(&self, other: &BigUint) -> Ordering {
        match self.digits.len().cmp(&other.digits.len()) {
            Ordering::Less => Ordering::Less,
            Ordering::Greater => Ordering::Greater,
            Ordering::Equal => {
                for i in (0..self.digits.len()).rev() {
                    match self.digits[i].cmp(&other.digits[i]) {
                        Ordering::Equal => continue,
                        ord => return ord,
                    }
                }
                Ordering::Equal
            }
        }
    }

    fn add(&self, other: &BigUint) -> BigUint {
        let mut result: Vec<u8> = Vec::with_capacity(self.digits.len().max(other.digits.len()) + 1);
        let mut carry: u16 = 0;
        let len = self.digits.len().max(other.digits.len());
        for i in 0..len {
            let a = if i < self.digits.len() { self.digits[i] as u16 } else { 0 };
            let b = if i < other.digits.len() { other.digits[i] as u16 } else { 0 };
            let sum = a + b + carry;
            result.push((sum % 10) as u8);
            carry = sum / 10;
        }
        if carry > 0 {
            result.push(carry as u8);
        }
        BigUint { digits: result }
    }

    /// Compute self - other. Requires self >= other.
    fn sub(&self, other: &BigUint) -> BigUint {
        let mut result: Vec<u8> = Vec::with_capacity(self.digits.len());
        let mut borrow: i16 = 0;
        for i in 0..self.digits.len() {
            let a = self.digits[i] as i16;
            let b = if i < other.digits.len() { other.digits[i] as i16 } else { 0 };
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 10;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u8);
        }
        // strip leading (most-significant, at end) zeros
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigUint { digits: result }
    }

    fn mul(&self, other: &BigUint) -> BigUint {
        if self.is_zero() || other.is_zero() {
            return BigUint { digits: Vec::new() };
        }
        let mut result = vec![0u8; self.digits.len() + other.digits.len()];
        for (i, &a) in self.digits.iter().enumerate() {
            let mut carry: u16 = 0;
            for (j, &b) in other.digits.iter().enumerate() {
                let cur = result[i + j] as u16 + a as u16 * b as u16 + carry;
                result[i + j] = (cur % 10) as u8;
                carry = cur / 10;
            }
            let mut k = i + other.digits.len();
            while carry > 0 {
                let cur = result[k] as u16 + carry;
                result[k] = (cur % 10) as u8;
                carry = cur / 10;
                k += 1;
            }
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigUint { digits: result }
    }
}

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as `sign * magnitude * 10^(-scale)`, normalized so that
/// equal values share an identical representation (no leading zeros in the
/// mantissa, and trailing zeros removed along with their scale).
pub struct Decimal {
    magnitude: BigUint,
    scale: u32,
    is_negative: bool,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0;
        let mut is_negative = false;

        if idx < bytes.len() {
            match bytes[idx] {
                b'+' => idx += 1,
                b'-' => {
                    is_negative = true;
                    idx += 1;
                }
                _ => {}
            }
        }
        if idx >= bytes.len() {
            return None;
        }

        let mut digit_values: Vec<u8> = Vec::new(); // big-endian digit values
        let mut scale: u32 = 0;
        let mut seen_dot = false;
        let mut any_digit = false;

        while idx < bytes.len() {
            match bytes[idx] {
                b'.' => {
                    if seen_dot {
                        return None;
                    }
                    seen_dot = true;
                    idx += 1;
                }
                b'0'..=b'9' => {
                    any_digit = true;
                    if seen_dot {
                        scale += 1;
                    }
                    digit_values.push(bytes[idx] - b'0');
                    idx += 1;
                }
                _ => return None,
            }
        }

        if !any_digit {
            return None;
        }

        let mut magnitude = BigUint::from_digits_be(&digit_values);
        let mut decimal = Decimal {
            magnitude,
            scale,
            is_negative,
        };
        decimal.normalize();
        if decimal.magnitude.is_zero() {
            decimal.is_negative = false;
        }
        Some(decimal)
    }

    /// Normalize to canonical form: strip leading zeros, strip trailing zeros
    /// (reducing scale), and canonicalize zero.
    fn normalize(&mut self) {
        // Strip leading (most-significant, at end) zeros.
        while self.magnitude.digits.len() > 1 && *self.magnitude.digits.last().unwrap() == 0 {
            self.magnitude.digits.pop();
        }
        // Strip trailing (least-significant, at front) zeros, reducing scale.
        while self.magnitude.digits.first() == Some(&0) && self.scale > 0 {
            self.magnitude.digits.remove(0);
            self.scale -= 1;
        }
        if self.magnitude.is_zero() {
            self.scale = 0;
        }
    }

    /// Return the magnitude scaled up so its scale equals `target_scale`.
    fn scaled_magnitude(&self, target_scale: u32) -> BigUint {
        if self.scale >= target_scale {
            self.magnitude.clone()
        } else {
            let diff = (target_scale - self.scale) as usize;
            let mut digits = vec![0u8; diff];
            digits.extend_from_slice(&self.magnitude.digits);
            BigUint { digits }
        }
    }

    fn partial_cmp_internal(&self, other: &Decimal) -> Option<Ordering> {
        if self.is_negative != other.is_negative {
            // Zero is never negative, so this is unambiguous.
            return if self.is_negative {
                Some(Ordering::Less)
            } else {
                Some(Ordering::Greater)
            };
        }
        let scale = self.scale.max(other.scale);
        let a = self.scaled_magnitude(scale);
        let b = other.scaled_magnitude(scale);
        let ord = a.cmp(&b);
        Some(if self.is_negative { ord.reverse() } else { ord })
    }

    fn add_internal(&self, other: &Decimal) -> Decimal {
        if self.is_negative != other.is_negative {
            let scale = self.scale.max(other.scale);
            let a = self.scaled_magnitude(scale);
            let b = other.scaled_magnitude(scale);
            match a.cmp(&b) {
                Ordering::Less => {
                    let mut result = Decimal {
                        magnitude: b.sub(&a),
                        scale,
                        is_negative: other.is_negative,
                    };
                    result.normalize();
                    result
                }
                Ordering::Greater => {
                    let mut result = Decimal {
                        magnitude: a.sub(&b),
                        scale,
                        is_negative: self.is_negative,
                    };
                    result.normalize();
                    result
                }
                Ordering::Equal => Decimal {
                    magnitude: BigUint { digits: Vec::new() },
                    scale: 0,
                    is_negative: false,
                },
            }
        } else {
            let scale = self.scale.max(other.scale);
            let a = self.scaled_magnitude(scale);
            let b = other.scaled_magnitude(scale);
            let mut result = Decimal {
                magnitude: a.add(&b),
                scale,
                is_negative: self.is_negative,
            };
            result.normalize();
            result
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        self.add_internal(&rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            magnitude: rhs.magnitude.clone(),
            scale: rhs.scale,
            is_negative: !rhs.is_negative,
        };
        self.add_internal(&negated)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let mut result = Decimal {
            magnitude: self.magnitude.mul(&rhs.magnitude),
            scale: self.scale + rhs.scale,
            is_negative: self.is_negative != rhs.is_negative,
        };
        result.normalize();
        result
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp_internal(other) == Some(Ordering::Equal)
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.partial_cmp_internal(other)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp_internal(other).unwrap()
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_negative && !self.magnitude.is_zero() {
            write!(f, "-")?;
        }
        let be: Vec<u8> = self.magnitude.digits.iter().rev().cloned().collect();
        if be.is_empty() {
            write!(f, "0")?;
        } else if self.scale == 0 {
            for d in &be {
                write!(f, "{}", d)?;
            }
        } else {
            let n = be.len();
            if n <= self.scale as usize {
                write!(f, "0.")?;
                for _ in 0..(self.scale as usize - n) {
                    write!(f, "0")?;
                }
                for d in &be {
                    write!(f, "{}", d)?;
                }
            } else {
                let split = n - self.scale as usize;
                for d in &be[..split] {
                    write!(f, "{}", d)?;
                }
                write!(f, ".")?;
                for d in &be[split..] {
                    write!(f, "{}", d)?;
                }
            }
        }
        Ok(())
    }
}

impl std::str::FromStr for Decimal {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::try_from(s).ok_or(())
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

I implemented everything from scratch (no external crates). Key design points:

- **Representation**: each `Decimal` is `sign × mantissa × 10^(-scale)`, where the mantissa is a big integer stored as little-endian base-10 digits in a private `BigUint` helper.
- **Normalization**: I strip leading zeros and trailing zeros (reducing `scale`) so that values like `0.3`, `0.30`, and `3/10` all collapse to the same internal form, making `Eq`/comparison exact. Zero is canonicalized to an empty mantissa.
- **Arithmetic**: addition/subtraction align scales (padding the smaller one with least-significant zeros) then operate on the big integers; multiplication adds scales and multiplies mantissas.
- **Traits**: `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Add`, `Sub`, `Mul`, plus `Display` and `FromStr` for convenience. Subtraction is built on addition by negating the sign. Division is intentionally omitted per the task.

This makes the famous `0.1 + 0.2 == 0.3` hold exactly, since both sides normalize to mantissa `3` with scale `1`.