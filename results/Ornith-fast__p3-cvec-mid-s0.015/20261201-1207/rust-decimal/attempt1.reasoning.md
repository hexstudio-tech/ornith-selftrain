Let me implement an arbitrary-precision Decimal class in Rust.

The key requirements:
1. `Decimal` struct that can represent arbitrary-precision decimal numbers
2. Implement `PartialEq`, `PartialOrd`, `Add`, `Sub`, `Mul`
3. `try_from(input: &str) -> Option<Decimal>` constructor
4. Support `==`, `<`, `>`, `+`, `-`, `*` operators

Let me think about the representation. A decimal number can be represented as:
- A sign
- A coefficient (integer)
- A scale (number of digits after the decimal point)

For example, `123.45` could be represented as coefficient `12345` with scale `2`, and sign `+`.

For arbitrary precision, I need to use big integers. Since I can't use the `bigdecimal` crate, I need to implement big integer arithmetic myself, or use `Vec<u8>` or `Vec<u32>` for the digits.

Let me think about a clean approach. I'll represent the number as:
- `sign: bool` (false for positive, true for negative)
- `digits: Vec<u8>` - the significant digits (no leading zeros, no decimal point)
- `scale: usize` - the number of digits after the decimal point

Actually, let me think more carefully. I'll store the digits as a big integer (a vector of digits) and a scale.

Let me implement big integer arithmetic on a vector of base-10 digits or base-2^32 digits.

Actually, let me use a simpler approach with base-10 digits stored in a `Vec<u8>` where index 0 is the least significant digit. This makes addition, subtraction, and multiplication straightforward.

Wait, but I need to handle arbitrary precision. Let me think about what operations I need:

1. **Parsing**: Parse the string into sign, digits, and scale.
2. **Normalization**: Remove leading zeros, normalize scale.
3. **Comparison**: Compare two decimals.
4. **Addition**: Add two decimals.
5. **Subtraction**: Subtract two decimals.
6. **Multiplication**: Multiply two decimals.

Let me represent the number internally as:
- `negative: bool`
- `digits: Vec<u8>` (least significant first, each 0-9)
- `scale: usize`

The value is: `(-1)^negative * (digits as integer) * 10^(-scale)`

Let me implement helper functions for big integer operations.

Actually, let me store the significant digits as a big integer in a normalized form. I'll use `Vec<u8>` with least significant digit first, each element 0-9.

Let me think about the normalization:
- Remove trailing zeros from `digits` (these are the least significant digits since index 0 is least significant). Wait, trailing zeros in the number... if `digits` is least significant first, then trailing zeros are at the end of the vector. Removing them reduces the significant digits. But we need to be careful with scale.

Actually, let me reconsider. Let me store:
- `digits: Vec<u8>` least significant first
- `scale: usize`

The value is `sign * value(digits) * 10^(-scale)`.

When I remove trailing zeros from `digits` (i.e., pop zeros from the end), the value doesn't change because those zeros contribute nothing. But wait, if I pop a zero from the end of `digits`, does the scale change? No. `value(digits)` stays the same, `scale` stays the same. So removing trailing zeros from the least-significant-first representation is safe and doesn't change the value.

Hmm wait, let me double check. If digits = [5, 4, 3] (least significant first), that's 345. If I pop the last element (3), I get [5, 4] = 45. That's wrong!

I confused myself. Let me be careful.

`digits` least significant first: index 0 is the ones place, index 1 is the tens place, etc.

So digits = [5, 4, 3] means 5 + 4*10 + 3*100 = 345. Correct.

"Trailing zeros" in the number 345 - there are none. The representation [5, 4, 3] has no trailing zeros (last element is 3).

If the number is 340, digits least significant first = [0, 4, 3]. The last element is 3, not zero. So no trailing zeros to remove. Good, because 340 = 340.

If the number is 300, digits = [0, 0, 3]. Last element is 3. No trailing zeros.

If the number is 40, digits = [0, 4]. Last element is 4. No trailing zeros.

So actually, with least-significant-first representation, the most significant digit (last element) is never zero (unless the number is zero). So there are no "trailing zeros" to remove in this representation. 

But there can be leading zeros (at the beginning, least significant). E.g., number 5 = digits [5]. Number 50 = digits [0, 5]. The leading zero at index 0 is fine; it represents the ones place being 0.

Hmm, but when would I have leading zeros that need removing? When parsing "0.5", digits = [5], scale = 1. When parsing "00.5"... I should handle that.

Actually, let me think about the scale and the digits more carefully.

Let me define the number as: `value = sign * D * 10^(-scale)` where `D` is the integer formed by `digits` (least significant first).

Example: "123.45"
- Sign: positive
- The digits are "12345", so D = 12345, digits least significant first = [5, 4, 3, 2, 1]
- Scale: 2 (two digits after decimal point)
- Value: 12345 * 10^(-2) = 123.45. Correct.

Example: "0.005"
- Sign: positive
- Digits "005" but we want D = 5, so we strip leading zeros in the string → "5", D = 5, digits = [5]
- Scale: 3 (three digits after decimal)
- Value: 5 * 10^(-3) = 0.005. Correct.

Wait, but if I strip leading zeros from "005" to get "5", then D = 5 and scale = 3. Value = 5 * 10^(-3) = 0.005. Good.

But I need to be careful: the scale is determined by the original string (number of digits after decimal point), and the digits are the significant digits.

Let me reconsider parsing:
1. Parse sign.
2. Split integer part and fractional part by '.'.
3. Combine: all_significant_digits = integer_part_digits + fractional_part_digits (as a string).
4. scale = fractional_part.len().
5. Strip leading zeros from all_significant_digits.
6. If empty after stripping, it's zero (digits = [0] or empty, scale = 0).
7. Convert digits to least-significant-first vector.

For zero: "0", "0.0", "000.00" → digits = [0], scale = 0, positive.

Let me now think about the operations.

**Comparison**:
To compare two decimals a and b:
1. If signs differ, the negative one is smaller.
2. If both zero (D = 0), they're equal.
3. Otherwise, compare by aligning scales.

To align scales, I can make both have the same scale by padding the one with smaller scale with trailing zeros (in the fractional part). 

Actually, a cleaner way: to compare, convert both to a common scale. 

Let me think. a = sign_a * D_a * 10^(-scale_a), b = sign_b * D_b * 10^(-scale_b).

To compare, bring to common scale S = max(scale_a, scale_b).
- a' = D_a * 10^(S - scale_a)
- b' = D_b * 10^(S - scale_b)
- Compare a' and b' as integers (with sign).

Padding with trailing zeros: multiplying D by 10^k appends k zeros to the most significant end. In least-significant-first representation, that means appending k zeros to the end of the vector.

Let me implement:
- `align_scale(other)`: returns (my_aligned_digits, other_aligned_digits) with same scale.

Actually, let me just write a comparison function that works on the aligned integers.

**Addition/Subtraction**:
For addition, if signs are the same, add magnitudes. If signs differ, subtract smaller magnitude from larger and take the sign of the larger.

I need big integer addition and subtraction on the digit vectors (with aligned scales).

**Multiplication**:
Multiply the two digit vectors (schoolbook multiplication), then add scales.
- result_digits = product of D_a and D_b
- result_scale = scale_a + scale_b
- result_sign = sign_a XOR sign_b

Let me implement big integer multiplication.

Let me now write the code.

```rust
/// Type implementing arbitrary-precision decimal arithmetic
pub struct Decimal {
    negative: bool,
    digits: Vec<u8>, // least significant digit first, each 0-9, no leading zeros (except value 0 = [0])
    scale: usize,
}
```

Let me implement helper methods.

First, a constructor that normalizes:

```rust
impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        // Parse
        let s = input.trim();
        // handle sign
        let bytes = s.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut idx = 0;
        let mut negative = false;
        if bytes[idx] == b'+' {
            idx += 1;
        } else if bytes[idx] == b'-' {
            negative = true;
            idx += 1;
        }
        if idx >= bytes.len() {
            return None; // just a sign
        }
        
        // find decimal point
        let mut dot_pos = None;
        for i in idx..bytes.len() {
            if bytes[i] == b'.' {
                dot_pos = Some(i);
                break;
            }
        }
        
        // integer part: bytes[idx .. dot_pos or end]
        // fractional part: after dot_pos
        let int_end = dot_pos.unwrap_or(bytes.len());
        let frac_start = dot_pos.map(|d| d + 1).unwrap_or(bytes.len());
        
        // Collect significant digits
        let mut sig: String = String::new();
        for i in idx..int_end {
            let b = bytes[i];
            if b.is_ascii_digit() {
                sig.push(b as char);
            } else {
                return None; // invalid char
            }
        }
        let scale = if dot_pos.is_some() { bytes.len() - frac_start } else { 0 };
        for i in frac_start..bytes.len() {
            let b = bytes[i];
            if b.is_ascii_digit() {
                sig.push(b as char);
            } else {
                return None;
            }
        }
        
        // strip leading zeros
        let sig_bytes = sig.as_bytes();
        let mut start = 0;
        while start < sig_bytes.len() - 1 && sig_bytes[start] == b'0' {
            start += 1;
        }
        let sig = &sig[start..];
        
        // build digits least significant first
        let mut digits: Vec<u8> = sig.bytes().rev().map(|b| b - b'0').collect();
        if digits.is_empty() {
            digits = vec![0];
        }
        
        // if value is zero, force positive
        if digits == [0] {
            negative = false;
        }
        
        Some(Decimal { negative, digits, scale })
    }
}
```

Wait, I need to double check the scale calculation. `scale` should be the number of digits after the decimal point. That's `bytes.len() - frac_start`. Let me verify with "123.45": bytes = "123.45", len = 6. dot_pos = 3. frac_start = 4. scale = 6 - 4 = 2. Correct.

Now, let me think about validation. If the input has no digits at all (e.g., "abc" or "."), return None. Let me handle: if sig is empty after processing, return None. Actually if sig is empty, then there are no digits. Let me check: for ".", int_end = 0 (dot at index 0), frac_start = 1. The loops don't execute, sig is empty. I should return None.

Let me add a check: if sig is empty, return None.

Hmm, but what about "0"? sig = "0", start = 0 (since len-1 = 0, loop doesn't run), sig = "0", digits = [0]. Good.

Let me also handle the case where all digits are zero, like "000". sig = "000", start advances to index 2 (stop when start == len-1 = 2), sig = "0", digits = [0]. Good.

Now let me implement the arithmetic.

**Big integer helpers** (working on least-significant-first u8 vectors):

```rust
// Compare two non-negative big integers (least significant first)
fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    // strip leading zeros for comparison (they're at the end)
    let mut ia = a.len();
    while ia > 0 && a[ia - 1] == 0 {
        ia -= 1;
    }
    let mut ib = b.len();
    while ib > 0 && b[ib - 1] == 0 {
        ib -= 1;
    }
    if ia != ib {
        return if ia > ib { Ordering::Greater } else { Ordering::Less };
    }
    // same number of significant digits, compare from most significant
    for i in (0..ia).rev() {
        if a[i] != b[i] {
            return if a[i] > b[i] { Ordering::Greater } else { Ordering::Less };
        }
    }
    Ordering::Equal
}
```

Wait, but `a` and `b` are least-significant-first. The most significant digit is at the end. To compare, I strip trailing zeros (which are the leading zeros of the number, at the end of the vector), then compare from the end.

Hmm, but actually my `digits` vector should already be normalized (no trailing zeros except for zero itself). But for intermediate computations, I might have trailing zeros. Let me handle it robustly.

**Addition**:

```rust
fn add_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::new();
    let mut carry = 0u16;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let da = if i < a.len() { a[i] as u16 } else { 0 };
        let db = if i < b.len() { b[i] as u16 } else { 0 };
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result
}
```

**Subtraction** (a - b, assumes a >= b, both non-negative):

```rust
fn sub_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    // assumes a >= b
    let mut result: Vec<u8> = Vec::new();
    let mut borrow = 0i16;
    for i in 0..a.len() {
        let da = a[i] as i16;
        let db = if i < b.len() { b[i] as i16 } else { 0 };
        let mut diff = da - db - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    // strip trailing zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

**Multiplication**:

```rust
fn mul_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() || *a.last().unwrap() == 0 || *b.last().unwrap() == 0 {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for i in 0..a.len() {
        let mut carry = 0u16;
        let ai = a[i] as u16;
        for j in 0..b.len() {
            let cur = result[i + j] as u16 + ai * (b[j] as u16) + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        if carry > 0 {
            result[i + b.len()] += carry as u8;
        }
    }
    // strip trailing zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

Wait, there's a subtle bug in multiplication. After the inner loop, `carry` might be more than 9 (up to ~9*9 + previous carry). Actually, carry after processing all j can be at most... let me think. The max value of `cur` is 9 + 9*9 + carry_prev. With carry starting at 0, the max carry propagates. Actually the standard schoolbook: after the inner loop, carry holds the remaining, and it should be added to result[i + b.len()]. But carry could be up to... let me think. In each step, cur = result + ai*bj + carry. result <= 9, ai*bj <= 81, carry from previous. The new carry = cur / 10 <= (9 + 81 + carry)/10. If carry <= 9, then cur <= 99, new carry <= 9. So carry stays <= 9. Wait let me verify: if carry <= 9, cur <= 9 + 81 + 9 = 99, new carry = 9. So carry stays <= 9. Good. So `result[i + b.len()] += carry as u8` where carry <= 9. But result[i + b.len()] might already have a value from a previous i iteration. Could it overflow past 9? 

Let me think. result[i + b.len()] accumulates carries. Hmm, this could be an issue. Let me reconsider.

Actually, the standard approach is fine but I need to handle the carry addition carefully. Let me reconsider.

The issue: `result[i + b.len()] += carry as u8`. The position i + b.len() is beyond the current j loop (which goes up to j = b.len()-1, so i+j goes up to i + b.len() - 1). So result[i + b.len()] hasn't been touched by this i iteration's inner loop. But it might have been set by a previous i iteration's carry, or by an even earlier inner loop.

Hmm, let me think about whether result[i + b.len()] can exceed 9 before adding carry. 

Actually, let me reconsider. The total value is bounded. Each result[k] should be a single digit 0-9 at the end. During computation, intermediate values could exceed 9 but the final result should be normalized. The problem is if I do `+=` and it exceeds... no, u8 won't overflow (max 255). But the digit might not be reduced mod 10.

Wait, let me reconsider. Let me use a cleaner approach where I accumulate and then normalize at the end.

Actually, let me reconsider the standard algorithm. The issue is the carry propagation to position i + b.len(). Let me trace through:

For each i (digit of a):
  carry = 0
  for j in 0..b.len():
     cur = result[i+j] + a[i]*b[j] + carry
     result[i+j] = cur % 10
     carry = cur / 10
  result[i + b.len()] += carry

The concern: result[i + b.len()] might get multiple contributions. Let me think about the maximum.

Position p = i + b.len() receives carry from iteration i. In iteration i+1, the inner loop writes to result[(i+1)+j] for j in 0..b.len(), i.e., positions i+1 to i+b.len(). So position i + b.len() = (i+1) + (b.len() - 1) gets written in iteration i+1. So position i+b.len() is written by the inner loop of iteration i+1 (as position (i+1)+(b.len()-1)) and gets carry added by iteration i.

So the sequence at position p = i + b.len():
- Iteration i: result[p] += carry_i (where carry_i <= 9). Before this, result[p] might have value from iteration i-1's inner loop write (result[(i-1)+j] for j up to b.len()-1, max position (i-1)+(b.len()-1) = i + b.len() - 2 = p-1, so no). Hmm wait.

Let me just carefully bound it. Actually, I think the cleanest is to not reduce mod 10 in the inner loop for the top positions, and instead accumulate raw values then normalize.

Let me redo multiplication with a cleaner accumulation:

```rust
fn mul_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() || *a.last().unwrap() == 0 || *b.last().unwrap() == 0 {
        return vec![0];
    }
    let mut result = vec![0u16; a.len() + b.len()];
    for i in 0..a.len() {
        let ai = a[i] as u16;
        for j in 0..b.len() {
            result[i + j] += ai * (b[j] as u16);
        }
    }
    // normalize
    let mut carry = 0u16;
    for k in 0..result.len() {
        let cur = result[k] + carry;
        result[k] = cur % 10;
        carry = cur / 10;
    }
    while carry > 0 {
        result.push(carry % 10);
        carry /= 10;
    }
    // convert to u8 and strip
    let result: Vec<u8> = result.iter().map(|&x| x as u8).collect();
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

This is cleaner. result[k] can be up to... a.len() * 81. For a.len() = b.len() = N, result[k] <= min(k+1, ...) * 81. For large N, this could be large but u16 holds up to 65535. For N > 800, this overflows u16. Hmm. For arbitrary precision, I should use u32 or u64 for accumulation.

Let me use u32 for accumulation:

```rust
fn mul_digits(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() || *a.last().unwrap() == 0 || *b.last().unwrap() == 0 {
        return vec![0];
    }
    let mut result = vec![0u32; a.len() + b.len()];
    for i in 0..a.len() {
        let ai = a[i] as u32;
        for j in 0..b.len() {
            result[i + j] += ai * (b[j] as u32);
        }
    }
    let mut carry = 0u32;
    for k in 0..result.len() {
        let cur = result[k] + carry;
        result[k] = (cur % 10) as u8;
        carry = cur / 10;
    }
    while carry > 0 {
        result.push((carry % 10) as u8);
        carry /= 10;
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

u32 max is ~4.29 billion. result[k] <= N * 81. For this to not overflow before adding carry... actually carry is at most 9 after normalization (since cur < 10*10 = 100, carry = cur/10 < 10). Wait, but result[k] before adding carry can be up to N*81. For u32, N*81 < 4.29e9 means N < 52 million. That's plenty for practical purposes. Good.

Actually wait, I realize the digits are stored as u8 (0-9), so each digit is at most 9, and ai * b[j] <= 81. Sum over min positions <= N * 81. Fine with u32.

**Normalization of the Decimal struct**:

After operations, I should ensure the digits are normalized (no trailing zeros except [0]) and the value is correct.

Let me write a helper to create a Decimal from (negative, digits, scale) that normalizes:

```rust
fn from_parts(negative: bool, mut digits: Vec<u8>, scale: usize) -> Decimal {
    // strip trailing zeros
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
    }
    let is_zero = digits == [0];
    if is_zero {
        Decimal { negative: false, digits, scale: 0 }
    } else {
        Decimal { negative, digits, scale }
    }
}
```

Hmm, should I set scale to 0 for zero? It doesn't matter for value, but for cleanliness. Actually, it might matter for... no, value only depends on sign, digits, scale. Zero is zero regardless of scale. Let me keep scale as is or set to 0; I'll set to 0 for cleanliness. Actually, let me not force scale to 0 for zero to keep things simple, but it doesn't matter. Let me set scale to 0 for zero to be clean.

Wait, actually there might be an issue. If I have negative zero, I set negative = false. Good.

**Comparison implementation**:

```rust
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        // compare signs
        if self.negative != other.negative {
            return if self.negative { Ordering::Less } else { Ordering::Greater };
        }
        // if both zero
        let a_zero = self.digits == [0];
        let b_zero = other.digits == [0];
        if a_zero || b_zero {
            return Ordering::Equal;
        }
        // align scales
        let (da, db) = self.align(&other.digits);
        match cmp_digits(&da, &db) {
            Ordering::Equal => Ordering::Equal,
            ord => {
                if self.negative {
                    // flip
                    ord.reverse()
                } else {
                    ord
                }
            }
        }
    }
}
```

Wait, I need `align` to return the aligned digit vectors. Let me write it.

```rust
fn align_digits(&self, other: &Decimal) -> (Vec<u8>, Vec<u8>) {
    if self.scale == other.scale {
        return (self.digits.clone(), other.digits.clone());
    }
    if self.scale < other.scale {
        // pad self
        let mut da = self.digits.clone();
        for _ in 0..(other.scale - self.scale) {
            da.push(0);
        }
        (da, other.digits.clone())
    } else {
        let mut db = other.digits.clone();
        for _ in 0..(self.scale - other.scale) {
            db.push(0);
        }
        (self.digits.clone(), db)
    }
}
```

Padding with trailing zeros (at the end of least-significant-first vector = most significant positions) multiplies by 10^(difference). Correct.

**Addition**:

```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        // ensure same scale
        let (a, b) = self.align(&rhs);
        let scale = self.scale.max(rhs.scale);
        if self.negative == rhs.negative {
            // same sign: add magnitudes
            let sum = add_digits(&a, &b);
            from_parts(self.negative, sum, scale)
        } else {
            // different signs: subtract smaller from larger
            match cmp_digits(&a, &b) {
                Ordering::Equal => from_parts(false, vec![0], scale),
                Ordering::Greater => {
                    let diff = sub_digits(&a, &b);
                    from_parts(self.negative, diff, scale)
                }
                Ordering::Less => {
                    let diff = sub_digits(&b, &a);
                    from_parts(rhs.negative, diff, scale)
                }
            }
        }
    }
}
```

Wait, there's a subtlety with the scale after addition. When I align, both have scale = max(scale_a, scale_b). The result has that scale. But after subtraction, the result might have trailing zeros which from_parts strips. But stripping trailing zeros from digits doesn't change the value (since they're the most significant, i.e., highest place values). Wait, no. Trailing zeros in least-significant-first are at the end = most significant positions. Stripping them doesn't change the value. But does it change the scale? No, scale stays the same. The value is digits * 10^(-scale). If digits loses trailing zeros (most significant), value unchanged. Good.

But wait, actually there's a subtle issue. Consider 1.5 + (-0.5). a = [5, 1] (15), b = [5] (5), scale = 1. Different signs. cmp_digits([5,1], [5]): strip trailing zeros: a has 2 sig digits, b has 1. So a > b. diff = sub_digits([5,1], [5]) = [0, 1] = 10. from_parts(negative = self.negative = true, [0,1], 1). Wait, self is 1.5 (positive), rhs is -0.5 (negative). So self.negative = false, rhs.negative = true. cmp says a > b, so diff = sub(a, b) = [0, 1], sign = self.negative = false. Value = 10 * 10^(-1) = 1.0. Correct! 1.5 - 0.5 = 1.0.

But wait, from_parts strips trailing zeros: [0, 1] → last is 1, no stripping. digits = [0, 1], scale = 1. Value = (0 + 1*10) * 10^(-1) = 10 * 0.1 = 1.0. Good.

Hmm, but actually I realize the result has a leading zero at index 0 (the ones place is 0). That's fine, it's not a "trailing zero" (which would be at the end). The value is correct.

Let me reconsider: do I even need to strip leading zeros (at index 0)? They don't affect the value. cmp_digits handles them by stripping trailing zeros first. add_digits produces correct results. So it's fine to have leading zeros in the middle of computation. But for cleanliness, maybe strip them. Actually, leading zeros at index 0 (least significant) are harmless. Let me leave them; the value is what matters.

Actually wait, there's a concern with multiplication. mul_digits: I check `*a.last().unwrap() == 0` to detect zero. If a = [0, 1] (value 10), last is 1, not zero. Good. mul_digits handles it.

Let me reconsider the multiplication result scale. a * b: value = (D_a * 10^-scale_a) * (D_b * 10^-scale_b) = (D_a * D_b) * 10^(-(scale_a + scale_b)). So result_scale = scale_a + scale_b. Correct.

```rust
impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let product = mul_digits(&self.digits, &rhs.digits);
        let scale = self.scale + rhs.scale;
        from_parts(self.negative ^ rhs.negative, product, scale)
    }
}
```

**Subtraction**:

```rust
impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        // self - rhs = self + (-rhs)
        let neg_rhs = Decimal {
            negative: !rhs.negative,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self + neg_rhs
    }
}
```

Now let me also implement Display for debugging, and maybe FromStr.

Let me also make sure I import `std::cmp::Ordering`.

Let me also think about edge cases:
- Negative zero: "-0" → negative = true, but digits = [0], so from_parts sets negative = false. Good.
- "0.0" → digits = [0], scale = 1. from_parts: digits == [0], so returns zero with scale 0. Good.
- "3.14" → digits = [4, 1, 3], scale = 2. Value = 314 * 0.01 = 3.14. Good.
- "-2.5" → negative = true, digits = [5, 2], scale = 1. Value = -25 * 0.1 = -2.5. Good.
- "100" → digits = [0, 0, 1], scale = 0. Value = 100. Good.
- ".5" → no integer part, digits = [5], scale = 1. Value = 0.5. Good.
- "5." → integer part "5", no fractional. digits = [5], scale = 0. Value = 5. Good.

Let me check the parsing of ".5": bytes = ".5", len = 2. idx = 0. No sign. dot_pos = 0. int_end = 0. frac_start = 1. Integer loop: idx=0 to int_end=0, no iterations. scale = 2 - 1 = 1. Fractional loop: i=1, bytes[1]='5', sig = "5". strip leading zeros: sig = "5". digits = [5]. Good.

Let me check "5.": bytes = "5.", len = 2. dot_pos = 1. int_end = 1. frac_start = 2. Integer loop: i=0, '5', sig = "5". scale = 2 - 2 = 0. Fractional loop: i=2 to 2, no iterations. digits = [5], scale = 0. Good.

Now let me double-check cmp_digits with the trailing zero stripping. For a = [0, 1] (value 10), last element is 1, not zero, so ia = 2. For b = [5] (value 5), ib = 1. ia > ib, so Greater. Good.

Let me check a tricky comparison: 1.5 vs 1.45. a = [5, 1] scale 1, b = [5, 4, 1] scale 2. align: b has larger scale. da = [5, 1] padded to scale 2: da = [5, 1, 0] (value 150), db = [5, 4, 1] (value 145). cmp: both 3 sig digits. Compare from end: index 2: 0 vs 1. 0 < 1, so Less. So 1.5 < 1.45? No! 1.5 > 1.45. 

Wait, that's wrong. Let me recompute. da = [5, 1, 0] least significant first = 5 + 1*10 + 0*100 = 15. Wait no!

Hold on. Padding with a trailing zero: da = [5, 1] then push 0 → [5, 1, 0]. As least-significant-first: 5 + 1*10 + 0*100 = 15. But I wanted 150!

I think I have the padding direction wrong. Let me reconsider.

a = 1.5 = 15 * 10^(-1). digits = [5, 1] (least significant first: 5 is ones, 1 is tens). Value of digits = 15. Times 10^(-1) = 1.5. Correct.

To align scale to 2, I need 1.5 = 150 * 10^(-2). So digits should become 150 = [0, 5, 1] (0 ones, 5 tens, 1 hundreds). So I need to PREPEND a zero (at the beginning, least significant position), not append.

Wait, that doesn't sound right either. Let me recompute. 150 in least-significant-first: 150 = 0 + 5*10 + 1*100, so digits = [0, 5, 1]. Yes.

So to multiply the integer by 10, I prepend a zero at the beginning (index 0). NOT append at the end.

I made an error. Let me fix align_digits. To multiply digits by 10^k (increase scale by k), I prepend k zeros:

```rust
fn align_digits(&self, other: &Decimal) -> (Vec<u8>, Vec<u8>) {
    if self.scale == other.scale {
        return (self.digits.clone(), other.digits.clone());
    }
    if self.scale < other.scale {
        let mut da = self.digits.clone();
        da.insert(0, 0); // prepended one zero
        // need (other.scale - self.scale) zeros
        // redo:
        let mut da = self.digits.clone();
        for _ in 0..(other.scale - self.scale) {
            da.insert(0, 0);
        }
        (da, other.digits.clone())
    } else {
        let mut db = other.digits.clone();
        for _ in 0..(self.scale - other.scale) {
            db.insert(0, 0);
        }
        (self.digits.clone(), db)
    }
}
```

Let me re-verify: a = 1.5, digits = [5, 1], scale 1. b = 1.45, digits = [5, 4, 1], scale 2. self.scale (1) < other.scale (2). da = [5, 1], insert 0 at front → [0, 5, 1] = value 150. db = [5, 4, 1] = value 145. cmp: both 3 sig digits. Compare from end (index 2): da[2] = 1, db[2] = 1. Equal. index 1: da[1] = 5, db[1] = 4. 5 > 4, so Greater. So 1.5 > 1.45. Correct!

Good, I fixed the padding direction. Prepending zeros multiplies by 10.

Let me double check: prepending a zero to [5, 1] gives [0, 5, 1]. Value = 0*1 + 5*10 + 1*100 = 50 + 100 = 150. Original was 15. 150 = 15 * 10. Correct, multiplying by 10.

Great.

Now, let me reconsider the comparison for the sign flip. When self.negative is true and magnitudes differ, the one with larger magnitude is actually smaller (more negative). So I reverse the order. Let me verify: self = -2, rhs = 1.5. self.negative = true, rhs.negative = false. Different signs. self.negative is true → return Less. Correct, -2 < 1.5.

self = -2, rhs = -1.5. Both negative. a = [2] scale 0, b = [5, 1] scale 1. align: self.scale 0 < other.scale 1. da = [2] insert 0 → [0, 2] = 20. db = [5, 1] = 15. cmp: 2 sig digits vs 2 sig digits. index 1: 2 vs 1. 2 > 1 → Greater. self.negative true → reverse → Less. So -2 < -1.5. Correct.

Good.

Now let me also implement Display for completeness (not required but helpful). Actually, the tests might not need it. Let me add it anyway for debugging.

Let me write the Display:

```rust
impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        let digits: String = self.digits.iter().rev().map(|d| (*d as char).to_string()).collect();
        if self.scale == 0 {
            write!(f, "{}", digits)?;
        } else {
            // ensure at least one digit before decimal
            let s = if digits.len() <= self.scale {
                format!("0.{:0>width$}", &digits[..digits.len()], width = self.scale - digits.len())
            } else {
                let split = digits.len() - self.scale;
                format!("{}.{}", &digits[..split], &digits[split..])
            };
            write!(f, "{}", s)?;
        }
        Ok(())
    }
}
```

Hmm, this is a bit fiddly. Let me simplify. Actually, let me not overcomplicate. Let me just handle it.

Actually, for the tests, Display isn't strictly required. But it's good to have. Let me include a simple version.

Let me reconsider: the digits are least-significant-first. To display, reverse them. E.g., digits = [4, 1, 3] → reversed "313". Wait, digits = [4, 1, 3] means value 314 (4 ones, 1 tens, 3 hundreds). Reversed = "314". Good.

For "3.14": digits = [4, 1, 3], scale = 2. Reversed digits = "314". scale = 2, digits.len() = 3 > 2. split = 3 - 2 = 1. "3" + "." + "14" = "3.14". Correct.

For "0.5": digits = [5], scale = 1. reversed = "5". digits.len() = 1, scale = 1, not <= (1 <= 1 is true). So format "0.{:0>width}" with width = 1 - 1 = 0. digits[..1] = "5". So "0.5". Good.

Hmm wait, `format!("0.{:0>width$}", &digits[..digits.len()], width = 0)`. That gives "0.5". Good.

For "100": digits = [0, 0, 1], scale = 0. reversed = "001". Wait, that's wrong! digits = [0, 0, 1] reversed = "001", but value is 100.

Oops. The reversed digits have leading zeros (which are actually trailing zeros of the number). I need to strip leading zeros from the reversed string. Let me handle that.

Actually, the digits vector for 100 is [0, 0, 1] (0 ones, 0 tens, 1 hundred). The significant representation: the last element 1 is the most significant. Reversed = "001". I need to strip leading zeros → "100". 

Let me strip leading zeros from the reversed string:

```rust
let mut rev: String = self.digits.iter().rev().map(|d| (*d as char).to_string()).collect();
// strip leading zeros
while rev.len() > 1 && rev.starts_with('0') {
    rev.remove(0);
}
```

Hmm, remove(0) is O(n). Let me use a different approach.

```rust
let digit_chars: Vec<char> = self.digits.iter().rev().map(|d| (*d as char).collect::<Vec<char>>()[0]).collect();
```

This is getting messy. Let me just do:

```rust
let chars: Vec<char> = self.digits.iter().rev().map(|d| (b'0' + d) as char).collect();
// find first non-zero
let start = chars.iter().position(|&c| c != '0').unwrap_or(chars.len() - 1);
let digits: String = chars[start..].iter().collect();
```

For [0, 0, 1] reversed: chars = ['0', '0', '1']. position of non-zero = 2. digits = chars[2..] = "1". But value is 100! That's wrong.

Wait, I'm confusing myself again. Let me recompute. digits = [0, 0, 1] least significant first. The number is 0*1 + 0*10 + 1*100 = 100. 

Reversed (most significant first): ['1', '0', '0'] = "100". 

Oh! I had the reversal backwards. Let me recompute. self.digits = [0, 0, 1]. Iterating and reversing: the iterator yields 0, 0, 1 (in vector order), .rev() reverses to 1, 0, 0. So chars = ['1', '0', '0'] = "100". Correct!

I made an arithmetic error before. Let me redo. digits = [4, 1, 3]. .rev() yields 3, 1, 4. chars = ['3', '1', '4'] = "314". Correct (value 314).

OK so reversal is correct. Now leading zeros: for 100, digits = [0, 0, 1], reversed = "100", no leading zeros. Good. For 0.5, digits = [5], reversed = "5". Good.

When would there be leading zeros in the reversed string? If the most significant digit (last element of digits) is 0. But from_parts strips trailing zeros from digits (last elements), so the last element is never 0 (unless digits = [0]). So reversed never has leading zeros (except "0" itself). 

So I don't even need to strip. But to be safe, let me keep it simple without stripping, since from_parts guarantees normalization.

Actually, let me reconsider. Is digits always normalized (last element non-zero unless [0])? 
- from_parts strips trailing zeros. ✓
- add_digits: result might have trailing zeros? add_digits produces sum, could have trailing zeros if... e.g., [5] + [5] = [0, 1] (10). Last element 1, no trailing zero. [1] + [9] = [0, 1]. Fine. Actually addition of two positive numbers: the result's most significant digit is at least 1 (no leading zero issue). But could there be trailing zeros? E.g., [1, 0] + [9, 0]? Wait these have trailing... [1, 0] = 01 = 1. Hmm. Let me think of [5, 0] + [5, 0] = [0, 1] = 10. Last element 1. No trailing zero. 

Actually, addition generally doesn't produce trailing zeros at the top unless there's a carry. Let me just use from_parts which strips, to be safe.

- sub_digits: strips trailing zeros. ✓
- mul_digits: strips trailing zeros. ✓

So all results go through from_parts. Good. But to be extra safe in Display, let me strip leading zeros anyway. It's cheap.

Let me finalize the Display with stripping.

Now, let me also think: do I need `Eq` and `Ord`? The task says they're not checked by tests, but I can implement them for completeness. Let me implement them.

```rust
impl Eq for Decimal {}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        PartialOrd::cmp(self, other)
    }
}
```

Now let me also think about whether I should handle the `FromStr` trait. The test uses `Decimal::try_from`. Let me make sure `try_from` is correct.

Let me also reconsider: the signature is `pub fn try_from(input: &str) -> Option<Decimal>`. Good.

Let me now also handle potential issues with the parsing:
- Whitespace: should I trim? The tests probably don't include whitespace, but trimming is safe. Actually, let me not trim to avoid accepting invalid inputs... but trimming leading/trailing whitespace is common. Let me trim to be safe. Hmm, but if I trim and there's only whitespace, return None.

Let me reconsider validation. What characters are valid? Optional sign, digits, optional single decimal point. Let me validate.

Let me also handle the case of multiple decimal points: "1.2.3" → invalid. My loop finds the first dot. Then the fractional part "2.3" contains a '.', which is not a digit, so returns None. Good.

What about "1.2.3"? dot_pos = 1. int part "1". frac part from index 2: "2.3". bytes[2]='2' ok, bytes[3]='.' not digit → return None. Good.

What about "12"? No dot. digits = [2, 1], scale 0. Good.

Let me also handle negative sign with dot: "-1.5". negative = true, idx = 1. dot_pos = 3. int part "1", frac "5". digits = [5, 1], scale 1, negative. Good.

Now, let me also think about very large numbers and performance. For typical tests, this is fine.

Let me also reconsider the `cmp_digits` function. It strips trailing zeros from both, then compares. Let me make sure it handles the case where one is all zeros.

```rust
fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    let mut ia = a.len();
    while ia > 0 && a[ia - 1] == 0 {
        ia -= 1;
    }
    let mut ib = b.len();

Time is up. Stop thinking and write the final answer now.