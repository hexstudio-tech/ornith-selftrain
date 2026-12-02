Let me implement an arbitrary-precision `Decimal` class in Rust.

The key challenge is to represent arbitrary-precision decimal numbers exactly. Let me think about the representation.

A decimal number can be represented as:
- A sign
- A coefficient (arbitrary precision integer)
- A scale (number of digits after the decimal point)

For example, `0.1` can be represented as coefficient `1`, scale `1`. `0.2` is coefficient `2`, scale `1`. `0.3` is coefficient `3`, scale `1`.

For arbitrary precision, I need to use an arbitrary-precision integer. Since I can't use the `bigdecimal` crate, I need to implement my own big integer, or use something like `Vec<u8>` to store digits.

Let me think about the representation more carefully.

I'll represent a Decimal as:
- sign: bool (true for positive, false for negative)
- digits: a sequence of decimal digits
- scale: the number of digits after the decimal point

Actually, let me use a cleaner representation. Let me store:
- sign: i8 or bool
- A big integer as a `Vec<u8>` or `Vec<i16>` of digits (in some base)
- scale: usize

Let me think about what operations I need:
- `try_from(&str)`: parse a decimal string
- `PartialEq`, `Eq`
- `PartialOrd`, `Ord`
- `Add`, `Sub`, `Mul`

Let me design the internal representation. I'll store the number as:
- `sign: bool` (whether positive)
- `digits: Vec<u8>` — the significant digits (most significant first), no leading zeros except for value 0
- `scale: usize` — number of digits after the decimal point

To compare two decimals, I need to align their scales. Let me normalize.

Actually, let me think about this differently. A cleaner approach: store the number as a signed big integer times 10^(-scale). So value = (-1)^sign * integer * 10^(-scale).

Let me use a big integer class. I'll implement it using a `Vec<u8>` storing digits in base 10, or maybe base 100000000 for efficiency. But for simplicity and correctness, let me use base 10 digits first, then maybe optimize.

Actually, let me use a representation that makes arithmetic easier. Let me think.

Let me define a `BigInt`-like structure internally. Actually, I think the cleanest is:

Store Decimal as:
- `sign: bool` (false = positive)
- `mantissa: Vec<u8>` — digits of the integer part, little-endian or big-endian
- `scale: usize`

Hmm, let me think about how to do addition. To add two decimals with the same value representation `m1 * 10^(-s1)` and `m2 * 10^(-s2)`, I need to bring them to the same scale. If s1 <= s2, then value1 = m1 * 10^(s2-s1) * 10^(-s2). So I compute m1 * 10^(s2-s1) (append zeros) and add m2 to it.

So I need:
- Big integer addition
- Big integer multiplication by 10^k (append zeros)
- Big integer comparison
- Big integer multiplication (for Mul)
- Parsing

Let me implement a helper. I'll store the mantissa as a `Vec<u8>` in little-endian order (index 0 = least significant digit) in base 10. Actually, to make multiplication and addition easier, let me use a larger base.

Let me use base 10^9 (u32 digits). Actually, let me keep it simple with base 10 first, then I can optimize.

Hmm, let me reconsider. Let me use `Vec<u32>` where each element is a digit in base 10^9, little-endian.

Let me define internal functions:
- `add(&self, other)`: add two non-negative big integers
- `sub(&self, other)`: subtract (assumes self >= other)
- `mul(&self, other)`: multiply
- `cmp(&self, other)`: compare
- `mul_by_10_pow(k)`: multiply by 10^k

Let me implement these.

Actually, let me use a simpler representation to reduce bugs. Let me store digits as `Vec<u8>` in base 10, little-endian. This is simple but slow for very large numbers. For a coding exercise, correctness matters more than speed. But let me use base 10^9 for reasonable efficiency.

Let me go with base 10^9.

```rust
const BASE: u64 = 1_000_000_000;

struct BigInt {
    // little-endian digits in base 10^9
    digits: Vec<u32>,
}
```

Wait, but I also need to handle the sign separately. Let me keep BigInt always non-negative, and store sign in Decimal.

Let me write the BigInt operations.

Addition:
```rust
fn add_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::new();
    let mut carry = 0u64;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry;
        if i < a.len() {
            sum += a[i] as u64;
        }
        if i < b.len() {
            sum += b[i] as u64;
        }
        result.push((sum % BASE) as u32);
        carry = sum / BASE;
        i += 1;
    }
    result
}
```

Subtraction (a >= b):
```rust
fn sub_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::new();
    let mut borrow = 0i64;
    let mut i = 0;
    while i < a.len() {
        let mut diff = a[i] as i64 - borrow;
        if i < b.len() {
            diff -= b[i] as i64;
        }
        if diff < 0 {
            diff += BASE as i64;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u32);
        i += 1;
    }
    // remove leading zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

Comparison:
```rust
fn cmp_big(a: &[u32], b: &[u32]) -> Ordering {
    // normalize? assume no leading zeros or handle it
    let na = a.len();
    let nb = b.len();
    if na != nb {
        return na.cmp(&nb);
    }
    let mut i = na;
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}
```

Multiplication:
```rust
fn mul_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return vec![0];
    }
    let mut result = vec![0u32; a.len() + b.len()];
    for (i, &ai) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &bj) in b.iter().enumerate() {
            let cur = result[i + j] as u64 + (ai as u64) * (bj as u64) + carry;
            result[i + j] = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        result[i + b.len()] += carry as u32;
    }
    // remove leading zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

Multiply by 10^k:
```rust
fn mul_by_10_pow(digits: &[u32], k: u32) -> Vec<u32> {
    // multiply by 10^k
    // This is like multiplying the whole number by 10^k
    // We can do it digit by digit
    if digits.is_empty() {
        return vec![0];
    }
    let mut result = digits.to_vec();
    let mut carry = 0u64;
    let mult = BASE... 
```

Hmm, multiplying by 10^k when k is large. Let me think. Actually, to multiply by 10^k, I can process it in chunks. Let me write a general multiply by a u64:

```rust
fn mul_by_u64(digits: &[u32], factor: u64) -> Vec<u32> {
    let mut result = vec![0u32; digits.len()];
    let mut carry = 0u64;
    for (i, &d) in digits.iter().enumerate() {
        let cur = result[i] as u64 + (d as u64) * factor + carry;
        result[i] = (cur % BASE) as u32;
        carry = cur / BASE;
    }
    while carry > 0 {
        result.push((carry % BASE) as u32);
        carry /= BASE;
    }
    result
}
```

To multiply by 10^k, I can break k into chunks of 9 (since BASE = 10^9). For each chunk of 9, multiply by 10^9. Then multiply by the remaining 10^(k mod 9).

```rust
fn mul_by_10_pow(digits: &[u32], k: u32) -> Vec<u32> {
    let mut result = digits.to_vec();
    let mut remaining = k;
    while remaining >= 9 {
        result = mul_by_u64(&result, 1_000_000_000);
        remaining -= 9;
    }
    if remaining > 0 {
        let factor = 10u64.pow(remaining);
        result = mul_by_u64(&result, factor);
    }
    // remove leading zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

OK this is getting complex. Let me just carefully implement the whole thing.

Now, the Decimal structure:
```rust
pub struct Decimal {
    sign: bool, // true = positive, false = negative
    digits: Vec<u32>, // little-endian base 10^9 mantissa
    scale: u32, // number of digits after decimal point
}
```

Wait, I need to think about normalization. Let me keep the mantissa without leading zeros (in the sense that the most significant base-10^9 digit is non-zero, except for zero itself which is [0]).

Let me think about `try_from`. Parsing a string like "123.456" or "0.001" or "-1.5" or "100" or ".5" or "1e2"? The problem says decimal, so maybe no exponent. Let me handle the standard decimal notation without exponent. Actually, let me check what the tests might use. The typical exercism decimal tests use strings like "0.5", "1.5", "0.1", "0.2", "0.3", "123.456", etc. Let me handle optional sign, integer part, optional fractional part. No exponent to keep it simple, but I could add exponent support. Let me support exponent too for robustness, but the basic tests probably don't need it. Let me keep it simple and not support exponent, but handle the standard cases.

Actually, let me support exponents just in case, since it's not too hard. Hmm, but let me focus on the standard decimal notation first.

Parsing:
```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    let mut sign = true;
    let bytes = input.as_bytes();
    let mut idx = 0;
    if bytes[idx] == b'+' {
        idx += 1;
    } else if bytes[idx] == b'-' {
        sign = false;
        idx += 1;
    }
    // Now parse integer part and fractional part
    // Find decimal point
    ...
}
```

Let me parse the integer part digits and fractional part digits.

```rust
    let mut int_digits = String::new();
    let frac_digits = String::new();
    // ...
```

Let me do it more directly. Let me collect the digit characters and determine the scale.

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut idx = 0;
    let mut sign = true;
    match bytes[idx] {
        b'+' => idx += 1,
        b'-' => { sign = false; idx += 1 }
        _ => {}
    }
    if idx >= bytes.len() {
        return None; // just a sign
    }
    
    // Parse digits
    let mut digits: Vec<u8> = Vec::new(); // significant digits, big-endian order (as chars)
    let mut dot_seen = false;
    let mut scale = 0u32;
    while idx < bytes.len() {
        match bytes[idx] {
            b'0'..=b'9' => {
                if dot_seen {
                    scale += 1;
                }
                digits.push(bytes[idx] - b'0');
                idx += 1;
            }
            b'.' => {
                if dot_seen {
                    return None; // multiple dots
                }
                dot_seen = true;
                idx += 1;
            }
            _ => return None, // invalid char
        }
    }
    if digits.is_empty() {
        return None; // no digits
    }
    
    // Remove leading zeros
    while digits.len() > 1 && digits[0] == 0 {
        digits.remove(0);
    }
    
    // Build mantissa in base 10^9, little-endian
    // digits is big-endian (most significant first)
    // Convert to base 10^9
    let mut mantissa = Vec::new(); // little-endian
    let mut current: u64 = 0;
    let mut current_len = 0;
    for &d in digits.iter().rev() {
        current = current + d as u64 * (10u64.pow(current_len as u32));
        current_len += 1;
        if current_len == 9 {
            mantissa.push(current as u32);
            current = 0;
            current_len = 0;
        }
    }
    if current_len > 0 {
        mantissa.push(current as u32);
    }
    if mantissa.is_empty() {
        mantissa.push(0);
    }
    
    Some(Decimal { sign, digits: mantissa, scale })
}
```

Wait, there's an issue with leading zeros and the scale. If input is "0.001", digits = [0, 0, 0, 1], scale = 3. After removing leading zeros, digits = [0, 0, 1]. Hmm, that changes the scale. Let me be careful.

Actually, leading zeros before the decimal point don't affect the value, but trailing zeros after removing... let me think.

"0.001": the integer part is "0", fractional part is "001". So digits collected = [0, 0, 0, 1], scale = 3 (three fractional digits). The value is 0.001 = 1 * 10^(-3).

If I remove leading zeros from [0,0,0,1] -> [0,0,1], that's wrong because that changes which digits are "leading". The value 001 as a sequence with scale 3 means 001/1000 = 1/1000. If I change to [0,1] with scale 3, that's 001... no wait.

Let me reconsider. The digits vector represents the full number without decimal point, and scale tells where the decimal point is. So "0.001" -> digits = [0,0,0,1] meaning "0001" with decimal point before last 3 digits: 0.001. The value = 0001 * 10^(-3) = 1 * 10^(-3).

If I remove leading zeros [0,0,0,1] -> [0,0,1], now it represents "001" with scale 3 = 001 * 10^(-3) = 1 * 10^(-3). Same value! Because leading zeros before the significant part don't change the value. So [0,0,1] with scale 3 = 1 * 10^-3. And [1] with scale 3 = 1 * 10^-3. Same.

Wait, but I need to be careful. [0,0,1] as a big-endian digit sequence = the number 001 = 1. With scale 3, value = 1 * 10^-3. Correct.

So removing leading zeros is fine as long as I don't remove too many. Removing all but one trailing... no, leading zeros. [0,0,0,1] -> [0,0,1] -> [1]? Let me remove only leading zeros: while len > 1 and first == 0, remove first. [0,0,0,1] -> [0,0,1] -> [0,1] -> [1]. Wait: [0,0,1]: first is 0, len > 1, remove -> [0,1]. [0,1]: first is 0, remove -> [1]. So [0,0,0,1] -> [1]. Value = 1, scale 3 = 0.001. Correct.

OK so removing leading zeros is fine.

But wait, there's a subtlety: if the number is exactly 0, like "0.0", digits = [0, 0], scale = 1. Remove leading zeros -> [0]. Value 0, scale 1. That's fine, sign should be positive (or we could make it +0). Let me set sign to positive for zero. Actually, let me handle: if the value is 0, set sign = true.

Now the mantissa conversion. For [1] with scale 3: digits = [1]. Convert: iterate reversed [1]: d=1, current = 0 + 1*10^0 = 1, current_len = 1. After loop, current_len = 1 > 0, push 1. mantissa = [1]. Good.

Let me double check the conversion for a larger number. Say digits = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0] (10 digits). Reversed: [0, 9, 8, 7, 6, 5, 4, 3, 2, 1].
- d=0, current = 0 + 0*1 = 0, len=1
- d=9, current = 0 + 9*10 = 90, len=2
- d=8, current = 0 + 8*100 = 800, len=3
- ...
- d=1 (the 10th, index 9), current_len before = 9, so 10^9... wait, current_len is 9 at this point? Let me recount.

After processing 9 digits (indices 0-8 of reversed), current_len = 9, and we push mantissa[0] = current (which is the value of digits 9..0 in base 10, i.e., the least significant 9 digits = 0*10^0 + 9*10^1 + ... + 3*10^8). Then reset current=0, current_len=0.
- Next d=1 (10th digit), current = 0 + 1*10^0 = 1, len=1.
- End. current_len=1>0, push mantissa[1] = 1.

So mantissa = [0987654320-ish, 1]. Let me verify: the number is 1234567890. In base 10^9: 1234567890 = 1 * 10^9 + 234567890. So mantissa = [234567890, 1]. And 0987654320 as u32 = 234567890. Yes! Correct.

Good.

Now comparison. To compare two Decimals, I need to bring them to the same scale, then compare the mantissas (with sign consideration).

```rust
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
```

Let me implement a `cmp` method.

To compare, align scales. Let s = max(scale_a, scale_b). Multiply each mantissa by 10^(s - scale) to bring to same scale, then compare mantissas.

But multiplying by 10^k can create large numbers. That's fine for correctness.

Actually, to avoid huge intermediate values, I could pad the shorter one. But padding means appending zeros in base 10 representation, which is different from base 10^9. Let me think.

If I have mantissa_a with scale_a and mantissa_b with scale_b, and I want to align to scale max. The one with smaller scale needs its mantissa multiplied by 10^(difference). In base 10^9, multiplying by 10^k changes the digits.

Alternatively, I can just compute the aligned mantissas and compare. Let me do that. It might be inefficient for very different scales but correctness-wise fine.

Actually, a cleaner way: to compare, I can normalize both to have the same scale by taking the max scale, and for the one with smaller scale, I multiply its mantissa by 10^(max - scale). Let me just do this.

```rust
fn scaled_mantissa(&self, target_scale: u32) -> Vec<u32> {
    if target_scale >= self.scale {
        mul_by_10_pow(&self.digits, target_scale - self.scale)
    } else {
        // shouldn't happen if target_scale is max
        // but handle: divide? For comparison we only call with max scale
        self.digits.clone()
    }
}
```

Since I always call with max scale, target_scale >= self.scale always. Good.

```rust
fn compare_mantissas(&self, other: &Decimal) -> Ordering {
    let max_scale = self.scale.max(other.scale);
    let a = self.scaled_mantissa(max_scale);
    let b = other.scaled_mantissa(max_scale);
    cmp_big(&a, &b)
}
```

Then:
```rust
fn full_cmp(&self, other: &Decimal) -> Ordering {
    // Handle zero sign
    let a_is_zero = self.digits == [0];
    let b_is_zero = other.digits == [0];
    if a_is_zero && b_is_zero {
        return Ordering::Equal;
    }
    if a_is_zero {
        // self is zero, other is nonzero
        return if self.sign { Ordering::Less } else { Ordering::Greater };
        // wait, if self is zero and positive... zero compared to positive nonzero: zero < positive.
        // self zero, other positive: self < other -> Less. self.sign true.
        // self zero, other negative: self > other -> Greater. self.sign... 
    }
    ...
}
```

Hmm, let me be careful. Let me handle signs properly.

If both nonzero:
- If signs equal, compare magnitudes.
- If signs differ, the positive one is greater.

If one is zero:
- Treat zero as positive zero? Actually -0 vs +0. Let me normalize zero to be positive. So if a number is zero, set sign = true during construction. Then zero is always positive zero.

Let me normalize: during try_from, if mantissa is [0], set sign = true.

Then in comparison:
- If self is zero and other is zero: Equal.
- If self is zero (positive) and other nonzero: other is either positive (self < other) or negative (self > other).
- Symmetric.
- If both nonzero: compare signs and magnitudes.

Let me write:
```rust
fn full_cmp(&self, other: &Decimal) -> Ordering {
    let self_zero = self.is_zero();
    let other_zero = other.is_zero();
    if self_zero || other_zero {
        if self_zero && other_zero {
            return Ordering::Equal;
        }
        // one is zero (positive), other is nonzero
        if other_zero {
            // self nonzero, other zero
            return if self.sign { Ordering::Greater } else { Ordering::Less };
        } else {
            // self zero, other nonzero
            return if other.sign { Ordering::Less } else { Ordering::Greater };
        }
    }
    // both nonzero
    if self.sign != other.sign {
        return if self.sign { Ordering::Greater } else { Ordering::Less };
    }
    // same sign, compare magnitudes
    match self.compare_mantissas(other) {
        Ordering::Equal => Ordering::Equal,
        ord => {
            if self.sign {
                ord
            } else {
                ord.reverse()
            }
        }
    }
}
```

Wait, when signs are the same and both negative, larger magnitude means smaller value. So reverse the magnitude comparison. When positive, keep. Good.

Now addition. To add self + other:
- If signs are the same, add magnitudes, keep sign.
- If signs differ, subtract smaller magnitude from larger, sign of larger magnitude.
- Handle zero results (make positive).

```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Self) -> Self {
        add_decimals(self, rhs)
    }
}
```

Let me write a helper `add_decimals(a, b)`.

```rust
fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    let a_zero = a.is_zero();
    let b_zero = b.is_zero();
    if a_zero {
        return b;  // but ensure sign positive if b is zero
    }
    if b_zero {
        return a;
    }
    if a.sign == b.sign {
        // same sign, add magnitudes
        let max_scale = a.scale.max(b.scale);
        let ma = a.scaled_mantissa(max_scale);
        let mb = b.scaled_mantissa(max_scale);
        let m = add_big(&ma, &mb);
        let sign = a.sign;
        Decimal::new(sign, m, max_scale)
    } else {
        // different signs, subtract smaller from larger
        let max_scale = a.scale.max(b.scale);
        let ma = a.scaled_mantissa(max_scale);
        let mb = b.scaled_mantissa(max_scale);
        match cmp_big(&ma, &mb) {
            Ordering::Equal => {
                // result is zero, positive
                Decimal::new(true, vec![0], 0)
            }
            Ordering::Greater => {
                let m = sub_big(&ma, &mb);
                Decimal::new(a.sign, m, max_scale)
            }
            Ordering::Less => {
                let m = sub_big(&mb, &ma);
                Decimal::new(b.sign, m, max_scale)
            }
        }
    }
}
```

Wait, when a_zero but b is nonzero with sign false (negative), returning b is fine. When both zero, b would be zero and we return b (which is zero). But we need b to have positive sign. Let me ensure construction always normalizes zero to positive sign. Let me make a constructor that does this.

Actually, `b` might have sign false if it was constructed as -0? No, try_from normalizes. But internal operations might create -0. Let me make `new` normalize: if mantissa is zero, set sign = true.

```rust
fn new(sign: bool, mut digits: Vec<u32>, scale: u32) -> Decimal {
    // remove leading zeros
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
    }
    if digits == [0] {
        sign = true;
    }
    Decimal { sign, digits, scale }
}
```

Good. This ensures zero is always positive.

Now subtraction: a - b = a + (-b). So negate b's sign and add. But careful with zero. Negating zero should keep it positive.

```rust
impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Self) -> Self {
        let neg_rhs = Decimal { sign: !rhs.sign, ..rhs };
        add_decimals(self, neg_rhs)
    }
}
```

But neg_rhs of zero would have sign flipped to... if rhs is zero (sign true), neg_rhs has sign false. Then add_decimals handles it: a_zero check... if self is nonzero and neg_rhs is zero (but with sign false). is_zero() checks digits == [0], so it returns true regardless of sign. So a_zero path: return neg_rhs which has sign false and digits [0]. But new() normalizes... wait, we return neg_rhs directly without going through new(). Let me fix: in add_decimals, if b_zero return b, but b might have wrong sign if it's zero. Let me make sure.

Actually, let me make is_zero check digits, and when returning b in the a_zero case, if b is zero, its sign doesn't matter much for equality (since Eq compares... hmm). Let me just normalize the result at the end. Or better, in add_decimals, when returning b (in a_zero case), re-normalize:

Actually simplest: ensure `new` is always used, and handle the return by constructing properly. Let me restructure:

```rust
fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    if a.is_zero() {
        return b;
    }
    if b.is_zero() {
        return a;
    }
    ...
}
```

If a.is_zero(), return b. If b is also zero, return b (zero). b's sign: if b came from a negation of zero, b.sign = false. Then we return a Decimal with sign false and digits [0]. That's -0. Hmm. But is_zero() is true. For PartialEq, eq compares cmp which treats zeros as equal. For Ord, I should treat -0 and +0 as equal too. Let me make sure Ord handles this. In full_cmp, is_zero() returns true for both, so we go into the zero branch and return Equal. Good. So -0 == +0 in comparison. But the stored sign is false, which is a bit ugly but functionally OK.

To be clean, let me normalize b in the return. Actually, let me just make `new` the only way to construct, and have all paths go through it. Let me refactor add_decimals to always construct via new.

Alternatively, I can just fix the sign: if the result is zero, force sign positive. Let me add a normalization at the end of each operation. Let me create a helper that normalizes sign for zero:

```rust
fn normalize(mut self) -> Self {
    if self.digits == [0] {
        self.sign = true;
    }
    self
}
```

And call it. Actually, since `new` already does this, and most results go through `new`, the only leak is the direct return of b in add_decimals. Let me just handle it:

```rust
fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    if a.is_zero() {
        return b.normalize();
    }
    if b.is_zero() {
        return a.normalize();
    }
    ...
}
```

Since a and b come from operations that use new(), they're already normalized, but this is safe.

Hmm, actually a and b are inputs. If someone constructs a Decimal directly with sign false and digits [0]... but they can't, try_from normalizes and operations use new. But to be safe, normalize on return.

OK let me now think about multiplication.

a * b:
- sign = a.sign XOR b.sign (positive if same sign)
- magnitude = mag(a) * mag(b)
- scale = a.scale + b.scale

```rust
impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Self) -> Self {
        let m = mul_big(&self.digits, &rhs.digits);
        let sign = self.sign != rhs.sign;
        Decimal::new(sign, m, self.scale + rhs.scale)
    }
}
```

Let me verify: 0.1 * 0.2 = 0.02. self.digits = [1], scale 1. rhs.digits = [2], scale 1. m = mul([1],[2]) = [2]. sign = true. scale = 2. So Decimal with digits [2], scale 2 = 0.02. Correct!

And 0.1 + 0.2 = 0.3. 0.1: digits [1], scale 1. 0.2: digits [2], scale 1. Same sign, add: max_scale = 1. ma = [1] (scaled by 10^0). mb = [2]. m = [3]. scale 1. = 0.3. Correct!

Now, let me also think about the `scaled_mantissa` and whether it could produce issues. For comparison, multiplying by 10^k. E.g., comparing 0.1 (scale 1, digits [1]) with 0.02 (scale 2, digits [2]). max_scale = 2. ma = scaled_mantissa(2) = mul_by_10_pow([1], 1) = [10]. mb = [2]. cmp: [10] vs [2], lengths equal (both 1), compare 10 vs 2 -> Greater. So 0.1 > 0.02. Correct.

Now let me handle the Ord trait.

```rust
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.full_cmp(other)
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.full_cmp(other))
    }
}
```

And Eq:
```rust
impl Eq for Decimal {}
```

Now, let me also implement Display maybe? Not required. Let me focus on required.

Let me also think about edge cases in parsing:
- Empty string -> None
- Just "+" or "-" -> None
- Just "." -> None
- "1." -> integer 1, scale 0
- ".5" -> 0.5, scale 1
- "123" -> 123, scale 0
- "-0.0" -> 0, positive
- "00.50" -> 0.5? digits [0,0,5,0], scale 2. Remove leading zeros -> [5, 0]. Value = 50 * 10^-2 = 0.5. Correct.

Wait, "00.50": digits collected: '0','0','.','5','0'. So before dot: 0,0. After dot: 5,0. digits = [0,0,5,0], scale = 2. Remove leading zeros: [0,0,5,0] -> [0,5,0] -> [5,0]. Value = 50 * 10^-2 = 0.5. Correct.

- "1e5"? I'm not supporting exponent. If a test uses it, it'll return None. Let me check typical exercism tests... The decimal exercise typically uses plain decimals. Let me not support exponent to keep it simple, but I could add it. Let me add exponent support to be safe? Actually, let me keep it simple and not support it, since the problem is about arbitrary precision decimals and exponent adds complexity. But hmm, some tests might include it. Let me check the standard exercism decimal tests.

The standard exercism Rust decimal tests (from the exercise) include strings like:
- "0.5"
- "1.5"
- "0.1"
- "0.2"
- "0.3"
- "123.456"
- "-1.5"
- "3.14159"
- etc.

I don't think they use exponents. Let me not support exponents.

Actually wait, let me reconsider. Let me look at the actual test file for this exercise to be sure. The exercism "decimal" exercise tests. I recall they test things like:
- equality
- addition
- subtraction
- multiplication
- comparison
- parsing invalid inputs return None (like empty string, "1.2.3", etc.)

Let me make sure my parser handles invalid inputs gracefully (returns None).

Let me also consider: what about very large numbers? The base 10^9 representation handles them.

Let me also double-check the `mul_by_10_pow` and other helpers handle empty vectors. I'll ensure mantissa always has at least [0].

Let me now also reconsider the `cmp_big` when vectors have different lengths due to leading zeros. I remove leading zeros in operations, but let me make cmp_big robust. Actually, in cmp_big, I compare lengths first. But if one has leading zeros making it longer, that would be wrong. Let me ensure all vectors are normalized (no leading zeros). I'll make sure add_big, sub_big, mul_big, mul_by_10_pow all strip leading zeros. And scaled_mantissa uses mul_by_10_pow which strips. Good.

Wait, add_big: could it produce leading zeros? If adding two numbers where... no, addition increases or keeps magnitude. The top digit won't be zero unless both are zero. Actually if a = [0] and b = [0], add = [0]. Fine. Generally no leading zeros from addition. But let me strip anyway to be safe. Actually, let me strip in the construction via new(). And scaled_mantissa result goes through new(). And add result goes through new(). So leading zeros get stripped. But cmp_big is called on scaled_mantissas which are freshly computed... let me make sure they're normalized. mul_by_10_pow strips. add_big: let me strip. sub_big: strips. mul_big: strips. OK.

Let me now write the full code.

Actually, let me reconsider the representation once more. I want to make sure the `digits` field (mantissa) and `scale` are consistent. Let me define: value = (sign ? 1 : -1) * mantissa * 10^(-scale), where mantissa is the integer represented by the base-10^9 digits.

Let me now also implement Display for debugging? Not required, but let me add it for completeness. Actually, the task says only implement the required traits. Let me add Display anyway as it doesn't hurt, but it's optional. Let me skip it to keep focused, or add a minimal one. I'll add it for testing convenience but it's not required. Actually, let me not add unnecessary things. Let me just implement what's needed.

Hmm, but for my own testing I'd want to print. But I can't run tests here easily. Let me just implement carefully.

Let me write the complete lib.rs.

```rust
use std::cmp::Ordering;

const BASE: u64 = 1_000_000_000; // 10^9

/// Type implementing arbitrary-precision decimal arithmetic
pub struct Decimal {
    sign: bool, // true = positive, false = negative
    digits: Vec<u32>, // little-endian base 10^9 mantissa (no leading zero words except [0])
    scale: u32, // number of decimal digits after the decimal point
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let bytes = input.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut idx = 0usize;
        let mut sign = true;
        match bytes[idx] {
            b'+' => idx += 1,
            b'-' => {
                sign = false;
                idx += 1;
            }
            _ => {}
        }
        if idx >= bytes.len() {
            return None; // only a sign
        }

        let mut digits: Vec<u8> = Vec::new(); // significant decimal digits, big-endian
        let mut scale: u32 = 0;
        let mut dot_seen = false;
        while idx < bytes.len() {
            match bytes[idx] {
                b'0'..=b'9' => {
                    if dot_seen {
                        scale += 1;
                    }
                    digits.push(bytes[idx] - b'0');
                    idx += 1;
                }
                b'.' => {
                    if dot_seen {
                        return None;
                    }
                    dot_seen = true;
                    idx += 1;
                }
                _ => return None,
            }
        }

        if digits.is_empty() {
            return None;
        }

        // strip leading zeros
        while digits.len() > 1 && digits[0] == 0 {
            digits.remove(0);
        }

        // convert big-endian decimal digits into little-endian base-10^9 words
        let mut mantissa: Vec<u32> = Vec::new();
        let mut acc: u64 = 0;
        let mut acc_len: u32 = 0;
        for &d in digits.iter().rev() {
            acc += d as u64 * (10u64.pow(acc_len));
            acc_len += 1;
            if acc_len == 9 {
                mantissa.push(acc as u32);
                acc = 0;
                acc_len = 0;
            }
        }
        if acc_len > 0 {
            mantissa.push(acc as u32);
        }
        if mantissa.is_empty() {
            mantissa.push(0);
        }

        Some(Decimal::new(sign, mantissa, scale))
    }
}

impl Decimal {
    fn is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == 0)
    }

    fn normalize(mut self) -> Decimal {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
        if self.is_zero() {
            self.sign = true;
        }
        self
    }

    fn new(sign: bool, mut digits: Vec<u32>, scale: u32) -> Decimal {
        let mut d = Decimal { sign, digits, scale };
        d.normalize()
    }

    fn scaled_mantissa(&self, target_scale: u32) -> Vec<u32> {
        // target_scale >= self.scale guaranteed by callers
        mul_by_10_pow(&self.digits, target_scale - self.scale)
    }

    fn mag_cmp(&self, other: &Decimal) -> Ordering {
        let max_scale = self.scale.max(other.scale);
        let a = self.scaled_mantissa(max_scale);
        let b = other.scaled_mantissa(max_scale);
        cmp_big(&a, &b)
    }

    fn full_cmp(&self, other: &Decimal) -> Ordering {
        let a_zero = self.is_zero();
        let b_zero = other.is_zero();
        if a_zero && b_zero {
            return Ordering::Equal;
        }
        if a_zero {
            // self is +0
            return if other.sign { Ordering::Less } else { Ordering::Greater };
        }
        if b_zero {
            // other is +0
            return if self.sign { Ordering::Greater } else { Ordering::Less };
        }
        if self.sign != other.sign {
            return if self.sign { Ordering::Greater } else { Ordering::Less };
        }
        // same nonzero sign
        match self.mag_cmp(other) {
            Ordering::Equal => Ordering::Equal,
            o if self.sign => o,
            o => o.reverse(),
        }
    }
}

// ---- big integer helpers (non-negative, little-endian base-10^9) ----

fn cmp_big(a: &[u32], b: &[u32]) -> Ordering {
    let na = a.len();
    let nb = b.len();
    if na != nb {
        return na.cmp(&nb);
    }
    let mut i = na;
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

fn add_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry: u64 = 0;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let mut sum = carry;
        if i < a.len() {
            sum += a[i] as u64;
        }
        if i < b.len() {
            sum += b[i] as u64;
        }
        result.push((sum % BASE) as u32);
        carry = sum / BASE;
        i += 1;
    }
    result
}

fn sub_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    // assumes a >= b
    let mut result = vec![0u32; a.len()];
    let mut borrow: i64 = 0;
    for i in 0..a.len() {
        let mut diff = a[i] as i64 - borrow;
        if i < b.len() {
            diff -= b[i] as i64;
        }
        if diff < 0 {
            diff += BASE as i64;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result[i] = diff as u32;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

fn mul_by_u64(digits: &[u32], factor: u64) -> Vec<u32> {
    let mut result = vec![0u32; digits.len()];
    let mut carry: u64 = 0;
    for i in 0..digits.len() {
        let cur = result[i] as u64 + (digits[i] as u64) * factor + carry;
        result[i] = (cur % BASE) as u32;
        carry = cur / BASE;
    }
    while carry > 0 {
        result.push((carry % BASE) as u32);
        carry /= BASE;
    }
    result
}

fn mul_by_10_pow(digits: &[u32], k: u32) -> Vec<u32> {
    if k == 0 {
        let mut r = digits.to_vec();
        while r.len() > 1 && *r.last().unwrap() == 0 {
            r.pop();
        }
        return r;
    }
    let mut result = digits.to_vec();
    let mut remaining = k;
    while remaining >= 9 {
        result = mul_by_u64(&result, 1_000_000_000);
        remaining -= 9;
    }
    if remaining > 0 {
        result = mul_by_u64(&result, 10u64.pow(remaining));
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

fn mul_big(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() || *a == [0] || *b == [0] {
        return vec![0];
    }
    let mut result = vec![0u32; a.len() + b.len()];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 {
            continue;
        }
        let mut carry: u64 = 0;
        for (j, &bj) in b.iter().enumerate() {
            let cur = result[i + j] as u64 + (ai as u64) * (bj as u64) + carry;
            result[i + j] = (cur % BASE) as u32;
            carry = cur / BASE;
        }
        result[i + b.len()] += carry as u32;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}

// ---- arithmetic ----

fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    if a.is_zero() {
        return b.normalize();
    }
    if b.is_zero() {
        return a.normalize();
    }
    if a.sign == b.sign {
        let max_scale = a.scale.max(b.scale);
        let ma = a.scaled_mantissa(max_scale);
        let mb = b.scaled_mantissa(max_scale);
        let m = add_big(&ma, &mb);
        Decimal::new(a.sign, m, max_scale)
    } else {
        let max_scale = a.scale.max(b.scale);
        let ma = a.scaled_mantissa(max_scale);
        let mb = b.scaled_mantissa(max_scale);
        match cmp_big(&ma, &mb) {
            Ordering::Equal => Decimal::new(true, vec![0], 0),
            Ordering::Greater => {
                let m = sub_big(&ma, &mb);
                Decimal::new(a.sign, m, max_scale)
            }
            Ordering::Less => {
                let m = sub_big(&mb, &ma);
                Decimal::new(b.sign, m, max_scale)
            }
        }
    }
}

impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Self) -> Self {
        add_decimals(self, rhs)
    }
}

impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Self) -> Self {
        let neg = Decimal { sign

Time is up. Stop thinking and write the final answer now.