Looking at this problem, I need to implement an arbitrary-precision decimal that stores a signed mantissa (as a big integer) plus a scale (number of fractional digits), then implement the arithmetic traits.

Let me design: `value = mantissa × 10^(-scale)`, where `mantissa` is stored little-endian as base-10 digits. I'll implement big-int add/sub/mul/compare helpers, normalize to canonical form (trim trailing zeros), and implement all required traits.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::str::FromStr;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// The value is represented as `mantissa * 10^(-scale)`, where `mantissa`
/// is the absolute value stored little-endian as base-10 digits
/// (`digits[0]` is the least significant digit). `scale` is the number of
/// digits after the decimal point.
pub struct Decimal {
    /// `true` if the number is negative.
    sign: bool,
    /// Absolute value of the mantissa, little-endian, no leading zeros
    /// (except the single-element `vec![0]` representing zero).
    digits: Vec<u8>,
    /// Number of fractional digits.
    scale: usize,
}

impl Decimal {
    /// Create a new decimal from a string such as `"1.23"` or `"-0.001"`.
    /// Returns `None` if the string is not a valid decimal number.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }

        let bytes = s.as_bytes();
        let mut i = 0;
        let mut sign = false;
        match bytes[i] {
            b'+' => i += 1,
            b'-' => {
                sign = true;
                i += 1;
            }
            _ => {}
        }
        if i >= bytes.len() {
            return None;
        }

        // Collect significant digits (big-endian order) and count fractional digits.
        let mut digits: Vec<u8> = Vec::new();
        let mut scale: usize = 0;
        let mut dot_seen = false;
        let mut any_digit = false;

        while i < bytes.len() {
            let b = bytes[i];
            if b == b'.' {
                if dot_seen {
                    return None; // more than one decimal point
                }
                dot_seen = true;
                i += 1;
            } else if b.is_ascii_digit() {
                any_digit = true;
                digits.push(b - b'0');
                if dot_seen {
                    scale += 1;
                }
                i += 1;
            } else {
                return None; // invalid character
            }
        }

        if !any_digit {
            return None;
        }

        // Strip leading zeros (they don't affect the integer value).
        while digits.len() > 1 && digits[0] == 0 {
            digits.remove(0);
        }

        // Strip trailing zeros, but only while they correspond to fractional
        // digits (i.e. while scale > 0).
        while scale > 0 && digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
            scale -= 1;
        }

        // Normalize zero.
        if digits[0] == 0 {
            return Some(Decimal {
                sign: false,
                digits: vec![0],
                scale: 0,
            });
        }

        // Convert to little-endian representation.
        digits.reverse();
        Some(Decimal { sign, digits, scale })
    }

    /// Ensure the representation is canonical: no leading zeros, and zero is
    /// stored as `vec![0]` with scale 0.
    fn normalize(digits: &mut Vec<u8>, scale: &mut usize) {
        while *scale > 0 && digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
            *scale -= 1;
        }
        if digits.len() == 1 && digits[0] == 0 {
            *scale = 0;
        }
    }
}

// --- Big integer helpers (little-endian, base 10, absolute values) ---

fn cmp_abs(a: &[u8], b: &[u8]) -> Ordering {
    if a.len() != b.len() {
        return if a.len() > b.len() {
            Ordering::Greater
        } else {
            Ordering::Less
        };
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return if a[i] > b[i] {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
    }
    Ordering::Equal
}

fn add_abs(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry: u8 = 0;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry
            + if i < a.len() { a[i] } else { 0 }
            + if i < b.len() { b[i] } else { 0 };
        result.push(sum % 10);
        carry = sum / 10;
        i += 1;
    }
    result
}

fn sub_abs(a: &[u8], b: &[u8]) -> Vec<u8> {
    // Assumes a >= b in absolute value.
    let mut result: Vec<u8> = Vec::with_capacity(a.len());
    let mut borrow: i32 = 0;
    let mut i = 0;
    while i < a.len() {
        let diff = a[i] as i32 - borrow - (if i < b.len() { b[i] } else { 0 }) as i32;
        if diff < 0 {
            result.push((diff + 10) as u8);
            borrow = 1;
        } else {
            result.push(diff as u8);
            borrow = 0;
        }
        i += 1;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

fn mul_abs(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; a.len() + b.len()];
    for (bi, &db) in b.iter().enumerate() {
        let mut carry: u8 = 0;
        for (ai, &da) in a.iter().enumerate() {
            let cur = result[ai + bi] as u32 + da as u32 * db as u32 + carry as u32;
            result[ai + bi] = (cur % 10) as u8;
            carry = (cur / 10) as u8;
        }
        if carry > 0 {
            result[a.len() + bi] += carry;
        }
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

/// Represent both magnitudes with the same (larger) scale.
fn common_scale(a: &Decimal, b: &Decimal) -> (Vec<u8>, Vec<u8>, usize) {
    if a.scale == b.scale {
        (a.digits.clone(), b.digits.clone(), a.scale)
    } else if a.scale > b.scale {
        let mut bd = b.digits.clone();
        for _ in 0..(a.scale - b.scale) {
            bd.push(0);
        }
        (a.digits.clone(), bd, a.scale)
    } else {
        let mut ad = a.digits.clone();
        for _ in 0..(b.scale - a.scale) {
            ad.push(0);
        }
        (ad, b.digits.clone(), b.scale)
    }
}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Decimal) -> Decimal {
        if self.sign == rhs.sign {
            let (ma, mb, s) = common_scale(&self, &rhs);
            let mut mag = add_abs(&ma, &mb);
            let mut scale = s;
            Decimal::normalize(&mut mag, &mut scale);
            Decimal {
                sign: self.sign,
                digits: mag,
                scale,
            }
        } else {
            let (ma, mb, s) = common_scale(&self, &rhs);
            match cmp_abs(&ma, &mb) {
                Ordering::Equal => Decimal {
                    sign: false,
                    digits: vec![0],
                    scale: 0,
                },
                Ordering::Greater => {
                    let mut mag = sub_abs(&ma, &mb);
                    let mut scale = s;
                    Decimal::normalize(&mut mag, &mut scale);
                    Decimal {
                        sign: self.sign,
                        digits: mag,
                        scale,
                    }
                }
                Ordering::Less => {
                    let mut mag = sub_abs(&mb, &ma);
                    let mut scale = s;
                    Decimal::normalize(&mut mag, &mut scale);
                    Decimal {
                        sign: rhs.sign,
                        digits: mag,
                        scale,
                    }
                }
            }
        }
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Decimal) -> Decimal {
        let mut neg = rhs;
        neg.sign = !neg.sign;
        self + neg
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = self.sign != rhs.sign;
        let mag = mul_abs(&self.digits, &rhs.digits);
        let mut scale = self.scale + rhs.scale;
        let mut m = mag;
        Decimal::normalize(&mut m, &mut scale);
        Decimal {
            sign,
            digits: m,
            scale,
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

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let (ma, mb, _) = common_scale(self, other);
        match cmp_abs(&ma, &mb) {
            Ordering::Equal => match (self.sign, other.sign) {
                (false, false) | (true, true) => Ordering::Equal,
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
            },
            Ordering::Greater => {
                if self.sign {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            Ordering::Less => {
                if self.sign {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
            }
        }
    }
}

impl FromStr for Decimal {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::try_from(s).ok_or(())
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign {
            write!(f, "-")?;
        }

        // Little-endian -> big-endian.
        let big: Vec<u8> = self.digits.iter().rev().copied().collect();

        if self.scale == 0 {
            for d in &big {
                write!(f, "{}", d)?;
            }
            return Ok(());
        }

        // Ensure at least one integer digit.
        let mut int_part: Vec<u8> = Vec::new();
        let mut frac_part: Vec<u8> = Vec::new();

        // Build fractional part of length `scale`.
        for k in 0..self.scale {
            let idx = self.digits.len() - 1 - k;
            let d = if idx >= 0 { self.digits[idx] } else { 0 };
            frac_part.push(d);
        }
        frac_part.reverse();

        // Build integer part from remaining digits.
        let int_digits = self.digits.len().saturating_sub(self.scale);
        for k in (0..int_digits).rev() {
            int_part.push(self.digits[k]);
        }
        if int_part.is_empty() {
            int_part.push(0);
        }

        for d in &int_part {
            write!(f, "{}", d)?;
        }
        write!(f, ".")?;
        for d in &frac_part {
            write!(f, "{}", d)?;
        }
        Ok(())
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

I implemented `Decimal` storing a signed little-endian base-10 mantissa plus a scale, with:

- **`try_from`** parses strings, validates characters, strips leading/trailing zeros for canonical form, and handles `-0` as zero.
- **Big-int helpers** (`cmp_abs`, `add_abs`, `sub_abs`, `mul_abs`) provide exact integer arithmetic without external crates.
- **`Add`/`Sub`/`Mul`** bring operands to a common scale (for add/sub) or add scales (for mul), then normalize.
- **`PartialEq`/`PartialOrd`/`Eq`/`Ord`** compare by common-scale magnitude combined with sign, giving a total order.
- **`FromStr`** and a `Display` impl round out the type.

This makes `0.1 + 0.2 == 0.3` hold exactly.