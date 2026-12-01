Looking at this task, I need to implement an arbitrary-precision decimal type with big-integer arithmetic internally.

My approach:
- Store as `sign × coefficient × 10^(-scale)` where coefficient is a base-10⁹ big integer (little-endian `Vec<u32>`)
- Implement big-int add/sub/mul/cmp helpers
- Align scales for add/sub, multiply coefficients & add scales for mul
- Handle parsing including scientific notation

```rust
path/to/file.rs
```

Wait, the correct path:

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

const BASE: u64 = 1_000_000_000; // 10^9

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// A decimal is stored as `(-1)^is_negative * value(digits) * 10^(-scale)`,
/// where `digits` is a big integer in base 10^9 (little-endian, index 0 is
/// the least significant group).
pub struct Decimal {
    is_negative: bool,
    digits: Vec<u32>,
    scale: i64,
}

impl Decimal {
    /// Create a decimal from a string representation.
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }

        // Sign
        let (is_negative, rest) = match s.chars().next() {
            Some('+') => (false, &s[1..]),
            Some('-') => (true, &s[1..]),
            Some(_) => (false, s),
            None => return None,
        };
        if rest.is_empty() {
            return None;
        }

        // Split mantissa and exponent
        let (mantissa, exp_str) = match rest.find(|c| c == 'e' || c == 'E') {
            Some(p) => (&rest[..p], Some(rest[p + 1..].trim())),
            None => (rest, None),
        };

        // Split integer and fractional parts
        let (int_part, frac_part) = match mantissa.find('.') {
            Some(p) => (&mantissa[..p], &mantissa[p + 1..]),
            None => (mantissa, ""),
        };

        // Validate
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if !int_part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if !frac_part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }

        // Exponent
        let exp_offset: i64 = match exp_str {
            Some(e) => {
                if e.is_empty() {
                    return None;
                }
                match e.parse::<i64>() {
                    Ok(v) => v,
                    Err(_) => return None,
                }
            }
            None => 0,
        };

        // Build the raw coefficient string
        let mut all_digits = String::new();
        all_digits.push_str(int_part);
        all_digits.push_str(frac_part);

        let trimmed: String = all_digits.trim_start_matches('0').to_string();
        let mut scale = frac_part.len() as i64 - exp_offset;

        if trimmed.is_empty() {
            // Zero is always represented as positive
            return Some(Decimal {
                is_negative: false,
                digits: vec![0],
                scale: 0,
            });
        }

        let mut digits = digits_to_base9(&trimmed);
        if scale < 0 {
            digits = shift_left(&digits, (-scale) as usize);
            scale = 0;
        }

        Some(Decimal {
            is_negative,
            digits,
            scale,
        })
    }
}

// ---- Big integer helpers (base 10^9, little-endian) ----

fn normalize(mut digits: Vec<u32>) -> Vec<u32> {
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
    }
    digits
}

fn is_zero_digits(digits: &[u32]) -> bool {
    digits.iter().all(|&d| d == 0)
}

fn cmp_big(a: &[u32], b: &[u32]) -> Ordering {
    let mut ai = a.len();
    while ai > 0 && a[ai - 1] == 0 {
        ai -= 1;
    }
    let mut bi = b.len();
    while bi > 0 && b[bi - 1] == 0 {
        bi -= 1;
    }
    if ai != bi {
        return if ai < bi { Ordering::Less } else { Ordering::Greater };
    }
    for i in (0..ai).rev() {
        if a[i] != b[i] {
            return if a[i] < b[i] { Ordering::Less } else { Ordering::Greater };
        }
    }
    Ordering::Equal
}

fn add_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    let n = a.len().max(b.len());
    let mut result = Vec::with_capacity(n + 1);
    let mut carry: u64 = 0;
    for i in 0..n {
        let av = if i < a.len() { a[i] as u64 } else { 0 };
        let bv = if i < b.len() { b[i] as u64 } else { 0 };
        let sum = av + bv + carry;
        result.push((sum % BASE) as u32);
        carry = sum / BASE;
    }
    if carry > 0 {
        result.push(carry as u32);
    }
    result
}

fn sub_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(a.len());
    let mut borrow: i64 = 0;
    for i in 0..a.len() {
        let av = a[i] as i64;
        let bv = if i < b.len() { b[i] as i64 } else { 0 };
        let mut diff = av - bv - borrow;
        if diff < 0 {
            diff += BASE as i64;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u32);
    }
    normalize(result)
}

fn mul_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() || is_zero_digits(a) || is_zero_digits(b) {
        return vec![0];
    }
    let mut result = vec![0u32; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry: u64 = 0;
        let av = a[i] as u64;
        for j in 0..b.len() {
            let cur = result[i + j] as u64 + av * (b[j] as u64) + carry;
            result[i + j] = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = result[k] as u64 + carry;
            result[k] = (cur % BASE) as u32;
            carry = cur / BASE;
            k += 1;
        }
    }
    normalize(result)
}

fn shift_left(digits: &[u32], shift: usize) -> Vec<u32> {
    if digits.is_empty() || is_zero_digits(digits) {
        return vec![0];
    }
    let groups = shift / 9;
    let rem = shift % 9;
    let factor = 10u64.pow(rem as u32);

    let mut result: Vec<u32> = Vec::with_capacity(digits.len() + groups + 1);
    let mut carry: u64 = 0;
    for &d in digits {
        let cur = d as u64 * factor + carry;
        result.push((cur % BASE) as u32);
        carry = cur / BASE;
    }
    if carry > 0 {
        result.push(carry as u32);
    }

    let mut final_result = vec![0u32; groups];
    final_result.extend(result);
    final_result
}

fn digits_to_base9(s: &str) -> Vec<u32> {
    let bytes: Vec<char> = s.chars().collect();
    let mut chunks: Vec<String> = Vec::new();
    let mut i = bytes.len();
    while i > 0 {
        let start = if i - 9 > 0 { i - 9 } else { 0 };
        let chunk: String = bytes[start..i].iter().collect();
        chunks.push(chunk);
        i = start;
    }
    chunks
        .iter()
        .map(|c| c.parse::<u32>().expect("valid base-10^9 group"))
        .collect()
}

fn align_coeffs(a: &Decimal, b: &Decimal) -> (Vec<u32>, Vec<u32>) {
    if a.scale == b.scale {
        (a.digits.clone(), b.digits.clone())
    } else if a.scale > b.scale {
        (a.digits.clone(), shift_left(&b.digits, (a.scale - b.scale) as usize))
    } else {
        (shift_left(&a.digits, (b.scale - a.scale) as usize), b.digits.clone())
    }
}

fn cmp_value(a: &Decimal, b: &Decimal) -> Ordering {
    let (ca, cb) = align_coeffs(a, b);
    let mag = cmp_big(&ca, &cb);

    match (a.is_negative, b.is_negative) {
        (false, false) => mag,
        (true, true) => match mag {
            Ordering::Less => Ordering::Greater,
            Ordering::Equal => Ordering::Equal,
            Ordering::Greater => Ordering::Less,
        },
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
    }
}

impl Decimal {
    fn is_zero(&self) -> bool {
        is_zero_digits(&self.digits)
    }

    fn from_parts(is_negative: bool, digits: Vec<u32>, scale: i64) -> Decimal {
        let digits = normalize(digits);
        let is_negative = if is_zero_digits(&digits) { false } else { is_negative };
        Decimal {
            is_negative,
            digits,
            scale,
        }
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
        cmp_value(self, other)
    }
}

impl Add for Decimal {
    type Output = Decimal;

    fn add(self, rhs: Decimal) -> Decimal {
        let (a, b, scale) = {
            let (ca, cb) = align_coeffs(&self, &rhs);
            (ca, cb, self.scale.max(rhs.scale))
        };

        if self.is_negative == rhs.is_negative {
            let sum = add_big(&a, &b);
            Decimal::from_parts(self.is_negative, sum, scale)
        } else {
            match cmp_big(&a, &b) {
                Ordering::Equal => Decimal::from_parts(false, vec![0], scale),
                Ordering::Greater => {
                    let diff = sub_big(&a, &b);
                    Decimal::from_parts(self.is_negative, diff, scale)
                }
                Ordering::Less => {
                    let diff = sub_big(&b, &a);
                    Decimal::from_parts(rhs.is_negative, diff, scale)
                }
            }
        }
    }
}

impl Sub for Decimal {
    type Output = Decimal;

    fn sub(self, rhs: Decimal) -> Decimal {
        let mut neg = rhs;
        neg.is_negative = !neg.is_negative;
        self + neg
    }
}

impl Mul for Decimal {
    type Output = Decimal;

    fn mul(self, rhs: Decimal) -> Decimal {
        let product = mul_big(&self.digits, &rhs.digits);
        let mut scale = self.scale + rhs.scale;
        let mut digits = product;
        if scale < 0 {
            digits = shift_left(&digits, (-scale) as usize);
            scale = 0;
        }
        Decimal::from_parts(self.is_negative != rhs.is_negative, digits, scale)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_negative {
            write!(f, "-")?;
        }
        let s = digits_to_string(&self.digits, self.scale);
        write!(f, "{}", s)
    }
}

fn digits_to_string(digits: &[u32], scale: i64) -> String {
    let mut coeff_str = String::new();
    if !is_zero_digits(digits) {
        coeff_str.push_str(&digits[digits.len() - 1].to_string());
        for i in (0..digits.len() - 1).rev() {
            coeff_str.push_str(&format!("{:09}", digits[i]));
        }
    } else {
        coeff_str.push('0');
    }

    if scale <= 0 {
        for _ in 0..(-scale) {
            coeff_str.push('0');
        }
        coeff_str
    } else {
        while coeff_str.len() <= scale as usize {
            coeff_str.insert(0, '0');
        }
        let point = coeff_str.len() - scale as usize;
        let (int_part, frac_part) = coeff_str.split_at(point);
        format!("{}.{}", int_part, frac_part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Decimal {
        Decimal::try_from(s).unwrap()
    }

    #[test]
    fn basic() {
        assert_eq!(d("0.1") + d("0.2"), d("0.3"));
        assert_ne!(d("0.1") + d("0.2"), d("0.30000000000000004"));
        assert!(d("0.1") + d("0.2") == d("0.3"));
        assert!(d("0.1") < d("0.2"));
        assert!(d("0.2") > d("0.1"));
        assert_eq!(d("1.5") * d("2.0"), d("3.0"));
        assert_eq!(d("5") - d("2"), d("3"));
    }

    #[test]
    fn parse() {
        assert_eq!(d(".5"), d("0.5"));
        assert_eq!(d("5."), d("5"));
        assert_eq!(d("1.23e2"), d("123"));
        assert_eq!(d("1.23e-1"), d("0.123"));
        assert!(Decimal::try_from("").is_none());
        assert!(Decimal::try_from("+").is_none());
        assert!(Decimal::try_from("1.2.3").is_none());
        assert!(Decimal::try_from("abc").is_none());
        assert!(Decimal::try_from("1e").is_none());
    }
}
```

Cargo.toml (unchanged):

Cargo.toml
```toml
[package]
edition = "2021"
name = "decimal"
version = "0.1.0"
```

Key design decisions:
- **Representation**: `sign × coefficient × 10^(-scale)`, coefficient stored as base-10⁹ little-endian `Vec<u32>` for efficient big-integer math.
- **Parsing**: handles optional sign, integer/fractional parts, leading dots (`0.5`), trailing dots (`5.`), and scientific notation (`1.23e2`).
- **Arithmetic**: add/sub align scales then add/subtract coefficients; mul multiplies coefficients and adds scales (shifting when the result scale would be negative).
- **Normalization**: trailing zero groups are trimmed, and zero is always canonicalized as positive so equality/ordering are consistent.
- **Ordering**: aligns coefficients and compares by magnitude with sign handling, giving a total order (implements both `Ord`/`Eq` and `PartialOrd`/`PartialEq`).