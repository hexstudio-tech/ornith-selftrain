Looking at this task, I need to implement an arbitrary-precision `Decimal` with exact arithmetic. My approach:

- Store as `sign × mantissa × 10^(-scale)`, where `mantissa` is a big integer in base 10⁹ (little-endian limbs) and `scale` is the number of fractional decimal digits.
- Implement bigint helpers (add, sub, mul, cmp, pow10-shift) using base 10⁹ so scaling is cheap.
- Implement the required traits.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul, PartialEq, PartialOrd};

const BASE: u64 = 1_000_000_000; // 1e9, base for the mantissa limbs

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Value is stored as `neg ? -1 : 1` times `mantissa` times `10^(-scale)`,
/// where `mantissa` is a big unsigned integer represented as base-1e9 limbs
/// (little-endian, normalized so it always has at least one limb). Zero is
/// represented with an empty sign (neg = false) and mantissa == [0].
pub struct Decimal {
    neg: bool,
    mantissa: Vec<u32>,
    scale: u32,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }

        // Split off an optional exponent (e.g. "1.5e3").
        let (mantissa_str, exp_str) = match s.find(|c: char| c == 'e' || c == 'E') {
            Some(idx) => (&s[..idx], Some(&s[idx + 1..])),
            None => (s, None),
        };

        // Parse exponent.
        let mut exp: i64 = 0;
        if let Some(ep) = exp_str {
            if ep.is_empty() {
                return None;
            }
            exp = ep.parse::<i64>().ok()?;
        }

        // Parse sign.
        let (neg, digits_str) = match mantissa_str.chars().next() {
            Some('-') => (true, &mantissa_str[1..]),
            Some('+') => (false, &mantissa_str[1..]),
            _ => (false, mantissa_str),
        };

        // Split integer and fractional parts.
        let (int_part, frac_part) = match digits_str.find('.') {
            Some(idx) => (&digits_str[..idx], Some(&digits_str[idx + 1..])),
            None => (digits_str, None),
        };

        // Collect all significant digits.
        let mut digits = String::with_capacity(int_part.len() + frac_part.map(|f| f.len()).unwrap_or(0));
        digits.push_str(int_part);
        if let Some(f) = frac_part {
            digits.push_str(f);
        }

        if digits.is_empty() {
            return None;
        }
        if !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }

        let frac_len: i64 = frac_part.map(|f| f.len() as i64).unwrap_or(0);
        let d = exp - frac_len;

        let mut mantissa = digits_to_limbs(&digits);
        let scale: u32;
        if d >= 0 {
            // Value is an integer; absorb the positive power of ten.
            mantissa = mul_pow10(mantissa, d as u32);
            scale = 0;
        } else {
            scale = (-d) as u32;
        }

        let mut result = Decimal { neg, mantissa, scale };
        result.normalize();
        Some(result)
    }
}

impl Decimal {
    fn normalize(&mut self) {
        self.mantissa = normalize_limbs(self.mantissa.clone());
        if self.mantissa == [0] {
            self.neg = false;
        }
    }
}

// ---- big integer helpers (base 1e9, little-endian) ----

fn normalize_limbs(mut limbs: Vec<u32>) -> Vec<u32> {
    while limbs.len() > 1 && *limbs.last().unwrap() == 0 {
        limbs.pop();
    }
    if limbs.is_empty() {
        limbs.push(0);
    }
    limbs
}

fn digits_to_limbs(digits: &str) -> Vec<u32> {
    let mut limbs: Vec<u32> = Vec::new();
    let mut idx = digits.len();
    while idx > 0 {
        let start = idx.saturating_sub(9);
        let chunk = &digits[start..idx];
        let value: u32 = chunk.parse().unwrap();
        limbs.push(value);
        idx = start;
    }
    normalize_limbs(limbs)
}

fn big_add(a: &[u32], b: &[u32]) -> Vec<u32> {
    let n = a.len().max(b.len());
    let mut result = Vec::with_capacity(n + 1);
    let mut carry = 0u64;
    for i in 0..n {
        let sum = carry
            + (a.get(i).copied().unwrap_or(0) as u64)
            + (b.get(i).copied().unwrap_or(0) as u64);
        result.push((sum % BASE) as u32);
        carry = sum / BASE;
    }
    if carry > 0 {
        result.push(carry as u32);
    }
    normalize_limbs(result)
}

fn big_sub(a: &[u32], b: &[u32]) -> Vec<u32> {
    // assumes a >= b in magnitude
    let n = a.len();
    let mut result = Vec::with_capacity(n);
    let mut borrow = 0i64;
    for i in 0..n {
        let av = a[i] as i64;
        let bv = b.get(i).copied().unwrap_or(0) as i64;
        let mut diff = av - bv - borrow;
        if diff < 0 {
            diff += BASE as i64;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u32);
    }
    normalize_limbs(result)
}

fn big_mul(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return vec![0];
    }
    let mut result = vec![0u32; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0u64;
        for j in 0..b.len() {
            let cur = result[i + j] as u64
                + (a[i] as u64) * (b[j] as u64)
                + carry;
            result[i + j] = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        result[i + b.len()] += carry as u32;
    }
    normalize_limbs(result)
}

fn big_cmp(a: &[u32], b: &[u32]) -> Ordering {
    let na = a.len();
    let nb = b.len();
    if na != nb {
        return na.cmp(&nb);
    }
    for i in (0..na).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Multiply a big integer (base 1e9 limbs) by 10^d.
fn mul_pow10(mut limbs: Vec<u32>, d: u32) -> Vec<u32> {
    if d == 0 {
        return limbs;
    }
    let q = (d / 9) as usize;
    let r = (d % 9) as u32;
    if r > 0 {
        let mult = 10u64.pow(r);
        let mut carry = 0u64;
        for limb in limbs.iter_mut() {
            let cur = (*limb as u64) * mult + carry;
            *limb = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        while carry > 0 {
            limbs.push((carry % BASE) as u32);
            carry /= BASE;
        }
    }
    if q > 0 {
        limbs.extend(std::iter::repeat(0u32).take(q));
    }
    normalize_limbs(limbs)
}

fn cmp_magnitude(a: &Decimal, b: &Decimal) -> Ordering {
    let scale = a.scale.max(b.scale);
    let ma = mul_pow10(a.mantissa.clone(), (scale - a.scale) as u32);
    let mb = mul_pow10(b.mantissa.clone(), (scale - b.scale) as u32);
    big_cmp(&ma, &mb)
}

fn decimal_add(a: Decimal, b: Decimal) -> Decimal {
    if a.neg == b.neg {
        // Same sign: add magnitudes.
        let scale = a.scale.max(b.scale);
        let ma = mul_pow10(a.mantissa, (scale - a.scale) as u32);
        let mb = mul_pow10(b.mantissa, (scale - b.scale) as u32);
        let sum = big_add(&ma, &mb);
        let mut result = Decimal { neg: a.neg, mantissa: sum, scale };
        result.normalize();
        result
    } else {
        // Different signs: subtract smaller magnitude from larger.
        let cmp = cmp_magnitude(&a, &b);
        let scale = a.scale.max(b.scale);
        let ma = mul_pow10(a.mantissa, (scale - a.scale) as u32);
        let mb = mul_pow10(b.mantissa, (scale - b.scale) as u32);
        let (big, small) = match cmp {
            Ordering::Greater | Ordering::Equal => (ma, mb),
            Ordering::Less => (mb, ma),
        };
        let diff = big_sub(&big, &small);
        let neg = if cmp == Ordering::Greater { a.neg } else { b.neg };
        let mut result = Decimal { neg, mantissa: diff, scale };
        result.normalize();
        result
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
        if self.neg != other.neg {
            return if self.neg { Ordering::Less } else { Ordering::Greater };
        }
        let c = cmp_magnitude(self, other);
        if self.neg {
            c.reverse()
        } else {
            c
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        decimal_add(self, rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let mut neg_rhs = rhs;
        neg_rhs.neg = !neg_rhs.neg;
        decimal_add(self, neg_rhs)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let mut result = Decimal {
            neg: self.neg != rhs.neg,
            mantissa: big_mul(&self.mantissa, &rhs.mantissa),
            scale: self.scale + rhs.scale,
        };
        result.normalize();
        result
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