Looking at this task, I need to implement an arbitrary-precision decimal type. My approach:

- Store a decimal as `sign`, `digits` (big-endian significant digits in a `Vec<u8>`), and `scale` (digits after decimal point).
- Implement big-integer helpers (compare, add, subtract, multiply) working on the significant digits.
- Align scales for add/subtract, combine scales for multiply.
- Implement the required traits.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as:
///   - `sign`: true = positive, false = negative
///   - `digits`: the significant digits, big-endian (most significant first),
///     with no leading zeros (represented as a single `0`)
///   - `scale`: number of digits after the decimal point
///
/// The value is `(-1)^sign * digits / 10^scale`.
pub struct Decimal {
    sign: bool,
    digits: Vec<u8>,
    scale: usize,
}

impl Decimal {
    /// Create a `Decimal` from a string, returning `None` on malformed input.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }

        let bytes: Vec<u8> = input.as_bytes().to_vec();
        let mut idx = 0;

        // Optional sign.
        let mut negative = false;
        if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
            if bytes[idx] == b'-' {
                negative = true;
            }
            idx += 1;
        }

        // Parse integer and fractional digit groups.
        let mut int_part: Vec<u8> = Vec::new();
        let mut frac_part: Vec<u8> = Vec::new();
        let mut has_dot = false;

        while idx < bytes.len() {
            let c = bytes[idx];
            match c {
                b'.' => {
                    if has_dot {
                        return None; // more than one decimal point
                    }
                    has_dot = true;
                    idx += 1;
                }
                b'0'..=b'9' => {
                    let d = c - b'0';
                    if !has_dot {
                        int_part.push(d);
                    } else {
                        frac_part.push(d);
                    }
                    idx += 1;
                }
                _ => return None, // invalid character
            }
        }

        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }

        // Combine into significant digits (big-endian), then normalize.
        let mut digits: Vec<u8> = Vec::new();
        digits.extend_from_slice(&int_part);
        digits.extend_from_slice(&frac_part);
        normalize_leading_zeros(&mut digits);

        let scale = frac_part.len();

        // Zero is always represented as positive.
        let is_zero = digits.len() == 1 && digits[0] == 0;
        let final_sign = if is_zero { false } else { negative };

        Some(Decimal {
            sign: final_sign,
            digits,
            scale,
        })
    }
}

// ---- Big-integer helpers operating on big-endian, zero-padded digit slices ----

/// Remove leading zeros; keep at least one digit.
fn normalize_leading_zeros(digits: &mut Vec<u8>) {
    while digits.len() > 1 && digits[0] == 0 {
        digits.remove(0);
    }
}

/// Compare two big-endian digit slices by magnitude.
fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Add two big-endian non-negative digit slices.
fn add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0i32;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry
            + a.get(i).copied().unwrap_or(0) as i32
            + b.get(i).copied().unwrap_or(0) as i32;
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    normalize_leading_zeros(&mut result);
    result
}

/// Subtract big-endian non-negative digit slices; assumes `a >= b`.
fn sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len());
    let mut borrow = 0i32;
    for i in 0..a.len() {
        let ai = a[i] as i32;
        let bi = b.get(i).copied().unwrap_or(0) as i32;
        let mut diff = ai - bi - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    normalize_leading_zeros(&mut result);
    result
}

/// Multiply two big-endian non-negative digit slices.
fn mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() || a[0] == 0 || b[0] == 0 {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().enumerate() {
        if da == 0 {
            continue;
        }
        let mut carry = 0i32;
        for (j, &db) in b.iter().enumerate() {
            let cur = result[i + j] as i32 + da as i32 * db as i32 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = result[k] as i32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    normalize_leading_zeros(&mut result);
    result
}

/// Pad a big-endian digit slice with trailing zeros to reach `target_len`.
fn pad(digits: &[u8], target_len: usize) -> Vec<u8> {
    let mut v = digits.to_vec();
    v.resize(target_len, 0);
    v
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits_be: String = self.digits.iter().map(|d| (*d + b'0') as char).collect();
        let total = self.digits.len();
        let int_len = total - self.scale;

        let mut out = String::new();
        if !self.sign {
            out.push('-');
        }
        if self.scale == 0 {
            out.push_str(&digits_be);
        } else {
            let int_part = if int_len <= 0 {
                "0".to_string()
            } else {
                digits_be[..int_len].to_string()
            };
            let frac_part = &digits_be[int_len..];
            out.push_str(&int_part);
            out.push('.');
            out.push_str(frac_part);
        }
        write!(f, "{}", out)
    }
}

impl std::str::FromStr for Decimal {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::try_from(s).ok_or_else(|| format!("invalid decimal: {}", s))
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
        let S = self.scale.max(other.scale);
        let ad = pad(&self.digits, S - self.scale);
        let bd = pad(&other.digits, S - other.scale);

        match cmp_digits(&ad, &bd) {
            Ordering::Equal => match (self.sign, other.sign) {
                (true, true) | (false, false) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
            },
            Ordering::Greater => match self.sign {
                true => Ordering::Greater,
                false => Ordering::Less,
            },
            Ordering::Less => match other.sign {
                true => Ordering::Less,
                false => Ordering::Greater,
            },
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        // Different signs -> subtract smaller magnitude from larger.
        if self.sign != rhs.sign {
            let S = self.scale.max(rhs.scale);
            let ad = pad(&self.digits, S - self.scale);
            let bd = pad(&rhs.digits, S - rhs.scale);
            match cmp_digits(&ad, &bd) {
                Ordering::Equal => Decimal {
                    sign: false,
                    digits: vec![0],
                    scale: S,
                },
                Ordering::Greater => {
                    let result = sub(&ad, &bd);
                    Decimal {
                        sign: self.sign,
                        digits: result,
                        scale: S,
                    }
                }
                Ordering::Less => {
                    let result = sub(&bd, &ad);
                    Decimal {
                        sign: rhs.sign,
                        digits: result,
                        scale: S,
                    }
                }
            }
        } else {
            // Same signs -> add magnitudes.
            let S = self.scale.max(rhs.scale);
            let ad = pad(&self.digits, S - self.scale);
            let bd = pad(&rhs.digits, S - rhs.scale);
            let result = add(&ad, &bd);
            Decimal {
                sign: self.sign,
                digits: result,
                scale: S,
            }
        }
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            sign: !rhs.sign,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self + negated
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        // Positive if signs match, negative otherwise.
        let sign = self.sign == rhs.sign;
        let digits = mul(&self.digits, &rhs.digits);
        let scale = self.scale + rhs.scale;
        let is_zero = digits.len() == 1 && digits[0] == 0;
        Decimal {
            sign: if is_zero { false } else { sign },
            digits,
            scale,
        }
    }
}

impl Neg for Decimal {
    type Output = Decimal;
    fn neg(self) -> Decimal {
        Decimal {
            sign: !self.sign,
            digits: self.digits,
            scale: self.scale,
        }
    }
}
```

Cargo.toml (unchanged)
```
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

Key design points:

- **Representation**: each `Decimal` holds a `sign`, a big-endian `digits` vector (no leading zeros), and a `scale`. The value is `(-1)^sign · digits / 10^scale`.
- **Big-int ops**: `add`, `sub` (assumes `a ≥ b`), `mul`, and `cmp_digits` operate on the significant digits, which keeps exact precision regardless of magnitude.
- **Arithmetic**: add/subtract align scales by padding trailing zeros; multiply combines scales and XORs signs; subtract reuses add with a negated operand.
- **Ordering/equality**: compare magnitudes at the common scale, then apply sign rules. Zero is always positive and collapses to a single `0` digit.
- **`try_from`** validates the string (sign, at most one dot, digits only) and returns `None` on any malformed input.