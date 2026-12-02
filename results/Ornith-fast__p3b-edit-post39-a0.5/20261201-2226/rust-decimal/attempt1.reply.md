Looking at this task, I need to implement an arbitrary-precision `Decimal` using only standard library features.

My design:
- Store each decimal as `sign` (bool), `digits` (big-endian significant digits, no leading zeros, empty = zero), and `scale` (number of fractional digits).
- Implement grade-school addition/subtraction/multiplication directly on the digit vectors.
- Handle alignment by padding with trailing zeros (which multiplies the mantissa by 10 while increasing scale, preserving value).

Let me write the complete implementation:

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as:
/// - `sign`: whether the value is negative (zero is always stored as positive)
/// - `digits`: the significant digits, most-significant first, with no leading zeros
///   (an empty vector represents zero)
/// - `scale`: the number of digits after the decimal point
///
/// The represented value is `sign * (digits as integer) * 10^(-scale)`.
pub struct Decimal {
    sign: bool,
    digits: Vec<u8>,
    scale: usize,
}

impl Decimal {
    /// Create a decimal from a string, returning `None` if the string is not a
    /// valid representation of a decimal number.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }

        let mut idx = 0usize;
        let mut negative = false;
        if bytes[idx] == b'+' || bytes[idx] == b'-' {
            negative = bytes[idx] == b'-';
            idx += 1;
        }
        if idx >= bytes.len() {
            // Sign with no digits following.
            return None;
        }

        // Count decimal points; there may be at most one.
        let dot_count = bytes[idx..].iter().filter(|&&b| b == b'.').count();
        if dot_count > 1 {
            return None;
        }

        let dot_rel = bytes[idx..]
            .iter()
            .position(|&b| b == b'.')
            .map(|p| idx + p);

        let int_end = dot_rel.unwrap_or(bytes.len());
        let int_str = &input[idx..int_end];
        let frac_str = match dot_rel {
            Some(dp) => &input[dp + 1..],
            None => "",
        };

        // Both parts must contain only ASCII digits, and at least one digit total.
        if int_str.is_empty() && frac_str.is_empty() {
            return None;
        }
        if !int_str.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if !frac_str.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }

        let mut digits_str = String::with_capacity(int_str.len() + frac_str.len());
        digits_str.push_str(int_str);
        digits_str.push_str(frac_str);

        let scale = frac_str.len();

        let mut digits: Vec<u8> = digits_str.bytes().map(|b| b - b'0').collect();
        // Trim leading zeros.
        while matches!(digits.first(), Some(&0)) {
            digits.remove(0);
        }

        if digits.is_empty() {
            // The value is zero; normalize sign and scale.
            return Some(Decimal {
                sign: false,
                digits: vec![],
                scale: 0,
            });
        }

        Some(Decimal {
            sign: negative,
            digits,
            scale,
        })
    }

    /// Build a decimal from raw parts, normalizing leading zeros and zero values.
    fn from_parts(sign: bool, mut digits: Vec<u8>, scale: usize) -> Decimal {
        while matches!(digits.first(), Some(&0)) {
            digits.remove(0);
        }
        if digits.is_empty() {
            return Decimal {
                sign: false,
                digits: vec![],
                scale: 0,
            };
        }
        Decimal {
            sign,
            digits,
            scale,
        }
    }

    /// Whether the value is negative.
    fn is_negative(&self) -> bool {
        self.sign && !self.digits.is_empty()
    }

    /// Whether the value is zero.
    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// Return the mantissa (significant digits) scaled so that it has `target_scale`
    /// fractional digits. This preserves the value by appending zeros (least
    /// significant) as the scale grows.
    fn scaled_mantissa(&self, target_scale: usize) -> Vec<u8> {
        let mut d = self.digits.clone();
        let mut s = self.scale;
        while s < target_scale {
            d.push(0);
            s += 1;
        }
        d
    }

    /// Signed addition of two decimals sharing a common scale.
    fn signed_add(
        self_sign: bool,
        a: &[u8],
        other_sign: bool,
        b: &[u8],
        scale: usize,
    ) -> (bool, Vec<u8>) {
        if self_sign == other_sign {
            (self_sign, add_mantissas(a, b))
        } else {
            match compare_mantissas(a, b) {
                Ordering::Equal => (false, vec![]),
                Ordering::Greater => (self_sign, sub_mantissas(a, b)),
                Ordering::Less => (other_sign, sub_mantissas(b, a)),
            }
        }
    }
}

/// Compare two non-negative integers given as big-endian digit vectors,
/// ignoring leading zeros.
fn compare_mantissas(a: &[u8], b: &[u8]) -> Ordering {
    let mut i = 0;
    while i < a.len() && a[i] == 0 {
        i += 1;
    }
    let mut j = 0;
    while j < b.len() && b[j] == 0 {
        j += 1;
    }
    let al = a.len() - i;
    let bl = b.len() - j;
    if al != bl {
        return al.cmp(&bl);
    }
    while i < a.len() {
        let c = a[i].cmp(&b[j]);
        if c != Ordering::Equal {
            return c;
        }
        i += 1;
        j += 1;
    }
    Ordering::Equal
}

/// Add two non-negative integers given as big-endian digit vectors.
fn add_mantissas(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u32;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 || j > 0 || carry > 0 {
        i -= 1;
        j -= 1;
        let da = if i < a.len() { a[i] as u32 } else { 0 };
        let db = if j < b.len() { b[j] as u32 } else { 0 };
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
    }
    result.reverse();
    result
}

/// Subtract non-negative integer `b` from non-negative integer `a`, assuming
/// `a >= b`. Result is given as big-endian digit vectors with no leading zeros.
fn sub_mantissas(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len());
    let mut borrow = 0i32;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 {
        i -= 1;
        j -= 1;
        let da = a[i] as i32;
        let db = if j < b.len() { b[j] as i32 } else { 0 };
        let mut d = da - db - borrow;
        if d < 0 {
            d += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(d as u8);
    }
    result.reverse();
    while matches!(result.first(), Some(&0)) {
        result.remove(0);
    }
    result
}

/// Multiply two non-negative integers given as big-endian digit vectors.
fn mul_mantissas(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut acc = vec![0u32; a.len() + b.len()];
    for (i, &da) in a.iter().enumerate() {
        let mut carry = 0u32;
        for (j, &db) in b.iter().enumerate() {
            let cur = acc[i + j] + (da as u32) * (db as u32) + carry;
            acc[i + j] = cur % 10;
            carry = cur / 10;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = acc[k] + carry;
            acc[k] = cur % 10;
            carry = cur / 10;
            k += 1;
        }
    }
    let mut result: Vec<u8> = acc.iter().map(|&x| x as u8).collect();
    while matches!(result.first(), Some(&0)) {
        result.remove(0);
    }
    result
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
        let scale = self.scale.max(other.scale);
        let a = self.scaled_mantissa(scale);
        let b = other.scaled_mantissa(scale);
        match (self.is_negative(), other.is_negative()) {
            (false, false) => compare_mantissas(&a, &b),
            (true, true) => compare_mantissas(&b, &a).reverse(),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Decimal) -> Decimal {
        let scale = self.scale.max(rhs.scale);
        let a = self.scaled_mantissa(scale);
        let b = rhs.scaled_mantissa(scale);
        let (sign, digits) =
            Decimal::signed_add(self.is_negative(), &a, rhs.is_negative(), &b, scale);
        Decimal::from_parts(sign, digits, scale)
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Decimal) -> Decimal {
        let neg_rhs = Decimal {
            sign: !rhs.sign,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self.add(neg_rhs)
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = self.is_negative() != rhs.is_negative();
        let digits = mul_mantissas(&self.digits, &rhs.digits);
        let scale = self.scale + rhs.scale;
        Decimal::from_parts(sign, digits, scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_negative() {
            write!(f, "-")?;
        }
        if self.digits.is_empty() {
            return write!(f, "0");
        }
        let d = &self.digits;
        if self.scale == 0 {
            for &x in d {
                write!(f, "{}", x)?;
            }
        } else if self.scale >= d.len() {
            write!(f, "0.")?;
            for _ in 0..(self.scale - d.len()) {
                write!(f, "0")?;
            }
            for &x in d {
                write!(f, "{}", x)?;
            }
        } else {
            for (i, &x) in d.iter().enumerate() {
                if i == self.scale {
                    write!(f, ".")?;
                }
                write!(f, "{}", x)?;
            }
        }
        Ok(())
    }
}
```

Cargo.toml (unchanged, but shown for completeness):

Cargo.toml
```
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

Key design points:
- **Representation**: `sign` + big-endian `digits` + `scale`. This keeps exact values with arbitrary precision.
- **Parsing** (`try_from`): validates signs, at most one decimal point, digit-only content, and normalizes leading zeros. Invalid input returns `None`.
- **Alignment**: addition/subtraction pad the smaller-scale operand with trailing zeros to match the larger scale, preserving the value.
- **Arithmetic** on digit vectors: grade-school `add`, `sub` (with borrow, assuming `a >= b`), and `mul` (with a `u32` accumulator).
- **Ordering/equality**: align scales, compare magnitudes, then apply sign rules — giving a proper total order.
- Negative zero is normalized to positive zero via `from_parts`, so `-0.0 == 0.0`.