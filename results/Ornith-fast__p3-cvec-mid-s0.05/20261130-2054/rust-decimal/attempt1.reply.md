Looking at this task, I'll implement an arbitrary-precision `Decimal` using a sign, a vector of significant digits, and a scale (number of fractional digits).

Key design decisions:
- **Representation**: `negative` flag + `digits` (significant digits, no leading/trailing padding) + `scale` (fractional digit count)
- **Arithmetic**: align scales, then do big-integer add/subtract/multiply on the digit vectors
- **Comparison**: align scales, compare magnitudes, then apply sign logic

src/lib.rs
```rust
use std::cmp::Ordering;

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as:
///   - `negative`: whether the value is negative
///   - `digits`: the significant digits (no leading zeros, at least one digit)
///   - `scale`: the number of digits after the decimal point
pub struct Decimal {
    negative: bool,
    digits: Vec<u8>,
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }

        let bytes: Vec<u8> = s.as_bytes().to_vec();
        let mut idx = 0;
        let mut negative = false;

        // optional sign
        match bytes[idx] {
            b'+' => {
                idx += 1;
            }
            b'-' => {
                negative = true;
                idx += 1;
            }
            _ => {}
        }

        // integer part
        let mut int_part: Vec<u8> = Vec::new();
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            int_part.push(bytes[idx] - b'0');
            idx += 1;
        }

        // fractional part
        let mut frac_part: Vec<u8> = Vec::new();
        let mut scale = 0;
        if idx < bytes.len() && bytes[idx] == b'.' {
            idx += 1;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                frac_part.push(bytes[idx] - b'0');
                idx += 1;
            }
            scale = frac_part.len();
        }

        // anything leftover means the input was malformed
        if idx != bytes.len() {
            return None;
        }

        let mut digits: Vec<u8> = Vec::new();
        digits.extend_from_slice(&int_part);
        digits.extend_from_slice(&frac_part);

        // strip leading zeros
        let mut start = 0;
        while start < digits.len() && digits[start] == 0 {
            start += 1;
        }

        if start == digits.len() {
            // value is zero
            return Some(Decimal {
                negative: false,
                digits: vec![0],
                scale: 0,
            });
        }

        let mut digits = digits[start..].to_vec();
        let mut scale = scale;

        // if every integer digit is zero, drop the integer part
        let int_len = digits.len() - scale;
        if int_len <= 0 {
            digits = digits[int_len.max(0)..].to_vec();
            scale = 0;
        }

        Some(Decimal {
            negative,
            digits,
            scale,
        })
    }
}

// ---------- internal helpers ----------

fn normalize(mut d: Decimal) -> Decimal {
    let mut start = 0;
    while start < d.digits.len() && d.digits[start] == 0 {
        start += 1;
    }

    if start == d.digits.len() {
        return Decimal {
            negative: false,
            digits: vec![0],
            scale: 0,
        };
    }

    let mut digits = d.digits[start..].to_vec();
    let mut scale = d.scale;

    let int_len = digits.len() - scale;
    if int_len <= 0 {
        digits = digits[int_len.max(0)..].to_vec();
        scale = 0;
    }

    Decimal {
        negative: d.negative,
        digits,
        scale,
    }
}

/// Produce a digit vector with `max_scale` fractional digits.
fn pad(digits: &[u8], scale: usize, max_scale: usize) -> Vec<u8> {
    let target = digits.len() + (max_scale - scale);
    let mut result = digits.to_vec();
    result.resize(target, 0);
    result
}

/// Align both decimals to a common scale, returning (digits_a, digits_b, scale).
fn align(a: &Decimal, b: &Decimal) -> (Vec<u8>, Vec<u8>, usize) {
    let scale = a.scale.max(b.scale);
    let da = pad(&a.digits, a.scale, scale);
    let db = pad(&b.digits, b.scale, scale);
    (da, db, scale)
}

/// Compare two equally-scaled digit sequences as unsigned magnitudes.
fn compare_digits(a: &[u8], b: &[u8], scale: usize) -> Ordering {
    let a_int = a.len() - scale;
    let b_int = b.len() - scale;
    if a_int != b_int {
        return if a_int > b_int { Ordering::Greater } else { Ordering::Less };
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return if a[i] > b[i] { Ordering::Greater } else { Ordering::Less };
        }
    }
    Ordering::Equal
}

/// Full comparison honoring sign and scale.
fn compare(a: &Decimal, b: &Decimal) -> Ordering {
    let (da, db, scale) = align(a, b);
    let mag = compare_digits(&da, &db, scale);
    match mag {
        Ordering::Equal => {
            if a.negative != b.negative {
                if a.negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            } else {
                Ordering::Equal
            }
        }
        Ordering::Greater => {
            if a.negative {
                Ordering::Reverse
            } else {
                Ordering::Greater
            }
        }
        Ordering::Less => {
            if a.negative {
                Ordering::Less
            } else {
                Ordering::Reverse
            }
        }
    }
}

fn add_magnitude(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let mut result = vec![0u8; n];
    let mut carry = 0i32;
    for i in (0..n).rev() {
        let sum = a[i] as i32 + b[i] as i32 + carry;
        result[i] = (sum % 10) as u8;
        carry = sum / 10;
    }
    if carry > 0 {
        result.insert(0, carry as u8);
    }
    result
}

fn sub_magnitude(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let mut result = vec![0u8; n];
    let mut borrow = 0i32;
    for i in (0..n).rev() {
        let diff = a[i] as i32 - b[i] as i32 - borrow;
        if diff < 0 {
            result[i] = (diff + 10) as u8;
            borrow = 1;
        } else {
            result[i] = diff as u8;
            borrow = 0;
        }
    }
    result
}

fn mul_magnitude(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len();
    let m = b.len();
    let mut result = vec![0u8; n + m];
    for i in (0..n).rev() {
        let mut carry = 0i32;
        for j in (0..m).rev() {
            let pos = i + j + 1;
            let prod = a[i] as i32 * b[j] as i32 + result[pos] as i32 + carry;
            result[pos] = (prod % 10) as u8;
            carry = prod / 10;
        }
        result[i] = carry as u8;
    }
    result
}

fn digits_to_string(digits: &[u8]) -> String {
    let mut s = String::with_capacity(digits.len());
    for &d in digits {
        s.push((b'0' + d) as char);
    }
    s
}

// ---------- traits ----------

impl Add for Decimal {
    type Output = Decimal;

    fn add(mut self, rhs: Decimal) -> Decimal {
        let a = normalize(self);
        let b = normalize(rhs);
        let (da, db, scale) = align(&a, &b);

        let result = if !a.negative && !b.negative {
            Decimal {
                negative: false,
                digits: add_magnitude(&da, &db),
                scale,
            }
        } else if a.negative && b.negative {
            Decimal {
                negative: true,
                digits: add_magnitude(&da, &db),
                scale,
            }
        } else {
            match compare_digits(&da, &db, scale) {
                Ordering::Greater => {
                    Decimal {
                        negative: a.negative,
                        digits: sub_magnitude(&da, &db),
                        scale,
                    }
                }
                Ordering::Less => {
                    Decimal {
                        negative: b.negative,
                        digits: sub_magnitude(&db, &da),
                        scale,
                    }
                }
                Ordering::Equal => Decimal {
                    negative: false,
                    digits: vec![0],
                    scale: 0,
                },
            }
        };

        normalize(result)
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(mut self, rhs: Decimal) -> Decimal {
        let a = normalize(self);
        let mut b = normalize(rhs);
        b.negative = !b.negative;
        a + b
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(mut self, rhs: Decimal) -> Decimal {
        let a = normalize(self);
        let b = normalize(rhs);
        let digits = mul_magnitude(&a.digits, &b.digits);
        let scale = a.scale + b.scale;
        normalize(Decimal {
            negative: a.negative ^ b.negative,
            digits,
            scale,
        })
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        compare(self, other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(compare(self, other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        compare(self, other)
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        if self.negative {
            s.push('-');
        }
        let int_len = self.digits.len() - self.scale;
        if int_len > 0 {
            s.push_str(&digits_to_string(&self.digits[..int_len]));
        } else {
            s.push('0');
        }
        if self.scale > 0 {
            s.push('.');
            if int_len <= 0 {
                s.push_str(&"0".repeat(-int_len));
            }
            s.push_str(&digits_to_string(&self.digits[int_len..]));
        }
        write!(f, "{}", s)
    }
}

impl std::fmt::Debug for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
```

Cargo.toml (unchanged):

```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

Explanation of the approach:

- **Parsing** (`try_from`): strips an optional sign, integer part, and fractional part, then strips leading zeros. A value of zero collapses to `digits=[0], scale=0`.
- **Normalization** (`normalize`): removes leading zeros and, when the integer part is entirely zeros, drops it so the scale becomes 0 (e.g. `0.75` stores `digits=[7,5], scale=0`).
- **Comparison** (`compare`): aligns both numbers to the larger scale, compares magnitudes digit-by-digit (longer integer part wins, otherwise lexicographic), then applies sign logic.
- **Addition** (`Add`): same signs → add magnitudes; opposite signs → subtract the smaller magnitude from the larger, taking the larger magnitude's sign; equal magnitudes → 0.
- **Subtraction** (`Sub`): negates the subtrahend and adds.
- **Multiplication** (`Mul`): schoolbook big-integer multiplication, scales add, sign is XOR.

This gives exact results (e.g. `0.1 + 0.2 == 0.3`) with no floating-point involvement.