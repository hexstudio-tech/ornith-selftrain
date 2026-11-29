Looking at this problem, I need to implement arbitrary-precision decimal arithmetic. My approach:

1. **`BigUint`** - an internal big integer type using base-2³² limbs for arbitrary precision arithmetic
2. **`Decimal`** - stores a sign, a `BigUint` mantissa, and a `scale` (number of fractional digits), representing `mantissa × 10^(-scale)`

Arithmetic works by aligning scales (multiplying by powers of 10), then doing big-integer add/sub/mul.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul, Neg};

/// Internal arbitrary-precision non-negative integer using base-2^32 limbs (little-endian).
struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    fn from_u64(mut value: u64) -> Self {
        let mut limbs = Vec::new();
        while value > 0 {
            limbs.push((value & 0xFFFF_FFFF) as u32);
            value >>= 32;
        }
        BigUint { limbs }
    }

    fn is_zero(&self) -> bool {
        self.limbs.iter().all(|&l| l == 0)
    }

    fn normalize(&mut self) {
        while matches!(self.limbs.last(), Some(&0)) {
            self.limbs.pop();
        }
    }

    fn cmp(&self, other: &BigUint) -> Ordering {
        let len = self.limbs.len().max(other.limbs.len());
        for i in (0..len).rev() {
            let a = self.limbs.get(i).copied().unwrap_or(0);
            let b = other.limbs.get(i).copied().unwrap_or(0);
            if a != b {
                return if a < b { Ordering::Less } else { Ordering::Greater };
            }
        }
        Ordering::Equal
    }

    fn add(&self, other: &BigUint) -> BigUint {
        let len = self.limbs.len().max(other.limbs.len());
        let mut result = Vec::with_capacity(len + 1);
        let mut carry = 0u128;
        for i in 0..len {
            let a = self.limbs.get(i).copied().unwrap_or(0) as u128;
            let b = other.limbs.get(i).copied().unwrap_or(0) as u128;
            let sum = a + b + carry;
            result.push((sum & 0xFFFF_FFFF) as u32);
            carry = sum >> 32;
        }
        if carry > 0 {
            result.push(carry as u32);
        }
        BigUint { limbs: result }
    }

    fn sub(&self, other: &BigUint) -> BigUint {
        // requires self >= other
        let mut result = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i128;
        for i in 0..self.limbs.len() {
            let a = self.limbs.get(i).copied().unwrap_or(0) as i128;
            let b = other.limbs.get(i).copied().unwrap_or(0) as i128;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 1i128 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u32);
        }
        let mut r = BigUint { limbs: result };
        r.normalize();
        r
    }

    fn mul(&self, other: &BigUint) -> BigUint {
        if self.is_zero() || other.is_zero() {
            return BigUint::from_u64(0);
        }
        let mut acc = vec![0u128; self.limbs.len() + other.limbs.len() + 1];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &b) in other.limbs.iter().enumerate() {
                let cur = acc[i + j] as u128 + (a as u128) * (b as u128) + carry;
                acc[i + j] = (cur & 0xFFFF_FFFF) as u32;
                carry = cur >> 32;
            }
            let mut k = i + other.limbs.len();
            while carry > 0 {
                let cur = acc[k] as u128 + carry;
                acc[k] = (cur & 0xFFFF_FFFF) as u32;
                carry = cur >> 32;
                k += 1;
            }
        }
        let mut r = BigUint { limbs: acc };
        r.normalize();
        r
    }

    fn mul_u64(&self, factor: u64) -> BigUint {
        if factor == 0 {
            return BigUint::from_u64(0);
        }
        let mut result = Vec::with_capacity(self.limbs.len() + 2);
        let mut carry = 0u128;
        for &limb in &self.limbs {
            let cur = (limb as u128) * (factor as u128) + carry;
            result.push((cur & 0xFFFF_FFFF) as u32);
            carry = cur >> 32;
        }
        while carry > 0 {
            result.push(carry as u32);
            carry >>= 32;
        }
        let mut r = BigUint { limbs: result };
        r.normalize();
        r
    }

    /// Parse a decimal digit string (possibly with leading zeros, or empty) into a BigUint.
    fn from_str(s: &str) -> BigUint {
        let mut val = BigUint::from_u64(0);
        let base = 1_000_000_000u64;
        let mut i = s.len();
        while i > 0 {
            let start = if i >= 9 { i - 9 } else { 0 };
            let sub = &s[start..i];
            let mut d: u64 = 0;
            for c in sub.chars() {
                d = d * 10 + (c as u64 - '0' as u64);
            }
            val = val.mul_u64(base) + BigUint::from_u64(d);
            i = start;
        }
        val
    }
}

/// Compute 10^k using exponentiation by squaring.
fn pow10(k: usize) -> BigUint {
    if k == 0 {
        return BigUint::from_u64(1);
    }
    let mut result = BigUint::from_u64(1);
    let mut base = BigUint::from_u64(10);
    let mut exp = k;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result.mul(&base);
        }
        exp >>= 1;
        if exp > 0 {
            base = base.mul(&base);
        }
    }
    result
}

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Value is `sign` * `mantissa` * 10^(-`scale`).
#[derive(Clone, Debug)]
pub struct Decimal {
    sign: bool, // false == non-negative, true == negative
    mantissa: BigUint,
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let (negative, body) = match s.chars().next() {
            Some('+') => (false, &s[1..]),
            Some('-') => (true, &s[1..]),
            _ => (false, s),
        };
        if body.is_empty() {
            return None;
        }
        let (int_part, frac_part) = match body.split_once('.') {
            Some((a, b)) => (a, b),
            None => (body, ""),
        };
        if !int_part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if !frac_part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }

        let mut digits = int_part.to_string();
        digits.extend_from_slice(frac_part.as_str());
        let mut scale = frac_part.len();
        // Drop trailing zeros that correspond to fractional digits.
        while scale > 0 && digits.ends_with('0') {
            digits.pop();
            scale -= 1;
        }

        let mut mantissa = BigUint::from_str(&digits);
        if mantissa.is_zero() {
            // Normalize -0 and 0.0 to a canonical zero.
            return Some(Decimal {
                sign: false,
                mantissa: BigUint::from_u64(0),
                scale: 0,
            });
        }
        Some(Decimal {
            sign: negative,
            mantissa,
            scale,
        })
    }

    fn align_scale(a: &Decimal, b: &Decimal) -> (Decimal, Decimal) {
        if a.scale == b.scale {
            return (a.clone(), b.clone());
        }
        if a.scale < b.scale {
            let p = pow10(b.scale - a.scale);
            (
                Decimal {
                    sign: a.sign,
                    mantissa: a.mantissa.mul(&p),
                    scale: b.scale,
                },
                b.clone(),
            )
        } else {
            let p = pow10(a.scale - b.scale);
            (
                a.clone(),
                Decimal {
                    sign: b.sign,
                    mantissa: b.mantissa.mul(&p),
                    scale: a.scale,
                },
            )
        }
    }

    /// Compare magnitudes assuming equal scales.
    fn cmp_mantissa(&self, other: &Decimal) -> Ordering {
        self.mantissa.cmp(&other.mantissa)
    }
}

impl Decimal {
    /// Total-order comparison.
    fn total_cmp(&self, other: &Decimal) -> Ordering {
        if self.sign && !other.sign {
            return Ordering::Less;
        }
        if !self.sign && other.sign {
            return Ordering::Greater;
        }
        let (a, b) = Decimal::align_scale(self, other);
        let mag = a.cmp_mantissa(&b);
        if self.sign {
            mag.reverse()
        } else {
            mag
        }
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.total_cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.total_cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.total_cmp(other)
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let (a, b) = Decimal::align_scale(&self, &rhs);
        if a.sign == b.sign {
            // Same sign: magnitudes add.
            Decimal {
                sign: a.sign,
                mantissa: a.mantissa.add(&b.mantissa),
                scale: a.scale,
            }
        } else {
            // Different signs: subtract smaller magnitude from larger.
            match a.mantissa.cmp(&b.mantissa) {
                Ordering::Equal => Decimal {
                    sign: false,
                    mantissa: BigUint::from_u64(0),
                    scale: a.scale,
                },
                Ordering::Greater => Decimal {
                    sign: a.sign,
                    mantissa: a.mantissa.sub(&b.mantissa),
                    scale: a.scale,
                },
                Ordering::Less => Decimal {
                    sign: b.sign,
                    mantissa: b.mantissa.sub(&a.mantissa),
                    scale: a.scale,
                },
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

impl Neg for Decimal {
    type Output = Decimal;
    fn neg(self) -> Decimal {
        Decimal {
            sign: !self.sign,
            mantissa: self.mantissa.clone(),
            scale: self.scale,
        }
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        Decimal {
            sign: self.sign != rhs.sign,
            mantissa: self.mantissa.mul(&rhs.mantissa),
            scale: self.scale + rhs.scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    fn d(s: &str) -> Decimal {
        Decimal::try_from(s).unwrap()
    }

    #[test]
    fn equality() {
        assert_eq!(d("0.1"), d("0.10"));
        assert_eq!(d("0.1") + d("0.2"), d("0.3"));
        assert_ne!(d("0.1") + d("0.2"), d("0.30000000000000004"));
    }

    #[test]
    fn subtraction_and_negation() {
        assert_eq!(d("1.5") - d("2.5"), d("-1"));
        assert_eq!(-d("3.14"), d("-3.14"));
    }

    #[test]
    fn multiplication() {
        assert_eq!(d("0.2") * d("0.3"), d("0.06"));
        assert_eq!(d("123.456") * d("2"), d("246.912"));
    }

    #[test]
    fn ordering() {
        assert!(d("1.0") < d("2.0"));
        assert!(d("-1.0") < d("1.0"));
        assert!(d("3.14") > d("3.13"));
    }

    #[test]
    fn big_numbers() {
        let a = d("99999999999999999999999999999999999999999999999999.0");
        let b = d("1.0");
        assert_eq!(a + b, d("999999999999999999999999999999999999999999999999999"));
    }

    #[test]
    fn small_numbers() {
        let a = d("0.00000000000000000000000000000000000000000000000000001");
        let b = d("0.00000000000000000000000000000000000000000000000000002");
        assert_eq!(a + b, d("0.00000000000000000000000000000000000000000000000000003"));
    }

    #[test]
    fn invalid() {
        assert!(Decimal::try_from("").is_none());
        assert!(Decimal::try_from("abc").is_none());
        assert!(Decimal::try_from("-").is_none());
        assert!(Decimal::try_from("1.2.3").is_none());
        assert!(Decimal::try_from("+").is_none());
    }
}
```