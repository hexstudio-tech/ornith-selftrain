I'll implement an arbitrary-precision `Decimal` type from scratch. My approach: represent each decimal as `(sign, significand, scale)` where the significand is a big integer stored as decimal digits, and scale is the number of fractional digits. I'll implement big-integer arithmetic manually.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as `sign * significand * 10^(-scale)`, where
/// `significand` is a non-negative big integer and `scale` is the number
/// of digits after the decimal point.
pub struct Decimal {
    neg: bool,
    significand: BigUint,
    scale: usize,
}

/// A non-negative big integer stored with decimal digits in little-endian order
/// (`digits[0]` is the least significant digit).
#[derive(Clone, Debug)]
struct BigUint {
    digits: Vec<u8>,
}

impl BigUint {
    /// Construct from a big-endian digit slice, removing leading zeros.
    fn from_be(digits_be: &[u8]) -> Self {
        let mut digits = Vec::with_capacity(digits_be.len());
        for &d in digits_be.iter().rev() {
            digits.push(d);
        }
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigUint { digits }
    }

    /// Returns true if the value is zero.
    fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == 0
    }

    /// Multiply by 10^power by appending `power` zero digits at the least
    /// significant end.
    fn mul_by_power_of_ten(&self, power: usize) -> BigUint {
        if power == 0 {
            return self.clone();
        }
        let mut digits = vec![0u8; power];
        digits.extend_from_slice(&self.digits);
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigUint { digits }
    }

    /// Add two non-negative integers.
    fn add(&self, other: &BigUint) -> BigUint {
        let mut result = Vec::new();
        let mut carry = 0u16;
        let max_len = self.digits.len().max(other.digits.len());
        for i in 0..max_len {
            let a = self.digits.get(i).copied().unwrap_or(0) as u16;
            let b = other.digits.get(i).copied().unwrap_or(0) as u16;
            let sum = a + b + carry;
            result.push((sum % 10) as u8);
            carry = sum / 10;
        }
        if carry > 0 {
            result.push(carry as u8);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigUint { digits: result }
    }

    /// Subtract: returns `self - other`. Assumes `self >= other`.
    fn sub(&self, other: &BigUint) -> BigUint {
        let mut result = Vec::new();
        let mut borrow = 0i16;
        let max_len = self.digits.len().max(other.digits.len());
        for i in 0..max_len {
            let a = self.digits.get(i).copied().unwrap_or(0) as i16;
            let b = other.digits.get(i).copied().unwrap_or(0) as i16;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 10;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u8);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigUint { digits: result }
    }

    /// Multiply two non-negative integers.
    fn mul(&self, other: &BigUint) -> BigUint {
        if self.is_zero() || other.is_zero() {
            return BigUint { digits: vec![0] };
        }
        let mut result = vec![0u8; self.digits.len() + other.digits.len()];
        for (i, &a) in self.digits.iter().enumerate() {
            let mut carry = 0u16;
            for (j, &b) in other.digits.iter().enumerate() {
                let cur = result[i + j] as u16 + a as u16 * b as u16 + carry as u16;
                result[i + j] = (cur % 10) as u8;
                carry = cur / 10;
            }
            let mut k = i + other.digits.len();
            while carry > 0 {
                let cur = result[k] as u16 + carry as u16;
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

    /// Compare two non-negative integers (no leading zeros expected).
    fn cmp(&self, other: &BigUint) -> Ordering {
        if self.digits.len() != other.digits.len() {
            return self.digits.len().cmp(&other.digits.len());
        }
        for i in (0..self.digits.len()).rev() {
            let a = self.digits[i];
            let b = other.digits[i];
            if a != b {
                return a.cmp(&b);
            }
        }
        Ordering::Equal
    }
}

impl Decimal {
    /// Create a new decimal from a string, returning `None` if the string is
    /// not a valid decimal number.
    ///
    /// Supports an optional leading sign, an optional decimal point, and an
    /// optional base-10 exponent (`e`/`E`).
    pub fn try_from(input: &str) -> Option<Decimal> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }

        let bytes = input.as_bytes();
        let mut i = 0;
        let mut neg = false;

        // Sign
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
            if bytes[i] == b'-' {
                neg = true;
            }
            i += 1;
        }

        // Integer part of the mantissa
        let mut sig_digits: Vec<u8> = Vec::new();
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            sig_digits.push(bytes[i] - b'0');
            i += 1;
        }

        // Fractional part of the mantissa
        let mut scale = 0i64;
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                sig_digits.push(bytes[i] - b'0');
                i += 1;
                scale += 1;
            }
        }

        // There must be at least one digit somewhere in the mantissa.
        if sig_digits.is_empty() {
            return None;
        }

        // Optional exponent
        if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
            i += 1;
            let mut exp_neg = false;
            if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
                if bytes[i] == b'-' {
                    exp_neg = true;
                }
                i += 1;
            }
            let exp_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let exp_str = &input[exp_start..i];
            if exp_str.is_empty() {
                return None;
            }
            let mut exponent: i64 = exp_str.parse().ok()?;
            if exp_neg {
                exponent = -exponent;
            }
            // value = significand * 10^(exponent - scale)
            scale -= exponent;
        }

        // Everything must have been consumed.
        if i != bytes.len() {
            return None;
        }

        // If scale < 0, append |scale| zeros and set scale to 0.
        if scale < 0 {
            for _ in 0..(-scale) {
                sig_digits.push(0);
            }
            scale = 0;
        }

        let significand = BigUint::from_be(&sig_digits);

        // Normalize -0 to 0.
        let is_zero = significand.is_zero();

        Some(Decimal {
            neg: neg && !is_zero,
            significand,
            scale: scale as usize,
        })
    }
}

// Addition: align scales, then add/subtract significands based on signs.
fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    // Bring both to the larger scale.
    let (mut x, mut y) = if a.scale >= b.scale { (a, b) } else { (b, a) };
    let scale_diff = x.scale - y.scale;
    if scale_diff > 0 {
        y.significand = y.significand.mul_by_power_of_ten(scale_diff);
    }
    let scale = x.scale;

    if x.neg == y.neg {
        let sig = x.significand.add(&y.significand);
        Decimal { neg: x.neg, significand: sig, scale }
    } else {
        let cmp = x.significand.cmp(&y.significand);
        let (big, small, big_neg) = match cmp {
            Ordering::Greater => (x.significand, y.significand, x.neg),
            Ordering::Less => (y.significand, x.significand, y.neg),
            Ordering::Equal => (x.significand, y.significand, false),
        };
        let sig = big.sub(&small);
        // Zero result is represented as positive.
        let neg = if sig.is_zero() { false } else { big_neg };
        Decimal { neg, significand: sig, scale }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        add_decimals(self, rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let mut b = rhs;
        b.neg = !b.neg;
        self + b
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let neg = self.neg != rhs.neg;
        let sig = self.significand.mul(&rhs.significand);
        let scale = self.scale + rhs.scale;
        let neg = if sig.is_zero() { false } else { neg };
        Decimal { neg, significand: sig, scale }
    }
}

/// Compare two decimals by aligning scales and comparing magnitudes.
fn compare_decimals(a: &Decimal, b: &Decimal) -> Ordering {
    if a.neg != b.neg {
        return if a.neg { Ordering::Less } else { Ordering::Greater };
    }
    let (x, y) = if a.scale >= b.scale { (a, b) } else { (b, a) };
    let scale_diff = x.scale - y.scale;
    let y_mag = y.significand.mul_by_power_of_ten(scale_diff);
    let mag_cmp = x.significand.cmp(&y_mag);
    if a.neg {
        mag_cmp.reverse()
    } else {
        mag_cmp
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        compare_decimals(self, other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(compare_decimals(self, other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        compare_decimals(self, other)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.neg {
            write!(f, "-")?;
        }
        let digits: String = self
            .significand
            .digits
            .iter()
            .rev()
            .map(|d| (b'0' + d) as char)
            .collect();
        let l = digits.len();
        if self.scale == 0 {
            write!(f, "{}", digits)?;
        } else if self.scale >= l {
            let pad = self.scale - l;
            write!(f, "0.{}{}", "0".repeat(pad), digits)?;
        } else {
            let split = l - self.scale;
            write!(f, "{}.{}", &digits[..split], &digits[split..])?;
        }
        Ok(())
    }
}

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Decimal({})", self)
    }
}

impl std::str::FromStr for Decimal {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::try_from(s).ok_or(())
    }
}
```