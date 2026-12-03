Looking at this problem, I need to implement an arbitrary-precision `Decimal` with exact arithmetic. My approach:

- Store as `sign`, `coeff` (digits in base-10, least-significant first), and `scale` (number of fractional digits)
- Normalize to a canonical form (no trailing/leading zeros) so equality/comparison is straightforward
- Implement `Add`, `Sub`, `Mul` by aligning scales and doing digit-level arithmetic
- Implement `PartialEq`, `PartialOrd`, `Eq`, `Ord` based on sign + magnitude

Let me write the complete implementation:

src/lib.rs
```rust
/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as:
///   value = sign * coeff * 10^(-scale)
/// where `coeff` is a vector of base-10 digits stored least-significant-first,
/// and `scale` is the number of digits after the decimal point.
pub struct Decimal {
    negative: bool,
    coeff: Vec<u8>, // least-significant digit first
    scale: usize,
}

impl Decimal {
    /// Create a new decimal from a string such as "1.5", "42", "-0.001", ".25".
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }

        let mut idx = 0usize;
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
            return None; // a bare sign
        }

        // Locate the decimal point, if any.
        let dot_pos = bytes[idx..].iter().position(|&b| b == b'.');
        let int_end = dot_pos.map_or(bytes.len(), |p| idx + p);
        let frac_start = dot_pos.map_or(bytes.len(), |p| idx + p + 1);

        let mut digits: Vec<u8> = Vec::new();
        let mut scale = 0usize;
        let mut any_digit = false;

        // Integer part (most significant first).
        let mut j = idx;
        while j < int_end {
            match bytes[j] {
                b'0'..=b'9' => {
                    digits.push(bytes[j] - b'0');
                    any_digit = true;
                }
                _ => return None,
            }
            j += 1;
        }

        // Fractional part.
        if dot_pos.is_some() {
            let mut k = frac_start;
            while k < bytes.len() {
                match bytes[k] {
                    b'0'..=b'9' => {
                        digits.push(bytes[k] - b'0');
                        any_digit = true;
                        scale += 1;
                    }
                    _ => return None,
                }
                k += 1;
            }
        }

        if !any_digit {
            return None;
        }

        // Reverse to least-significant-first.
        digits.reverse();

        let mut coeff = digits;
        let mut norm_scale = scale;
        normalize(&mut coeff, &mut norm_scale);

        Some(Decimal {
            negative,
            coeff,
            scale: norm_scale,
        })
    }

    /// Returns true if the decimal represents zero.
    pub fn is_zero(&self) -> bool {
        self.coeff.iter().all(|&d| d == 0)
    }
}

/// Put the coefficient/scale into canonical form:
/// - no leading zeros in the most-significant position,
/// - no trailing zeros in the fractional part (absorbed into scale),
/// - zero is represented as coeff = [0], scale = 0.
fn normalize(coeff: &mut Vec<u8>, scale: &mut usize) {
    if coeff.iter().all(|&d| d == 0) {
        *coeff = vec![0];
        *scale = 0;
        return;
    }

    // Trim most-significant zeros.
    while coeff.len() > 1 && *coeff.last().unwrap() == 0 {
        coeff.pop();
    }

    // Trim trailing (fractional) zeros, decreasing scale accordingly.
    while *scale > 0 && coeff[0] == 0 {
        coeff.remove(0);
        *scale -= 1;
    }
}

impl Decimal {
    /// Compare magnitudes (ignoring sign) after aligning scales.
    fn compare_mag(a: &Decimal, b: &Decimal) -> std::cmp::Ordering {
        match a.scale.cmp(&b.scale) {
            std::cmp::Ordering::Equal => compare_coeffs(&a.coeff, &b.coeff),
            std::cmp::Ordering::Less => {
                let mut a = a.coeff.clone();
                for _ in 0..(b.scale - a.scale) {
                    a.push(0);
                }
                compare_coeffs(&a, &b.coeff)
            }
            std::cmp::Ordering::Greater => {
                let mut b = b.coeff.clone();
                for _ in 0..(a.scale - b.scale) {
                    b.push(0);
                }
                compare_coeffs(&a.coeff, &b)
            }
        }
    }
}

/// Compare two least-significant-first base-10 digit vectors as integers.
fn compare_coeffs(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
    let a_len = significant_len(a);
    let b_len = significant_len(b);
    if a_len != b_len {
        return a_len.cmp(&b_len);
    }
    for i in (0..a_len).rev() {
        match a[i].cmp(&b[i]) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

fn significant_len(v: &[u8]) -> usize {
    let mut len = v.len();
    while len > 0 && v[len - 1] == 0 {
        len -= 1;
    }
    len
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        if self.negative != other.negative {
            // Only -0 == 0 case differs; treat -0 as 0.
            if self.is_zero() && other.is_zero() {
                return true;
            }
            return false;
        }
        self.scale == other.scale && self.coeff == other.coeff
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
        if self.is_zero() && other.is_zero() {
            return std::cmp::Ordering::Equal;
        }
        match self.negative.cmp(&other.negative) {
            std::cmp::Ordering::Equal => {
                // Same sign: compare magnitudes; negate if negative.
                let ord = Decimal::compare_mag(self, other);
                if self.negative {
                    ord.reverse()
                } else {
                    ord
                }
            }
            other_ord => other_ord,
        }
    }
}

/// Add two decimals with equal (aligned) scales. Assumes self.scale == other.scale.
fn add_aligned(a: &Decimal, b: &Decimal) -> Decimal {
    let scale = a.scale;
    let mut result: Vec<u8> = Vec::with_capacity(a.coeff.len().max(b.coeff.len()) + 1);
    let mut carry = 0u16;
    let max_len = a.coeff.len().max(b.coeff.len());
    for i in 0..max_len {
        let da = a.coeff.get(i).copied().unwrap_or(0) as u16;
        let db = b.coeff.get(i).copied().unwrap_or(0) as u16;
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
    }
    if carry > 0 {
        result.push(carry as u8);
    }
    let negative = a.negative; // both have the same sign here
    let mut coeff = result;
    let mut sc = scale;
    normalize(&mut coeff, &mut sc);
    Decimal {
        negative,
        coeff,
        scale: sc,
    }
}

/// Subtract two decimals with equal (aligned) scales, assuming self >= other in magnitude.
fn sub_aligned(a: &Decimal, b: &Decimal) -> Decimal {
    let scale = a.scale;
    let mut result: Vec<u8> = Vec::with_capacity(a.coeff.len());
    let mut borrow = 0i16;
    let max_len = a.coeff.len().max(b.coeff.len());
    for i in 0..max_len {
        let da = a.coeff.get(i).copied().unwrap_or(0) as i16;
        let db = b.coeff.get(i).copied().unwrap_or(0) as i16;
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    let mut coeff = result;
    let mut sc = scale;
    normalize(&mut coeff, &mut sc);
    Decimal {
        negative: false,
        coeff,
        scale: sc,
    }
}

fn mul_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.iter().all(|&d| d == 0) || b.iter().all(|&d| d == 0) {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().enumerate() {
        let mut carry = 0u16;
        for (j, &db) in b.iter().enumerate() {
            let cur = result[i + j] as u16 + da as u16 * db as u16 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        if carry > 0 {
            result[i + b.len()] += carry as u8;
        }
    }
    result
}

impl std::ops::Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        if self.negative == rhs.negative {
            // Same sign: align scales and add magnitudes.
            let (a, b) = align_scale(self, rhs);
            add_aligned(&a, &b)
        } else {
            // Different signs: subtract smaller magnitude from larger.
            let (a, b) = align_scale(self, rhs);
            match Decimal::compare_mag(&a, &b) {
                std::cmp::Ordering::Equal => Decimal::from_coeff_sign_scale(vec![0], 0, false),
                std::cmp::Ordering::Greater => {
                    let r = sub_aligned(&a, &b);
                    Decimal {
                        negative: a.negative,
                        coeff: r.coeff,
                        scale: r.scale,
                    }
                }
                std::cmp::Ordering::Less => {
                    let r = sub_aligned(&b, &a);
                    Decimal {
                        negative: b.negative,
                        coeff: r.coeff,
                        scale: r.scale,
                    }
                }
            }
        }
    }
}

impl std::ops::Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        self + Decimal {
            negative: rhs.negative,
            coeff: rhs.coeff.clone(),
            scale: rhs.scale,
        }
    }
}

impl std::ops::Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let coeff = mul_digits(&self.coeff, &rhs.coeff);
        let scale = self.scale + rhs.scale;
        let negative = self.negative != rhs.negative;
        let mut c = coeff;
        let mut s = scale;
        normalize(&mut c, &mut s);
        Decimal {
            negative,
            coeff: c,
            scale: s,
        }
    }
}

impl Decimal {
    fn from_coeff_sign_scale(coeff: Vec<u8>, scale: usize, negative: bool) -> Decimal {
        Decimal {
            negative,
            coeff,
            scale,
        }
    }
}

/// Clone two decimals so they share the same (larger) scale.
fn align_scale(a: Decimal, b: Decimal) -> (Decimal, Decimal) {
    if a.scale == b.scale {
        return (a, b);
    }
    if a.scale < b.scale {
        let mut a = a;
        for _ in 0..(b.scale - a.scale) {
            a.coeff.push(0);
        }
        a.scale = b.scale;
        (a, b)
    } else {
        let mut b = b;
        for _ in 0..(a.scale - b.scale) {
            b.coeff.push(0);
        }
        b.scale = a.scale;
        (a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Decimal {
        Decimal::try_from(s).unwrap()
    }

    #[test]
    fn basics() {
        assert!(d("0.1") + d("0.2") == d("0.3"));
        assert!(d("1.5") - d("0.5") == d("1.0"));
        assert!(d("2") * d("3") == d("6"));
        assert!(d("0.5") * d("0.5") == d("0.25"));
        assert!(d("1") < d("2"));
        assert!(d("3") > d("2"));
        assert!(d("-1.0") == d("-1"));
        assert!(d("-0.0") == d("0"));
    }
}
```

Cargo.toml (unchanged, no new dependencies):

Cargo.toml
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

**Key design decisions:**

1. **Representation** (`sign`, `coeff` LSB-first digits, `scale`): This cleanly separates the integer mantissa from the decimal point position, making exact arithmetic possible.

2. **Normalization**: Converts every parsed decimal into a canonical form (trim leading zeros, absorb trailing fractional zeros into the scale, represent zero as `[0]`/scale 0). This makes `PartialEq` a simple field comparison and equality like `1.0 == 1 == 1.00` works.

3. **Addition/Subtraction**: Align scales (pad the smaller-scale operand with trailing zeros = multiply by 10), then do manual carry/borrow digit arithmetic. Sign handling follows the standard "add magnitudes if same sign, subtract if different" rule.

4. **Multiplication**: Multiply digit vectors (schoolbook algorithm with carry), add the scales, and OR the signs.

5. **Comparison**: Signs first, then magnitudes after aligning scales; negative numbers reverse the magnitude ordering. `Ord` is total, so both `Ord` and `Eq` are implemented.