Looking at this task, I need to implement an arbitrary-precision `Decimal` with exact arithmetic. My approach:
- Store each decimal as `sign × coefficient × 10^(-scale)`
- Implement a small big-integer (`BigInt`) in base 10⁹ for the coefficient
- Align scales for add/sub, multiply coefficients for mul, align for comparison

Here's my implementation:

src/lib.rs
```rust
const BASE: u64 = 1_000_000_000; // 10^9

// A non-negative arbitrary-precision integer stored in base BASE (little-endian limbs).
struct BigInt {
    digits: Vec<u64>,
}

impl BigInt {
    fn zero() -> BigInt {
        BigInt { digits: vec![0] }
    }

    fn normalize(&mut self) {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == 0)
    }

    fn from_decimal_digits(digits: &[u8]) -> BigInt {
        let mut result = BigInt::zero();
        for &d in digits {
            result.mul_by_u64(10);
            let mut carry = d as u64;
            let mut i = 0;
            while carry > 0 {
                if i >= result.digits.len() {
                    result.digits.push(0);
                }
                let sum = result.digits[i] + carry;
                result.digits[i] = sum % BASE;
                carry = sum / BASE;
                i += 1;
            }
        }
        result.normalize();
        result
    }

    fn mul_by_u64(&mut self, m: u64) {
        if m == 0 {
            self.digits = vec![0];
            return;
        }
        let mut carry: u64 = 0;
        for d in &mut self.digits {
            let prod = *d as u64 * m + carry;
            *d = prod % BASE;
            carry = prod / BASE;
        }
        while carry > 0 {
            self.digits.push(carry % BASE);
            carry /= BASE;
        }
    }

    fn add(&self, other: &BigInt) -> BigInt {
        let n = self.digits.len().max(other.digits.len());
        let mut result = BigInt { digits: Vec::with_capacity(n) };
        let mut carry: u64 = 0;
        let mut i = 0;
        while i < n {
            let a = *self.digits.get(i).unwrap_or(&0);
            let b = *other.digits.get(i).unwrap_or(&0);
            let sum = a + b + carry;
            result.digits.push(sum % BASE);
            carry = sum / BASE;
            i += 1;
        }
        if carry > 0 {
            result.digits.push(carry);
        }
        result.normalize();
        result
    }

    // assumes self >= other
    fn sub(&self, other: &BigInt) -> BigInt {
        let mut result = BigInt { digits: Vec::with_capacity(self.digits.len()) };
        let mut borrow: i64 = 0;
        let mut i = 0;
        while i < self.digits.len() {
            let a = self.digits[i] as i64;
            let b = *other.digits.get(i).unwrap_or(&0) as i64;
            let diff = a - b - borrow;
            if diff < 0 {
                result.digits.push((diff + BASE as i64) as u64);
                borrow = 1;
            } else {
                result.digits.push(diff as u64);
                borrow = 0;
            }
            i += 1;
        }
        result.normalize();
        result
    }

    fn mul(&self, other: &BigInt) -> BigInt {
        if self.is_zero() || other.is_zero() {
            return BigInt::zero();
        }
        let mut result = BigInt { digits: vec![0; self.digits.len() + other.digits.len()] };
        for (i, &a) in self.digits.iter().enumerate() {
            let mut carry: u64 = 0;
            for (j, &b) in other.digits.iter().enumerate() {
                let prod = a * b + result.digits[i + j] + carry;
                result.digits[i + j] = prod % BASE;
                carry = prod / BASE;
            }
            result.digits[i + other.digits.len()] += carry;
        }
        result.normalize();
        result
    }

    fn cmp(&self, other: &BigInt) -> std::cmp::Ordering {
        if self.is_zero() && other.is_zero() {
            return std::cmp::Ordering::Equal;
        }
        if self.digits.len() != other.digits.len() {
            return self.digits.len().cmp(&other.digits.len());
        }
        for i in (0..self.digits.len()).rev() {
            if self.digits[i] != other.digits[i] {
                return self.digits[i].cmp(&other.digits[i]);
            }
        }
        std::cmp::Ordering::Equal
    }
}

pub struct Decimal {
    sign: i8, // -1, 0, or 1
    coeff: BigInt,
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut sign: i8 = 1;
        let mut idx = 0;
        if bytes[idx] == b'+' {
            idx += 1;
        } else if bytes[idx] == b'-' {
            sign = -1;
            idx += 1;
        }
        if idx >= bytes.len() {
            return None;
        }

        let mut int_digits: Vec<u8> = Vec::new();
        let mut frac_digits: Vec<u8> = Vec::new();
        let mut seen_dot = false;
        let mut any_digit = false;

        while idx < bytes.len() {
            let c = bytes[idx];
            if c == b'.' {
                if seen_dot {
                    return None;
                }
                seen_dot = true;
                idx += 1;
            } else if c.is_ascii_digit() {
                any_digit = true;
                if !seen_dot {
                    int_digits.push(c);
                } else {
                    frac_digits.push(c);
                }
                idx += 1;
            } else {
                return None;
            }
        }

        if !any_digit {
            return None;
        }

        // Trim trailing zeros of the fractional part to normalize the scale.
        let mut fend = frac_digits.len();
        while fend > 0 && frac_digits[fend - 1] == b'0' {
            fend -= 1;
        }
        let frac_digits = &frac_digits[..fend];
        let scale = frac_digits.len();

        let mut coeff_digits: Vec<u8> = Vec::with_capacity(int_digits.len() + frac_digits.len());
        coeff_digits.extend_from_slice(&int_digits);
        coeff_digits.extend_from_slice(frac_digits);

        // Trim leading zeros.
        let mut start = 0;
        while start < coeff_digits.len() - 1 && coeff_digits[start] == b'0' {
            start += 1;
        }
        let coeff_digits = &coeff_digits[start..];

        let coeff = BigInt::from_decimal_digits(coeff_digits);
        let sign = if coeff.is_zero() { 0 } else { sign };
        Some(Decimal { sign, coeff, scale })
    }
}

/// Multiply a BigInt by 10^n.
fn mul_pow10(mut b: BigInt, n: usize) -> BigInt {
    if n == 0 {
        return b;
    }
    let mut remaining = n;
    let mut factor: u64 = 1;
    while remaining >= 9 {
        factor *= BASE;
        remaining -= 9;
    }
    while remaining > 0 {
        factor *= 10;
        remaining -= 1;
    }
    b.mul_by_u64(factor);
    b
}

/// Result of combining two signed magnitudes.
struct SignedResult {
    sign: i8,
    coeff: BigInt,
}

fn add_signed(sign_a: i8, a: &BigInt, sign_b: i8, b: &BigInt) -> SignedResult {
    if a.is_zero() && b.is_zero() {
        return SignedResult { sign: 0, coeff: BigInt::zero() };
    }
    if sign_a == sign_b {
        return SignedResult { sign: if sign_a == 0 { 1 } else { sign_a }, coeff: a.add(b) };
    }
    // Different signs: subtract smaller magnitude from larger.
    match a.cmp(b) {
        std::cmp::Ordering::Equal => SignedResult { sign: 0, coeff: BigInt::zero() },
        std::cmp::Ordering::Greater => SignedResult { sign: sign_a, coeff: a.sub(b) },
        std::cmp::Ordering::Less => SignedResult { sign: sign_b, coeff: b.sub(a) },
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let (mut c1, mut s1) = (self.coeff, self.scale);
        let (mut c2, mut s2) = (rhs.coeff, rhs.scale);
        if s1 > s2 {
            c2 = mul_pow10(c2, s1 - s2);
            s2 = s1;
        } else if s2 > s1 {
            c1 = mul_pow10(c1, s2 - s1);
            s1 = s2;
        }
        let r = add_signed(self.sign, &c1, rhs.sign, &c2);
        Decimal { sign: r.sign, coeff: r.coeff, scale: s1 }
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let neg = Decimal { sign: if rhs.sign == 0 { 0 } else { -rhs.sign }, ..rhs };
        self.add(neg)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = if self.sign == 0 || rhs.sign == 0 {
            0
        } else {
            (self.sign * rhs.sign) as i8
        };
        let coeff = self.coeff.mul(&rhs.coeff);
        Decimal { sign, coeff, scale: self.scale + rhs.scale }
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        if self.sign != other.sign {
            return false;
        }
        if self.is_zero() || other.is_zero() {
            return self.is_zero() && other.is_zero();
        }
        let (mut c1, mut s1) = (self.coeff.clone(), self.scale);
        let (mut c2, mut s2) = (other.coeff.clone(), other.scale);
        if s1 > s2 {
            c2 = mul_pow10(c2, s1 - s2);
            s2 = s1;
        } else if s2 > s1 {
            c1 = mul_pow10(c1, s2 - s1);
            s1 = s2;
        }
        c1.cmp(&c2) == std::cmp::Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.is_zero() || other.is_zero() {
            return self.is_zero().cmp(&other.is_zero());
        }
        if self.sign != other.sign {
            return self.sign.cmp(&other.sign);
        }
        let (mut c1, mut s1) = (self.coeff.clone(), self.scale);
        let (mut c2, mut s2) = (other.coeff.clone(), other.scale);
        if s1 > s2 {
            c2 = mul_pow10(c2, s1 - s2);
            s2 = s1;
        } else if s2 > s1 {
            c1 = mul_pow10(c1, s2 - s1);
            s1 = s2;
        }
        let ord = c1.cmp(&c2);
        if self.sign < 0 {
            ord.reverse()
        } else {
            ord
        }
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

Key design decisions:
- **Representation**: `sign × coeff × 10^(-scale)`, where `coeff` is a `BigInt` in base 10⁹ (so intermediate products fit in `u64`).
- **Parsing**: handles optional `+`/`-`, integer and fractional parts, rejects empty/invalid input; trims leading/trailing zeros to normalize.
- **Add/Sub**: align scales (multiply the smaller-scale coefficient by a power of 10), then combine respecting signs. Subtraction reuses addition by negating the sign.
- **Mul**: multiply coefficients, add scales, XOR signs.
- **Comparison**: align scales then compare magnitudes, applying sign (with zero handled specially so `-0 == 0`).