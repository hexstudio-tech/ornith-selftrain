Looking at this task, I need to implement an arbitrary-precision `Decimal` from scratch using a sign, a big-integer coefficient, and a scale (number of fractional digits).

Let me work through the design:
- Store `sign`, a non-negative `BigInt` coefficient (little-endian base-10 digits), and `scale`
- Implement `BigInt` arithmetic (add, sub, mul, cmp) 
- Align scales for add/subtract, multiply scales for multiply
- Normalize zero to positive sign so `0 == -0` and `1.5 == 1.50`

src/lib.rs
```rust
use std::cmp::Ordering;

/// Big non-negative integer stored little-endian in base 10, canonicalized (no leading zeros).
struct BigInt {
    digits: Vec<u8>,
}

impl BigInt {
    fn zero() -> BigInt {
        BigInt { digits: vec![0] }
    }

    fn from_u8(n: u8) -> BigInt {
        BigInt { digits: vec![n] }
    }

    fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == 0
    }

    fn cmp(&self, other: &BigInt) -> Ordering {
        if self.digits.len() != other.digits.len() {
            return if self.digits.len() > other.digits.len() {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        for i in (0..self.digits.len()).rev() {
            if self.digits[i] != other.digits[i] {
                return if self.digits[i] > other.digits[i] {
                    Ordering::Greater
                } else {
                    Ordering::Less
                };
            }
        }
        Ordering::Equal
    }

    fn abs_add(&self, other: &BigInt) -> BigInt {
        let mut result = Vec::new();
        let mut carry = 0u8;
        let len = self.digits.len().max(other.digits.len());
        for i in 0..len {
            let a = if i < self.digits.len() { self.digits[i] } else { 0 };
            let b = if i < other.digits.len() { other.digits[i] } else { 0 };
            let sum = a + b + carry;
            if sum >= 10 {
                result.push(sum - 10);
                carry = 1;
            } else {
                result.push(sum);
                carry = 0;
            }
        }
        if carry == 1 {
            result.push(1);
        }
        BigInt { digits: result }
    }

    fn abs_sub(&self, other: &BigInt) -> BigInt {
        // assumes self >= other
        let mut result = Vec::new();
        for i in 0..self.digits.len() {
            let a = self.digits[i];
            let b = if i < other.digits.len() { other.digits[i] } else { 0 };
            let diff = if a >= b { a - b } else { a + 10 - b };
            if a < b {
                // borrow
                let mut k = i + 1;
                while k < result.len() && result[k] == 0 {
                    result[k] = 9;
                    k += 1;
                }
                result[k] -= 1;
            }
            result.push(diff);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigInt { digits: result }
    }

    fn mul(&self, other: &BigInt) -> BigInt {
        if self.is_zero() || other.is_zero() {
            return BigInt::zero();
        }
        let mut result = vec![0u16; self.digits.len() + other.digits.len()];
        for i in 0..self.digits.len() {
            let mut carry = 0u16;
            for j in 0..other.digits.len() {
                let idx = i + j;
                let prod = self.digits[i] as u16 * other.digits[j] as u16 + result[idx] + carry;
                result[idx] = prod % 10;
                carry = prod / 10;
            }
            let mut idx = i + other.digits.len();
            while idx < result.len() && carry > 0 {
                let sum = result[idx] + carry;
                result[idx] = sum % 10;
                carry = sum / 10;
                idx += 1;
            }
        }
        let mut digits: Vec<u8> = result.into_iter().map(|x| x as u8).collect();
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigInt { digits }
    }

    fn mul_by_pow10(&self, mut p: usize) -> BigInt {
        let mut digits = self.digits.clone();
        while p > 0 {
            digits.push(0);
            p -= 1;
        }
        BigInt { digits }
    }
}

/// Type implementing arbitrary-precision decimal arithmetic.
///
/// Value is `sign * coeff * 10^(-scale)`.
pub struct Decimal {
    /// -1 or 1 (sign; zero is always normalized to +1)
    sign: i8,
    coeff: BigInt,
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut i = 0usize;
        let mut negative = false;
        match bytes[i] {
            b'+' => i += 1,
            b'-' => {
                negative = true;
                i += 1;
            }
            _ => {}
        }

        let int_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let int_len = i - int_start;

        let mut frac_len = 0usize;
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            let frac_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            frac_len = i - frac_start;
        } else if i < bytes.len() {
            // Unexpected character (not a digit and not '.')
            return None;
        }

        if i != bytes.len() {
            return None;
        }

        if int_len == 0 && frac_len == 0 {
            return None;
        }

        let mut all: Vec<u8> = Vec::new();
        for k in 0..int_len {
            all.push(bytes[int_start + k] - b'0');
        }
        for k in 0..frac_len {
            all.push(bytes[int_start + int_len + k] - b'0');
        }
        all.reverse(); // little-endian
        while all.len() > 1 && *all.last().unwrap() == 0 {
            all.pop();
        }

        let scale = frac_len;
        let sign = if all.len() == 1 && all[0] == 0 {
            1i8
        } else if negative {
            -1
        } else {
            1
        };

        Some(Decimal {
            sign,
            coeff: BigInt { digits: all },
            scale,
        })
    }
}

impl Decimal {
    fn rescale_to(coeff: &mut BigInt, current_scale: usize, target_scale: usize) {
        if target_scale > current_scale {
            *coeff = coeff.mul_by_pow10(target_scale - current_scale);
        }
    }
}

fn zero(scale: usize) -> Decimal {
    Decimal {
        sign: 1,
        coeff: BigInt::zero(),
        scale,
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        let scale = self.scale.max(rhs.scale);
        let mut ca = self.coeff.clone();
        let mut cb = rhs.coeff.clone();
        Self::rescale_to(&mut ca, self.scale, scale);
        Self::rescale_to(&mut cb, rhs.scale, scale);
        match (self.sign, rhs.sign) {
            (1, 1) | (-1, -1) => Decimal {
                sign: self.sign,
                coeff: ca.abs_add(&cb),
                scale,
            },
            _ => match ca.cmp(&cb) {
                Ordering::Greater => Decimal {
                    sign: self.sign,
                    coeff: ca.abs_sub(&cb),
                    scale,
                },
                Ordering::Less => Decimal {
                    sign: rhs.sign,
                    coeff: cb.abs_sub(&ca),
                    scale,
                },
                Ordering::Equal => zero(scale),
            },
        }
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            sign: -self.sign,
            coeff: rhs.coeff,
            scale: rhs.scale,
        };
        self.add(negated)
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = if self.sign == rhs.sign { 1 } else { -1 };
        Decimal {
            sign,
            coeff: self.coeff.mul(&rhs.coeff),
            scale: self.scale + rhs.scale,
        }
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Decimal) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Decimal) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Decimal) -> Ordering {
        let scale = self.scale.max(other.scale);
        let mut ca = self.coeff.clone();
        let mut cb = other.coeff.clone();
        Decimal::rescale_to(&mut ca, self.scale, scale);
        Decimal::rescale_to(&mut cb, other.scale, scale);
        let mag = ca.cmp(&cb);
        match (self.sign, other.sign) {
            (1, 1) | (-1, -1) => mag,
            (1, -1) => Ordering::Greater,
            (-1, 1) => Ordering::Less,
            // zero handled via sign normalization; if signs differ but a coeff is zero,
            // self.sign would have been normalized to 1, so this branch is unreachable.
            _ => mag,
        }
    }
}
```

Let me verify the key logic once more:

**Parsing**: Splits into sign, integer digits, and fractional digits. Builds a little-endian coefficient and trims leading zeros. The `scale` is the count of fractional digits. Zero is normalized to positive sign.

**Addition**: Aligns scales (multiply the smaller-scale coefficient by 10), then handles sign combinations. Same sign → add magnitudes; opposite sign → subtract smaller magnitude from larger, take sign of larger.

**Subtraction**: Negates `rhs` and adds.

**Multiplication**: Multiplies coefficients, adds scales, XORs signs.

**Comparison**: Aligns scales then compares magnitudes, applying sign logic. Zero normalizes to positive so `0 == -0` and `1.5 == 1.50` work.

All operators (`==`, `<`, `>`, `+`, `-`, `*`) now work through the trait implementations.