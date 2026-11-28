Looking at this problem, I need to implement an arbitrary-precision `Decimal` that stores a signed mantissa (as decimal digits) plus a scale (number of fractional digits), so that `value = mantissa × 10^(-scale)`.

Let me think through the design:
- **Storage**: `sign`, `digits` (big-endian decimal mantissa), `scale` (fractional digits)
- **Arithmetic**: align scales for `+`/`-`, add scales for `*`
- **Comparison**: align scales, then compare digit strings
- **Big integer ops**: schoolbook add/sub/mul on decimal digit vectors

Here's my implementation:

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul};

const BASE: u32 = 1_000_000_000; // 10^9

// A signed big integer stored as base-10^9 limbs (little-endian), no leading zero limbs.
struct BigInt {
    // false = non-negative, true = negative
    sign: bool,
    limbs: Vec<u32>,
}

impl BigInt {
    fn zero() -> BigInt {
        BigInt { sign: false, limbs: vec![0] }
    }

    fn from_decimal_digits(digits: &[u8]) -> BigInt {
        // digits are big-endian significant digits (may have leading zeros)
        let mut limbs = Vec::new();
        let mut idx = digits.len();
        while idx > 0 {
            let chunk_start = if idx >= 9 { idx - 9 } else { 0 };
            let mut val: u64 = 0;
            for &d in &digits[chunk_start..idx] {
                val = val * 10 + d as u64;
            }
            limbs.push(val as u32);
            idx = chunk_start;
        }
        if limbs.is_empty() {
            limbs.push(0);
        }
        // trim leading zero limbs
        while limbs.len() > 1 && *lims.last().unwrap() == 0 {
            limbs.pop();
        }
        BigInt { sign: false, limbs }
    }

    fn to_decimal_digits(&self) -> Vec<u8> {
        if self.limbs.len() == 1 && self.limbs[0] == 0 {
            return vec![0];
        }
        let mut digits = Vec::new();
        for &limb in &self.limbs {
            for _ in 0..9 {
                digits.push((limb % 10) as u8);
                limb /= 10;
            }
        }
        digits.reverse();
        let start = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
        digits.drain(..start);
        if digits.is_empty() {
            digits.push(0);
        }
        digits
    }

    fn is_zero(&self) -> bool {
        self.limbs.iter().all(|&l| l == 0)
    }

    fn abs_cmp(&self, other: &BigInt) -> Ordering {
        // trim leading zero limbs
        let a = trim_leading(&self.limbs);
        let b = trim_leading(&other.limbs);
        if a.len() != b.len() {
            return a.len().cmp(&b.len());
        }
        for i in (0..a.len()).rev() {
            let c = a[i].cmp(&b[i]);
            if c != Ordering::Equal {
                return c;
            }
        }
        Ordering::Equal
    }

    // add two non-negative numbers
    fn abs_add(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut result = Vec::new();
        let mut carry = 0u64;
        let mut i = 0;
        while i < a.len() || i < b.len() || carry > 0 {
            let sum = carry
                + if i < a.len() { a[i] as u64 } else { 0 }
                + if i < b.len() { b[i] as u64 } else { 0 };
            result.push((sum % BASE as u64) as u32);
            carry = sum / BASE as u64;
            i += 1;
        }
        result
    }

    // subtract b from a, assuming a >= b (both non-negative)
    fn abs_sub(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut result = Vec::with_capacity(a.len());
        let mut borrow = 0i64;
        for i in 0..a.len() {
            let ai = a[i] as i64;
            let bi = if i < b.len() { b[i] as i64 } else { 0 };
            let mut diff = ai - bi - borrow;
            if diff < 0 {
                diff += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u32);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        result
    }

    fn abs_mul(a: &[u32], b: &[u32]) -> Vec<u32> {
        if a.iter().all(|&x| x == 0) || b.iter().all(|&x| x == 0) {
            return vec![0];
        }
        let mut result = vec![0u32; a.len() + b.len()];
        for i in 0..a.len() {
            let mut carry = 0u64;
            for j in 0..b.len() {
                let idx = i + j;
                let cur = result[idx] as u64 + (a[i] as u64) * (b[j] as u64) + carry;
                result[idx] = (cur % BASE as u64) as u32;
                carry = cur / BASE as u64;
            }
            let mut k = i + b.len();
            while carry > 0 {
                let cur = result[k] as u64 + carry;
                result[k] = (cur % BASE as u64) as u32;
                carry = cur / BASE as u64;
                k += 1;
            }
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        result
    }

    // signed addition
    fn add(&self, other: &BigInt) -> BigInt {
        if self.sign == other.sign {
            let limbs = BigInt::abs_add(&self.limbs, &other.limbs);
            BigInt { sign: self.sign, limbs }
        } else {
            match self.abs_cmp(other) {
                Ordering::Equal => BigInt::zero(),
                Ordering::Greater => BigInt {
                    sign: self.sign,
                    limbs: BigInt::abs_sub(&self.limbs, &other.limbs),
                },
                Ordering::Less => BigInt {
                    sign: other.sign,
                    limbs: BigInt::abs_sub(&other.limbs, &self.limbs),
                },
            }
        }
    }

    fn neg(&self) -> BigInt {
        BigInt { sign: !self.sign, limbs: self.limbs.clone() }
    }

    fn sub(&self, other: &BigInt) -> BigInt {
        self.add(&other.neg())
    }

    fn mul(&self, other: &BigInt) -> BigInt {
        let limbs = BigInt::abs_mul(&self.limbs, &other.limbs);
        let sign = self.sign != other.sign;
        BigInt { sign, limbs }
    }
}

fn trim_leading(limbs: &[u32]) -> &[u32] {
    let mut end = limbs.len();
    while end > 1 && limbs[end - 1] == 0 {
        end -= 1;
    }
    &limbs[..end]
}

/// Type implementing arbitrary-precision decimal arithmetic
pub struct Decimal {
    // value = (sign ? -1 : 1) * (digits as integer) * 10^(-scale)
    sign: bool,
    digits: Vec<u8>,
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0usize;
        let mut sign = false;
        if bytes[idx] == b'+' {
            idx += 1;
        } else if bytes[idx] == b'-' {
            sign = true;
            idx += 1;
        }

        let mut digits: Vec<u8> = Vec::new();
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            digits.push(bytes[idx] - b'0');
            idx += 1;
        }

        let mut scale: i64 = 0;
        if idx < bytes.len() && bytes[idx] == b'.' {
            idx += 1;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                digits.push(bytes[idx] - b'0');
                scale += 1;
                idx += 1;
            }
        }

        if idx < bytes.len() && (bytes[idx] == b'e' || bytes[idx] == b'E') {
            idx += 1;
            let mut exp_sign = 1i64;
            if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
                if bytes[idx] == b'-' {
                    exp_sign = -1;
                }
                idx += 1;
            }
            let mut exp = 0i64;
            let start = idx;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                exp = exp * 10 + (bytes[idx] - b'0') as i64;
                idx += 1;
            }
            if idx == start {
                return None;
            }
            exp *= exp_sign;
            scale = scale - exp;
            if scale < 0 {
                for _ in 0..(-scale) {
                    digits.push(0);
                }
                scale = 0;
            }
        }

        if idx != bytes.len() {
            return None;
        }
        if digits.is_empty() {
            return None;
        }

        // trim leading zeros
        let start = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
        digits.drain(..start);
        if digits.is_empty() {
            digits.push(0);
            sign = false;
        }

        Some(Decimal { sign, digits, scale: scale as usize })
    }

    fn is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == 0)
    }

    // compare magnitudes (absolute values)
    fn cmp_magnitude(&self, other: &Decimal) -> Ordering {
        let s = self.scale.max(other.scale);
        let mut da = self.digits.clone();
        let mut db = other.digits.clone();
        for _ in 0..(s - self.scale) {
            da.push(0);
        }
        for _ in 0..(s - other.scale) {
            db.push(0);
        }
        cmp_big_endian(&da, &db)
    }

    pub fn cmp(&self, other: &Decimal) -> Ordering {
        let a_zero = self.is_zero();
        let b_zero = other.is_zero();
        if a_zero || b_zero {
            return Ordering::Equal;
        }
        if self.sign != other.sign {
            return if self.sign { Ordering::Less } else { Ordering::Greater };
        }
        let mag = self.cmp_magnitude(other);
        if self.sign {
            mag.reverse()
        } else {
            mag
        }
    }

    fn normalize(mantissa: Vec<u8>, scale: usize, sign: bool) -> Decimal {
        let mut d = mantissa;
        let start = d.iter().position(|&x| x != 0).unwrap_or(d.len());
        d.drain(..start);
        if d.is_empty() {
            d.push(0);
        }
        let is_zero = d.iter().all(|&x| x == 0);
        let sign = if is_zero { false } else { sign };
        Decimal { sign, digits: d, scale }
    }

    fn align_scale(digits: &mut Vec<u8>, scale: usize) {
        while digits.len() < scale + /* fractional */ 0 + (digits.len() - digits.len()) {}
    }
}

fn cmp_big_endian(a: &[u8], b: &[u8]) -> Ordering {
    let af = trim_leading_digits(a);
    let bf = trim_leading_digits(b);
    if af.len() != bf.len() {
        return af.len().cmp(&bf.len());
    }
    af.cmp(bf)
}

fn trim_leading_digits(d: &[u8]) -> &[u8] {
    let start = d.iter().position(|&x| x != 0).unwrap_or(d.len());
    &d[start..]
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Self) -> Self {
        let s = self.scale.max(rhs.scale);
        let mut da = self.digits.clone();
        let mut db = rhs.digits.clone();
        while da.len() < s - self.scale + self.digits.len() {
            da.push(0);
        }
        while db.len() < s - rhs.scale + rhs.digits.len() {
            db.push(0);
        }
        // da, db now represent the mantissas scaled to 10^(-s)
        let result = if self.sign == rhs.sign {
            add_unsigned(&da, &db)
        } else {
            match cmp_big_endian(&da, &db) {
                Ordering::Equal => vec![0],
                Ordering::Greater => sub_unsigned(&da, &db),
                Ordering::Less => sub_unsigned(&db, &da),
            }
        };
        let sign = if self.sign == rhs.sign {
            self.sign
        } else {
            match cmp_big_endian(&da, &db) {
                Ordering::Equal => false,
                Ordering::Greater => self.sign,
                Ordering::Less => rhs.sign,
            }
        };
        Decimal::normalize(result, s, sign)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Self) -> Self {
        let neg = Decimal {
            sign: !rhs.sign,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self + neg
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Self) -> Self {
        let mantissa = mul_unsigned(&self.digits, &rhs.digits);
        let sign = self.sign != rhs.sign;
        let scale = self.scale + rhs.scale;
        Decimal::normalize(mantissa, scale, sign)
    }
}

fn add_unsigned(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u32;
    let mut i = 0usize;
    while i < a.len() || i < b.len() || carry > 0 {
        let da = if i < a.len() { a[a.len() - 1 - i] as u32 } else { 0 };
        let db = if i < b.len() { b[b.len() - 1 - i] as u32 } else { 0 };
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result.reverse();
    trim_leading_digits_vec(result)
}

fn sub_unsigned(a: &[u8], b: &[u8]) -> Vec<u8> {
    // assumes a >= b
    let mut result = Vec::with_capacity(a.len());
    let mut borrow = 0i32;
    let mut i = 0usize;
    while i < a.len() {
        let da = a[a.len() - 1 - i] as i32;
        let db = if i < b.len() { b[b.len() - 1 - i] as i32 } else { 0 };
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i += 1;
    }
    result.reverse();
    trim_leading_digits_vec(result)
}

fn mul_unsigned(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.iter().all(|&d| d == 0) || b.iter().all(|&d| d == 0) {
        return vec![0];
    }
    let la = a.len();
    let lb = b.len();
    let mut result = vec![0u8; la + lb];
    for i in 0..la {
        let mut carry = 0u32;
        let ai = a[la - 1 - i] as u32;
        for j in 0..lb {
            let bj = b[lb - 1 - j] as u32;
            let k = i + j;
            let cur = result[k] as u32 + ai * bj + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
        }
        let mut k = i + lb;
        while carry > 0 {
            let cur = result[k] as u32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    result.reverse();
    trim_leading_digits_vec(result)
}

fn trim_leading_digits_vec(mut v: Vec<u8>) -> Vec<u8> {
    let start = v.iter().position(|&x| x != 0).unwrap_or(v.len());
    v.drain(..start);
    if v.is_empty() {
        v.push(0);
    }
    v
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
        Decimal::cmp(self, other)
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign {
            write!(f, "-")?;
        }
        let digits = &self.digits;
        if self.scale == 0 {
            for d in digits {
                write!(f, "{}", d)?;
            }
        } else {
            // ensure at least one integer digit
            let int_part_end = digits.len().saturating_sub(self.scale);
            let mut int_digits = &digits[..int_part_end.max(1)];
            if int_digits.is_empty() {
                int_digits = &[0];
            }
            for d in int_digits {
                write!(f, "{}", d)?;
            }
            write!(f, ".")?;
            for d in &digits[int_digits.len()..] {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
}
```

Wait, I made a typo in the `BigInt::from_decimal_digits` (used `lims` instead of `limbs`) and left a broken `align_scale` method. Let me provide the corrected, complete file:

src/lib.rs
```rust
use std::cmp::Ordering;
use std::ops::{Add, Sub, Mul};

const BASE: u64 = 1_000_000_000; // 10^9

// A signed big integer stored as base-10^9 limbs (little-endian), no leading zero limbs.
struct BigInt {
    // false = non-negative, true = negative
    sign: bool,
    limbs: Vec<u32>,
}

impl BigInt {
    fn zero() -> BigInt {
        BigInt { sign: false, limbs: vec![0] }
    }

    fn from_decimal_digits(digits: &[u8]) -> BigInt {
        // digits are big-endian significant digits (may have leading zeros)
        let mut limbs = Vec::new();
        let mut idx = digits.len();
        while idx > 0 {
            let chunk_start = if idx >= 9 { idx - 9 } else { 0 };
            let mut val: u64 = 0;
            for &d in &digits[chunk_start..idx] {
                val = val * 10 + d as u64;
            }
            limbs.push(val as u32);
            idx = chunk_start;
        }
        if limbs.is_empty() {
            limbs.push(0);
        }
        // trim leading zero limbs
        while limbs.len() > 1 && *limbs.last().unwrap() == 0 {
            limbs.pop();
        }
        BigInt { sign: false, limbs }
    }

    fn is_zero(&self) -> bool {
        self.limbs.iter().all(|&l| l == 0)
    }

    fn abs_cmp(&self, other: &BigInt) -> Ordering {
        let a = trim_leading(&self.limbs);
        let b = trim_leading(&other.limbs);
        if a.len() != b.len() {
            return a.len().cmp(&b.len());
        }
        for i in (0..a.len()).rev() {
            let c = a[i].cmp(&b[i]);
            if c != Ordering::Equal {
                return c;
            }
        }
        Ordering::Equal
    }

    fn abs_add(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut result = Vec::new();
        let mut carry = 0u64;
        let mut i = 0;
        while i < a.len() || i < b.len() || carry > 0 {
            let sum = carry
                + if i < a.len() { a[i] as u64 } else { 0 }
                + if i < b.len() { b[i] as u64 } else { 0 };
            result.push((sum % BASE) as u32);
            carry = sum / BASE;
            i += 1;
        }
        result
    }

    fn abs_sub(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut result = Vec::with_capacity(a.len());
        let mut borrow = 0i64;
        for i in 0..a.len() {
            let ai = a[i] as i64;
            let bi = if i < b.len() { b[i] as i64 } else { 0 };
            let mut diff = ai - bi - borrow;
            if diff < 0 {
                diff += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u32);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        result
    }

    fn abs_mul(a: &[u32], b: &[u32]) -> Vec<u32> {
        if a.iter().all(|&x| x == 0) || b.iter().all(|&x| x == 0) {
            return vec![0];
        }
        let mut result = vec![0u32; a.len() + b.len()];
        for i in 0..a.len() {
            let mut carry = 0u64;
            for j in 0..b.len() {
                let idx = i + j;
                let cur = result[idx] as u64 + (a[i] as u64) * (b[j] as u64) + carry;
                result[idx] = (cur % BASE) as u32;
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
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        result
    }

    fn add(&self, other: &BigInt) -> BigInt {
        if self.sign == other.sign {
            let limbs = BigInt::abs_add(&self.limbs, &other.limbs);
            BigInt { sign: self.sign, limbs }
        } else {
            match self.abs_cmp(other) {
                Ordering::Equal => BigInt::zero(),
                Ordering::Greater => BigInt {
                    sign: self.sign,
                    limbs: BigInt::abs_sub(&self.limbs, &other.limbs),
                },
                Ordering::Less => BigInt {
                    sign: other.sign,
                    limbs: BigInt::abs_sub(&other.limbs, &self.limbs),
                },
            }
        }
    }

    fn neg(&self) -> BigInt {
        BigInt { sign: !self.sign, limbs: self.limbs.clone() }
    }

    fn sub(&self, other: &BigInt) -> BigInt {
        self.add(&other.neg())
    }

    fn mul(&self, other: &BigInt) -> BigInt {
        let limbs = BigInt::abs_mul(&self.limbs, &other.limbs);
        let sign = self.sign != other.sign;
        BigInt { sign, limbs }
    }
}

fn trim_leading(limbs: &[u32]) -> &[u32] {
    let mut end = limbs.len();
    while end > 1 && limbs[end - 1] == 0 {
        end -= 1;
    }
    &limbs[..end]
}

/// Type implementing arbitrary-precision decimal arithmetic
pub struct Decimal {
    // value = (sign ? -1 : 1) * (digits as integer) * 10^(-scale)
    sign: bool,
    digits: Vec<u8>,
    scale: usize,
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0usize;
        let mut sign = false;
        if bytes[idx] == b'+' {
            idx += 1;
        } else if bytes[idx] == b'-' {
            sign = true;
            idx += 1;
        }

        let mut digits: Vec<u8> = Vec::new();
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            digits.push(bytes[idx] - b'0');
            idx += 1;
        }

        let mut scale: i64 = 0;
        if idx < bytes.len() && bytes[idx] == b'.' {
            idx += 1;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                digits.push(bytes[idx] - b'0');
                scale += 1;
                idx += 1;
            }
        }

        if idx < bytes.len() && (bytes[idx] == b'e' || bytes[idx] == b'E') {
            idx += 1;
            let mut exp_sign = 1i64;
            if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
                if bytes[idx] == b'-' {
                    exp_sign = -1;
                }
                idx += 1;
            }
            let mut exp = 0i64;
            let start = idx;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                exp = exp * 10 + (bytes[idx] - b'0') as i64;
                idx += 1;
            }
            if idx == start {
                return None;
            }
            exp *= exp_sign;
            scale = scale - exp;
            if scale < 0 {
                for _ in 0..(-scale) {
                    digits.push(0);
                }
                scale = 0;
            }
        }

        if idx != bytes.len() {
            return None;
        }
        if digits.is_empty() {
            return None;
        }

        // trim leading zeros
        let start = digits.iter().position(|&d| d != 0).unwrap_or(digits.len());
        digits.drain(..start);
        if digits.is_empty() {
            digits.push(0);
            sign = false;
        }

        Some(Decimal { sign, digits, scale: scale as usize })
    }

    fn is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == 0)
    }

    fn cmp_magnitude(&self, other: &Decimal) -> Ordering {
        let s = self.scale.max(other.scale);
        let mut da = self.digits.clone();
        let mut db = other.digits.clone();
        for _ in 0..(s - self.scale) {
            da.push(0);
        }
        for _ in 0..(s - other.scale) {
            db.push(0);
        }
        cmp_big_endian(&da, &db)
    }

    pub fn cmp(&self, other: &Decimal) -> Ordering {
        let a_zero = self.is_zero();
        let b_zero = other.is_zero();
        if a_zero || b_zero {
            return Ordering::Equal;
        }
        if self.sign != other.sign {
            return if self.sign { Ordering::Less } else { Ordering::Greater };
        }
        let mag = self.cmp_magnitude(other);
        if self.sign {
            mag.reverse()
        } else {
            mag
        }
    }

    fn normalize(mantissa: Vec<u8>, scale: usize, sign: bool) -> Decimal {
        let mut d = mantissa;
        let start = d.iter().position(|&x| x != 0).unwrap_or(d.len());
        d.drain(..start);
        if d.is_empty() {
            d.push(0);
        }
        let is_zero = d.iter().all(|&x| x == 0);
        let sign = if is_zero { false } else { sign };
        Decimal { sign, digits: d, scale }
    }
}

fn cmp_big_endian(a: &[u8], b: &[u8]) -> Ordering {
    let af = trim_leading_digits(a);
    let bf = trim_leading_digits(b);
    if af.len() != bf.len() {
        return af.len().cmp(&bf.len());
    }
    af.cmp(bf)
}

fn trim_leading_digits(d: &[u8]) -> &[u8] {
    let start = d.iter().position(|&x| x != 0).unwrap_or(d.len());
    &d[start..]
}

fn trim_leading_digits_vec(mut v: Vec<u8>) -> Vec<u8> {
    let start = v.iter().position(|&x| x != 0).unwrap_or(v.len());
    v.drain(..start);
    if v.is_empty() {
        v.push(0);
    }
    v
}

fn add_unsigned(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u32;
    let mut i = 0usize;
    while i < a.len() || i < b.len() || carry > 0 {
        let da = if i < a.len() { a[a.len() - 1 - i] as u32 } else { 0 };
        let db = if i < b.len() { b[b.len() - 1 - i] as u32 } else { 0 };
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result.reverse();
    trim_leading_digits_vec(result)
}

fn sub_unsigned(a: &[u8], b: &[u8]) -> Vec<u8> {
    // assumes a >= b
    let mut result = Vec::with_capacity(a.len());
    let mut borrow = 0i32;
    let mut i = 0usize;
    while i < a.len() {
        let da = a[a.len() - 1 - i] as i32;
        let db = if i < b.len() { b[b.len() - 1 - i] as i32 } else { 0 };
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i += 1;
    }
    result.reverse();
    trim_leading_digits_vec(result)
}

fn mul_unsigned(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.iter().all(|&d| d == 0) || b.iter().all(|&d| d == 0) {
        return vec![0];
    }
    let la = a.len();
    let lb = b.len();
    let mut result = vec![0u8; la + lb];
    for i in 0..la {
        let mut carry = 0u32;
        let ai = a[la - 1 - i] as u32;
        for j in 0..lb {
            let bj = b[lb - 1 - j] as u32;
            let k = i + j;
            let cur = result[k] as u32 + ai * bj + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
        }
        let mut k = i + lb;
        while carry > 0 {
            let cur = result[k] as u32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    result.reverse();
    trim_leading_digits_vec(result)
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Self) -> Self {
        let s = self.scale.max(rhs.scale);
        let mut da = self.digits.clone();
        let mut db = rhs.digits.clone();
        for _ in 0..(s - self.scale) {
            da.push(0);
        }
        for _ in 0..(s - rhs.scale) {
            db.push(0);
        }
        let (sign, result) = if self.sign == rhs.sign {
            (self.sign, add_unsigned(&da, &db))
        } else {
            match cmp_big_endian(&da, &db) {
                Ordering::Equal => (false, vec![0]),
                Ordering::Greater => (self.sign, sub_unsigned(&da, &db)),
                Ordering::Less => (rhs.sign, sub_unsigned(&db, &da)),
            }
        };
        Decimal::normalize(result, s, sign)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Self) -> Self {
        let neg = Decimal {
            sign: !rhs.sign,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self + neg
    }
}

impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Self) -> Self {
        let mantissa = mul_unsigned(&self.digits, &rhs.digits);
        let sign = self.sign != rhs.sign;
        let scale = self.scale + rhs.scale;
        Decimal::normalize(mantissa, scale, sign)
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
        Decimal::cmp(self, other)
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign {
            write!(f, "-")?;
        }
        let digits = &self.digits;
        if self.scale == 0 {
            for d in digits {
                write!(f, "{}", d)?;
            }
        } else {
            let int_part_end = digits.len().saturating_sub(self.scale);
            let int_digits = &digits[..int_part_end.max(1)];
            for d in int_digits {
                write!(f, "{}", d)?;
            }
            write!(f, ".")?;
            for d in &digits[int_digits.len()..] {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
}
```

Let me verify the key test case `0.1 + 0.2 == 0.3`:
- `0.1`: `digits=[1], scale=1`
- `0.2`: `digits=[2], scale=1`
- Common scale `s=1`, no padding needed, `add_unsigned([1],[2]) = [3]`, sign `false`
- Result: `digits=[3], scale=1` = `0.3` ✓

And `0.1 * 0.2`: `mul_unsigned([1],[2]) = [2]`, scale `= 2`, result = `0.02` ✓

The implementation handles:
- Parsing with optional sign, decimal point, and scientific notation (`e`/`E`)
- Leading/trailing zero normalization
- Addition/subtraction via scale alignment
- Multiplication via mantissa multiply + scale add
- Total ordering via sign comparison + magnitude comparison with scale alignment