Looking at this problem, I need to implement arbitrary-precision decimal arithmetic from scratch. My approach:

- Store each `Decimal` as a `sign`, a `coeff` (significant digits as `Vec<u8>`, MSB first), and a `scale` (digits after decimal point), representing `sign * coeff * 10^(-scale)`.
- Implement big-integer helpers (`big_add`, `big_sub`, `big_mul`, `cmp_big`) for the coefficient arithmetic.
- Align scales for add/subtract/compare, multiply scales for multiply.

Let me verify my multiplication and parsing logic carefully, then write it out.

src/lib.rs
```rust
/// Type implementing arbitrary-precision decimal arithmetic
#[derive(Clone, Debug)]
pub struct Decimal {
    sign: i8,     // -1 or 1
    coeff: Vec<u8>, // significant digits, most significant first, no leading zeros
    scale: usize,   // number of digits after the decimal point
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        let mut idx = 0;
        let mut sign = 1i8;
        if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
            if bytes[idx] == b'-' {
                sign = -1;
            }
            idx += 1;
        }

        if idx >= bytes.len() {
            return None; // sign only
        }

        // Scan the remaining characters, locating at most one '.'
        let mut dot_pos: Option<usize> = None;
        let mut i = idx;
        while i < bytes.len() {
            match bytes[i] {
                b'.' => {
                    if dot_pos.is_some() {
                        return None; // second dot
                    }
                    dot_pos = Some(i);
                }
                b'0'..=b'9' => {}
                _ => return None, // invalid character
            }
            i += 1;
        }

        let (int_start, int_end, frac_start, frac_end) = match dot_pos {
            Some(dp) => (idx, dp, dp + 1, i),
            None => (idx, i, i, i),
        };

        let int_part = &bytes[int_start..int_end];
        let frac_part = &bytes[frac_start..frac_end];

        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }

        let mut coeff = Vec::with_capacity(int_part.len() + frac_part.len());
        coeff.extend_from_slice(int_part);
        coeff.extend_from_slice(frac_part);

        // strip leading zeros
        if let Some(first_non_zero) = coeff.iter().position(|&d| d != 0) {
            if first_non_zero > 0 {
                coeff.drain(..first_non_zero);
            }
        }

        let scale = frac_part.len();

        // normalize negative zero to positive
        if coeff.iter().all(|&d| d == 0) {
            sign = 1;
        }

        Some(Decimal { sign, coeff, scale })
    }
}

/// Build a normalized Decimal from a sign, coefficient and scale.
fn normalize(sign: i8, coeff: Vec<u8>, scale: usize) -> Decimal {
    let mut c = coeff;
    if let Some(first_non_zero) = c.iter().position(|&d| d != 0) {
        if first_non_zero > 0 {
            c.drain(..first_non_zero);
        }
    }
    if c.iter().all(|&d| d == 0) {
        sign = 1;
    }
    Decimal { sign, coeff: c, scale }
}

/// Add two non-negative big integers (MSB first).
fn big_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut carry = 0i32;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry
            + if i < a.len() { a[a.len() - 1 - i] as i32 } else { 0 }
            + if i < b.len() { b[b.len() - 1 - i] as i32 } else { 0 };
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result.reverse();
    result
}

/// Subtract b from a, assuming a >= b (both non-negative, MSB first).
fn big_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut borrow = 0i32;
    let mut i = 0;
    while i < a.len() {
        let ai = a[a.len() - 1 - i] as i32;
        let bi = if i < b.len() { b[b.len() - 1 - i] as i32 } else { 0 };
        let mut diff = ai - bi - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i += 1;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result.reverse();
    result
}

/// Multiply two non-negative big integers (MSB first).
fn big_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.iter().all(|&d| d == 0) || b.iter().all(|&d| d == 0) {
        return vec![0];
    }
    let a_rev: Vec<i32> = a.iter().rev().map(|&d| d as i32).collect();
    let b_rev: Vec<i32> = b.iter().rev().map(|&d| d as i32).collect();
    let mut result = vec![0i32; a.len() + b.len()];
    for i in 0..a_rev.len() {
        let mut carry = 0i32;
        for j in 0..b_rev.len() {
            let cur = result[i + j] + a_rev[i] * b_rev[j] + carry;
            result[i + j] = cur % 10;
            carry = cur / 10;
        }
        if carry > 0 {
            result[i + b_rev.len()] += carry;
        }
    }
    let mut result: Vec<u8> = result.iter().rev().map(|&d| d as u8).collect();
    while result.len() > 1 && result[0] == 0 {
        result.remove(0);
    }
    result
}

/// Compare two non-negative big integers (MSB first).
fn cmp_big(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
    let mut ia = 0;
    while ia + 1 < a.len() && a[ia] == 0 {
        ia += 1;
    }
    let mut ib = 0;
    while ib + 1 < b.len() && b[ib] == 0 {
        ib += 1;
    }
    let a = &a[ia..];
    let b = &b[ib..];
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Equal => {
            for i in 0..a.len() {
                match a[i].cmp(&b[i]) {
                    std::cmp::Ordering::Equal => continue,
                    other => return other,
                }
            }
            std::cmp::Ordering::Equal
        }
        other => other,
    }
}

/// Return the coefficients of a and b with equalized scales.
fn equalize_scale(a: &Decimal, b: &Decimal) -> (Vec<u8>, Vec<u8>) {
    let max_scale = a.scale.max(b.scale);
    let mut ca = a.coeff.clone();
    let mut cb = b.coeff.clone();
    ca.extend(std::iter::repeat(0u8).take(max_scale - a.scale));
    cb.extend(std::iter::repeat(0u8).take(max_scale - b.scale));
    (ca, cb)
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let max_scale = self.scale.max(rhs.scale);
        let mut ca = self.coeff.clone();
        let mut cb = rhs.coeff.clone();
        ca.extend(std::iter::repeat(0u8).take(max_scale - self.scale));
        cb.extend(std::iter::repeat(0u8).take(max_scale - rhs.scale));

        let result = match (self.sign, rhs.sign) {
            (1, 1) => normalize(1, big_add(&ca, &cb), max_scale),
            (-1, -1) => normalize(-1, big_add(&ca, &cb), max_scale),
            (1, -1) => match cmp_big(&ca, &cb) {
                std::cmp::Ordering::Equal => normalize(1, vec![0], max_scale),
                std::cmp::Ordering::Less => normalize(-1, big_sub(&cb, &ca), max_scale),
                std::cmp::Ordering::Greater => normalize(1, big_sub(&ca, &cb), max_scale),
            },
            (-1, 1) => match cmp_big(&ca, &cb) {
                std::cmp::Ordering::Equal => normalize(1, vec![0], max_scale),
                std::cmp::Ordering::Less => normalize(1, big_sub(&cb, &ca), max_scale),
                std::cmp::Ordering::Greater => normalize(-1, big_sub(&cb, &ca), max_scale),
            },
        };
        result
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        self + Decimal {
            sign: -rhs.sign,
            coeff: rhs.coeff,
            scale: rhs.scale,
        }
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = if self.sign == rhs.sign { 1 } else { -1 };
        let coeff = big_mul(&self.coeff, &rhs.coeff);
        let scale = self.scale + rhs.scale;
        normalize(sign, coeff, scale)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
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
        let (ca, cb) = equalize_scale(self, other);
        let mag = cmp_big(&ca, &cb);
        match (self.sign, other.sign) {
            (1, 1) | (-1, -1) => mag,
            (1, -1) => std::cmp::Ordering::Greater,
            (-1, 1) => std::cmp::Ordering::Less,
            _ => unreachable!("sign is always 1 or -1"),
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