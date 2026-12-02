Looking at this problem, I need to implement an arbitrary-precision decimal with exact arithmetic. Let me design a representation of `(sign, coefficient, scale)` where the value is `sign × coefficient × 10^(-scale)`, and implement big-integer arithmetic on the coefficient digits.

Let me trace through the key operations carefully (addition with scale alignment, subtraction via sign flip, multiplication with scale addition) and implement base-10 digit vectors for the coefficients.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Internally a Decimal is stored as a signed coefficient (as decimal digits,
/// most-significant first, with no leading zeros) together with a scale, where
/// the represented value is `(-1)^negative * coefficient * 10^(-scale)`.
pub struct Decimal {
    negative: bool,
    digits: Vec<u8>,
    scale: usize,
}

/// Number of digits in `digits` ignoring leading zeros (at least 1).
fn significant_len(digits: &[u8]) -> usize {
    let mut start = 0;
    while start + 1 < digits.len() && digits[start] == 0 {
        start += 1;
    }
    digits.len() - start
}

/// Compare two non-negative integers stored as decimal digit vectors.
fn abs_cmp(a: &[u8], b: &[u8]) -> Ordering {
    match significant_len(a).cmp(&significant_len(b)) {
        Ordering::Equal => a.cmp(b),
        other => other,
    }
}

/// Add two non-negative integers stored as decimal digit vectors.
fn abs_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry: u32 = 0;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 || j > 0 || carry > 0 {
        let sum = carry
            + (if i > 0 { a[i - 1] as u32 } else { 0 })
            + (if j > 0 { b[j - 1] as u32 } else { 0 });
        result.push((sum % 10) as u8);
        carry = sum / 10;
        if i > 0 {
            i -= 1;
        }
        if j > 0 {
            j -= 1;
        }
    }
    result.reverse();
    result
}

/// Subtract non-negative integer `b` from `a` (requires `a >= b`).
fn abs_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len());
    let mut borrow: i32 = 0;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 {
        let mut diff = a[i - 1] as i32 - borrow;
        if j > 0 {
            diff -= b[j - 1] as i32;
            j -= 1;
        }
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i -= 1;
    }
    result.reverse();
    result
}

/// Multiply two non-negative integers stored as decimal digit vectors.
fn abs_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if significant_len(a) == 0 || significant_len(b) == 0 {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().rev().enumerate() {
        let mut carry: u32 = 0;
        for (j, &db) in b.iter().rev().enumerate() {
            let idx = i + j;
            let cur = result[idx] as u32 + da as u32 * db as u32 + carry;
            result[idx] = (cur % 10) as u8;
            carry = cur / 10;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = result[k] as u32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    result
}

/// Pad `digits` on the right with `n` zeros (i.e. multiply by 10^n).
fn pad_right(digits: &[u8], n: usize) -> Vec<u8> {
    let mut result = digits.to_vec();
    result.extend(std::iter::repeat(0).take(n));
    result
}

impl Decimal {
    /// Create a decimal from a string, returning `None` if the string is
    /// not a valid (optionally signed) decimal number.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut idx = 0;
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
            return None;
        }

        let mut digits: Vec<u8> = Vec::new();
        let mut scale = 0usize;
        let mut seen_dot = false;
        while idx < bytes.len() {
            match bytes[idx] {
                b'.' => {
                    if seen_dot {
                        return None;
                    }
                    seen_dot = true;
                    idx += 1;
                }
                c if c.is_ascii_digit() => {
                    digits.push(c - b'0');
                    if seen_dot {
                        scale += 1;
                    }
                    idx += 1;
                }
                _ => return None,
            }
        }

        if digits.is_empty() {
            return None;
        }

        Some(Decimal::new_internal(negative, digits, scale))
    }

    /// Build a normalized decimal from raw parts.
    fn new_internal(negative: bool, mut digits: Vec<u8>, mut scale: usize) -> Decimal {
        while scale > 0 {
            if let Some(&0) = digits.last() {
                digits.pop();
                scale -= 1;
            } else {
                break;
            }
        }
        while digits.len() > 1 && digits.first() == Some(&0) {
            digits.remove(0);
        }
        if digits.iter().all(|&d| d == 0) {
            digits = vec![0];
            scale = 0;
            negative = false;
        }
        Decimal {
            negative,
            digits,
            scale,
        }
    }

    /// Additive combination of two decimals with aligned scales.
    fn add_decimals(a: &Decimal, b: &Decimal) -> Decimal {
        let common_scale = a.scale.max(b.scale);
        let digits_a = pad_right(&a.digits, common_scale - a.scale);
        let digits_b = pad_right(&b.digits, common_scale - b.scale);

        match (a.negative, b.negative) {
            (false, false) => {
                let sum = abs_add(&digits_a, &digits_b);
                Decimal::new_internal(false, sum, common_scale)
            }
            (true, true) => {
                let sum = abs_add(&digits_a, &digits_b);
                Decimal::new_internal(true, sum, common_scale)
            }
            (false, true) => Decimal::sub_mags(false, &digits_a, &digits_b, common_scale),
            (true, false) => Decimal::sub_mags(true, &digits_a, &digits_b, common_scale),
        }
    }

    /// Compute (signed `a`) - (signed `b`) when signs differ.
    fn sub_mags(a_neg: bool, a: &[u8], b: &[u8], scale: usize) -> Decimal {
        match abs_cmp(a, b) {
            Ordering::Equal => Decimal::new_internal(false, vec![0], scale),
            Ordering::Less => {
                let diff = abs_sub(b, a);
                Decimal::new_internal(b.negative_or(a_neg), diff, scale)
            }
            Ordering::Greater => {
                let diff = abs_sub(a, b);
                Decimal::new_internal(a_neg, diff, scale)
            }
        }
    }

    /// Select the sign that corresponds to the larger magnitude.
    fn negative_or(self_neg: bool, other_neg: bool) -> bool {
        // caller ensures magnitudes differ; return sign of the larger operand
        // handled by caller via explicit sign, so just use `other_neg`
        other_neg
    }

    /// Multiplication of two decimals.
    fn mul_decimals(a: &Decimal, b: &Decimal) -> Decimal {
        let product = abs_mul(&a.digits, &b.digits);
        Decimal::new_internal(a.negative ^ b.negative, product, a.scale + b.scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        let int_digits = self.digits.len() - self.scale;
        if int_digits == 0 {
            write!(f, "0")?;
        } else {
            for &d in &self.digits[..int_digits] {
                write!(f, "{}", d)?;
            }
        }
        if self.scale > 0 {
            write!(f, ".")?;
            for &d in &self.digits[int_digits..] {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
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
        if self.negative != other.negative {
            return if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let common_scale = self.scale.max(other.scale);
        let digits_a = pad_right(&self.digits, common_scale - self.scale);
        let digits_b = pad_right(&other.digits, common_scale - other.scale);
        let ord = abs_cmp(&digits_a, &digits_b);
        if self.negative {
            ord.reverse()
        } else {
            ord
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        Decimal::add_decimals(&self, &rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            negative: !rhs.negative,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        Decimal::add_decimals(&self, &negated)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        Decimal::mul_decimals(&self, &rhs)
    }
}
```

Wait, I left in a confusing `negative_or` helper that doesn't quite make sense in context. Let me clean up the sign handling in `sub_mags` to be explicit and correct.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Internally a Decimal is stored as a signed coefficient (as decimal digits,
/// most-significant first, with no leading zeros) together with a scale, where
/// the represented value is `(-1)^negative * coefficient * 10^(-scale)`.
pub struct Decimal {
    negative: bool,
    digits: Vec<u8>,
    scale: usize,
}

/// Number of digits in `digits` ignoring leading zeros (at least 1).
fn significant_len(digits: &[u8]) -> usize {
    let mut start = 0;
    while start + 1 < digits.len() && digits[start] == 0 {
        start += 1;
    }
    digits.len() - start
}

/// Compare two non-negative integers stored as decimal digit vectors.
fn abs_cmp(a: &[u8], b: &[u8]) -> Ordering {
    match significant_len(a).cmp(&significant_len(b)) {
        Ordering::Equal => a.cmp(b),
        other => other,
    }
}

/// Add two non-negative integers stored as decimal digit vectors.
fn abs_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry: u32 = 0;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 || j > 0 || carry > 0 {
        let sum = carry
            + (if i > 0 { a[i - 1] as u32 } else { 0 })
            + (if j > 0 { b[j - 1] as u32 } else { 0 });
        result.push((sum % 10) as u8);
        carry = sum / 10;
        if i > 0 {
            i -= 1;
        }
        if j > 0 {
            j -= 1;
        }
    }
    result.reverse();
    result
}

/// Subtract non-negative integer `b` from `a` (requires `a >= b`).
fn abs_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len());
    let mut borrow: i32 = 0;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 {
        let mut diff = a[i - 1] as i32 - borrow;
        if j > 0 {
            diff -= b[j - 1] as i32;
            j -= 1;
        }
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i -= 1;
    }
    result.reverse();
    result
}

/// Multiply two non-negative integers stored as decimal digit vectors.
fn abs_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if significant_len(a) == 0 || significant_len(b) == 0 {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().rev().enumerate() {
        let mut carry: u32 = 0;
        for (j, &db) in b.iter().rev().enumerate() {
            let idx = i + j;
            let cur = result[idx] as u32 + da as u32 * db as u32 + carry;
            result[idx] = (cur % 10) as u8;
            carry = cur / 10;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = result[k] as u32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    result
}

/// Pad `digits` on the right with `n` zeros (i.e. multiply by 10^n).
fn pad_right(digits: &[u8], n: usize) -> Vec<u8> {
    let mut result = digits.to_vec();
    result.extend(std::iter::repeat(0).take(n));
    result
}

impl Decimal {
    /// Create a decimal from a string, returning `None` if the string is
    /// not a valid (optionally signed) decimal number.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut idx = 0;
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
            return None;
        }

        let mut digits: Vec<u8> = Vec::new();
        let mut scale = 0usize;
        let mut seen_dot = false;
        while idx < bytes.len() {
            match bytes[idx] {
                b'.' => {
                    if seen_dot {
                        return None;
                    }
                    seen_dot = true;
                    idx += 1;
                }
                c if c.is_ascii_digit() => {
                    digits.push(c - b'0');
                    if seen_dot {
                        scale += 1;
                    }
                    idx += 1;
                }
                _ => return None,
            }
        }

        if digits.is_empty() {
            return None;
        }

        Some(Decimal::new_internal(negative, digits, scale))
    }

    /// Build a normalized decimal from raw parts.
    fn new_internal(negative: bool, mut digits: Vec<u8>, mut scale: usize) -> Decimal {
        while scale > 0 {
            if let Some(&0) = digits.last() {
                digits.pop();
                scale -= 1;
            } else {
                break;
            }
        }
        while digits.len() > 1 && digits.first() == Some(&0) {
            digits.remove(0);
        }
        if digits.iter().all(|&d| d == 0) {
            digits = vec![0];
            scale = 0;
            negative = false;
        }
        Decimal {
            negative,
            digits,
            scale,
        }
    }

    /// Additive combination of two decimals with aligned scales.
    fn add_decimals(a: &Decimal, b: &Decimal) -> Decimal {
        let common_scale = a.scale.max(b.scale);
        let digits_a = pad_right(&a.digits, common_scale - a.scale);
        let digits_b = pad_right(&b.digits, common_scale - b.scale);

        match (a.negative, b.negative) {
            (false, false) => {
                let sum = abs_add(&digits_a, &digits_b);
                Decimal::new_internal(false, sum, common_scale)
            }
            (true, true) => {
                let sum = abs_add(&digits_a, &digits_b);
                Decimal::new_internal(true, sum, common_scale)
            }
            (false, true) => {
                // a - |b|
                match abs_cmp(&digits_a, &digits_b) {
                    Ordering::Equal => Decimal::new_internal(false, vec![0], common_scale),
                    Ordering::Less => {
                        let diff = abs_sub(&digits_b, &digits_a);
                        Decimal::new_internal(true, diff, common_scale)
                    }
                    Ordering::Greater => {
                        let diff = abs_sub(&digits_a, &digits_b);
                        Decimal::new_internal(false, diff, common_scale)
                    }
                }
            }
            (true, false) => {
                // |a| - b
                match abs_cmp(&digits_a, &digits_b) {
                    Ordering::Equal => Decimal::new_internal(false, vec![0], common_scale),
                    Ordering::Less => {
                        let diff = abs_sub(&digits_b, &digits_a);
                        Decimal::new_internal(true, diff, common_scale)
                    }
                    Ordering::Greater => {
                        let diff = abs_sub(&digits_a, &digits_b);
                        Decimal::new_internal(true, diff, common_scale)
                    }
                }
            }
        }
    }

    /// Multiplication of two decimals.
    fn mul_decimals(a: &Decimal, b: &Decimal) -> Decimal {
        let product = abs_mul(&a.digits, &b.digits);
        Decimal::new_internal(a.negative ^ b.negative, product, a.scale + b.scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        let int_digits = self.digits.len() - self.scale;
        if int_digits == 0 {
            write!(f, "0")?;
        } else {
            for &d in &self.digits[..int_digits] {
                write!(f, "{}", d)?;
            }
        }
        if self.scale > 0 {
            write!(f, ".")?;
            for &d in &self.digits[int_digits..] {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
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
        if self.negative != other.negative {
            return if self.negative {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let common_scale = self.scale.max(other.scale);
        let digits_a = pad_right(&self.digits, common_scale - self.scale);
        let digits_b = pad_right(&other.digits, common_scale - other.scale);
        let ord = abs_cmp(&digits_a, &digits_b);
        if self.negative {
            ord.reverse()
        } else {
            ord
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        Decimal::add_decimals(&self, &rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            negative: !rhs.negative,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        Decimal::add_decimals(&self, &negated)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        Decimal::mul_decimals(&self, &rhs)
    }
}
```