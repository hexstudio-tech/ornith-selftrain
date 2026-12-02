The task is to implement an arbitrary-precision `Decimal` class in Rust. Let me think about the design.

We need to support:
- `PartialEq` (equality)
- `PartialOrd` (ordering)
- `Add`, `Sub`, `Mul` (arithmetic)
- `try_from(input: &str)` to create from string

Let me think about how to represent a decimal exactly. A decimal number can be represented as a sign, a big integer mantissa (coefficient), and a scale (number of digits after the decimal point).

For example, `123.456` = `123456` × 10^(-3), so mantissa = 123456, scale = 3.

For arbitrary precision, I'll use a big integer. Since I can't use the bigdecimal crate, but I might be able to use a big integer crate... Actually, let me re-read the note.

"It would be very easy to implement this exercise by using the bigdecimal crate. Don't do that; implement this yourself."

So I shouldn't use bigdecimal. But could I use num-bigint? That would be a dependency. The Cargo.toml doesn't have any dependencies. Let me think about whether I should add a dependency. The task says "do not add new files or new dependencies unless the task says so." So I should NOT add new dependencies. I need to implement big integer arithmetic myself, or use a simpler approach.

Let me think about the representation. I'll use a signed big integer stored as a vector of digits or as a string... Actually, let me implement a simple big integer using a Vec of digits (base 10 or base 2^32).

Let me design carefully.

Approach: Represent Decimal as:
- `sign: bool` (false = positive, true = negative)
- `digits: Vec<u8>` or a big integer representation
- `scale: usize` (number of digits after decimal point)

Actually, to make arithmetic easier, let me normalize so that the representation is canonical.

Let me think about the operations:

**Parsing**: Parse the input string into sign, integer part, fractional part. Combine into a big integer coefficient and a scale.

E.g., "12.34" -> sign = +, integer part = "12", fractional part = "34". Coefficient = 1234, scale = 2.

"-0.5" -> sign = -, coefficient = 5, scale = 1.

**Addition**: To add two decimals, we need to align the scales. If they have the same scale, just add the coefficients. If different scales, we need to convert to a common scale.

E.g., 1.23 (coeff 123, scale 2) + 4.5 (coeff 45, scale 1). Common scale = 2. So 4.5 -> coeff 450, scale 2. Then 123 + 450 = 573, scale 2 = 5.73.

To align scales, multiply the smaller scale one by 10^(difference) to increase its scale. This means appending zeros to the coefficient.

**Subtraction**: Similar, but subtract coefficients.

**Multiplication**: Multiply coefficients, add scales. E.g., 1.2 (coeff 12, scale 1) * 3.4 (coeff 34, scale 1) = coeff 408, scale 2 = 4.08.

**Equality**: Two decimals are equal if they have the same value. This requires comparing with common scale. Actually, equality of decimals: 1.2 and 1.20 should be equal. So we need to compare values, not representations. 

Hmm, but for equality, we can normalize. Let me think about a canonical form.

Actually, a cleaner approach: store the decimal as a big integer coefficient and a scale, but for comparison purposes, we need to handle different scales.

Let me think about whether to store a canonical form. One issue: 1.2 and 1.20 have different scales (1 vs 2) but same value. For equality, we need them to be equal. For ordering, we need consistent comparison.

Option A: Don't normalize, but implement comparison by aligning scales.

Option B: Normalize to a canonical form (e.g., minimal scale, or fixed representation).

Let me go with storing coefficient and scale, and implementing comparison by aligning scales. Actually, alignment for comparison is a bit tricky because it requires potentially large numbers. Let me think.

Actually, let me reconsider. Maybe I should just store everything as a big integer with a fixed... no, that won't give arbitrary precision.

Let me implement a BigInt-like structure. I'll store digits in base 1000 or base 2^32 for efficiency, but honestly for correctness, base 10 with a Vec<u8> or even simpler.

Hmm, let me think about the simplest correct implementation.

Let me store the decimal as:
- `sign: bool`
- `digits: Vec<u8>` — the significant digits (as decimal digits), most significant first. No leading zeros (except the value 0 which is [0]).
- `scale: usize` — number of digits after the decimal point.

Wait, but I need to handle the scale and the digits together. Let me define: value = (-1)^sign * (digits as integer) * 10^(-scale).

For example, "12.34": digits = [1,2,3,4], scale = 2. value = 1234 * 10^(-2) = 12.34. Good.

For "123": digits = [1,2,3], scale = 0. value = 123.

For "0.5": digits = [5], scale = 1. value = 5 * 10^(-1) = 0.5.

For "0": digits = [0], scale = 0. value = 0.

Now, for addition with different scales, I need to align. Let me think about how to align two decimals with different scales.

Given decimal A with digits_A and scale_A, and decimal B with digits_B and scale_B. Suppose scale_A > scale_B. To align, I need to add (scale_A - scale_B) zeros to the right of digits_B. Then both have scale_A.

So digits_B becomes digits_B followed by (scale_A - scale_B) zeros.

Then I add the two big integers (with signs).

This is manageable.

Let me implement big integer operations on the digit vectors:
- `add_abs(a, b)`: add two non-negative integers (given as digit vectors).
- `sub_abs(a, b)`: subtract, assuming a >= b (returns non-negative).
- Comparison of absolute values.

Actually, let me think about whether I want to keep the sign separate or use two's complement... No, separate sign is easier.

Let me define a helper structure or just work with tuples (sign, digits, scale).

Let me write functions:

```rust
struct BigInt {
    // digits, most significant first, no leading zeros
    digits: Vec<u8>,
    // sign
    negative: bool,
}
```

Hmm, but I need to combine with scale. Let me just keep the Decimal with its parts and have helper functions.

Actually, let me structure this more cleanly. Let me create an internal representation and helper methods.

Let me think about the whole thing.

```rust
pub struct Decimal {
    digits: Vec<u8>,  // significant digits, most significant first, no leading zeros, value 0 -> [0]
    scale: usize,     // number of digits after decimal point
}
```

Wait, I realize there might be an issue with the scale and digits relationship. If I have digits = [1,2,3,4] and scale = 2, then value = 12.34. The number of digits before the decimal point is `digits.len() - scale`. This must be >= 1 for a valid representation (there should be at least one digit before the decimal, which could be 0).

Actually, for the value 0, I'd have digits = [0], scale = 0.

Let me make sure normalization handles this.

Let me now think about parsing.

Parsing "12.34":
- Split on '.'.
- Integer part "12", fractional part "34".
- digits = "12" + "34" = "1234", scale = 2.

Parsing "123":
- No '.', so integer part "123", fractional part "".
- digits = "123", scale = 0.

Parsing ".5":
- Integer part "", fractional part "5".
- digits = "5", scale = 1.

Parsing "0.5":
- digits = "5", scale = 1.

Parsing "-12.34":
- sign negative, digits = "1234", scale = 2.

Parsing "0.50":
- digits = "50", scale = 2. value = 50 * 10^(-2) = 0.5. Should normalize to digits = [5], scale = 1.

Normalization: remove trailing zeros from digits, and decrease scale accordingly. Also handle leading zeros.

Wait, trailing zeros in the fractional part. digits = "50", scale = 2. The last digit is 0, and it's in the fractional part (since scale = 2 > 0). So we can remove it and decrease scale to 1. digits = "5", scale = 1.

But if scale = 0, we can't remove trailing zeros (they're in the integer part). E.g., "120" -> digits = "120", scale = 0. We can't simplify.

Leading zeros: digits = "007" -> should be "7". But need to be careful with value 0.

Let me write a normalization function:

```rust
fn normalize(&mut self) {
    // Remove trailing zeros if scale > 0
    while self.scale > 0 && self.digits.last() == Some(&0) {
        self.digits.pop();
        self.scale -= 1;
    }
    // Remove leading zeros
    while self.digits.len() > 1 && self.digits.first() == Some(&0) {
        self.digits.remove(0);
    }
    // Handle all-zero case
    if self.digits.iter().all(|&d| d == 0) {
        self.digits = vec![0];
        self.scale = 0;
        self.negative = false;
    }
}
```

Wait, but removing leading zeros when scale > 0... Let me think. digits = "007", scale = 2. value = 007 * 10^(-2) = 7 * 10^(-2) = 0.07. Removing leading zeros: digits = "7", scale = 2. value = 0.07. Good.

But wait, what about digits = "0050", scale = 3? value = 0050 * 10^(-3) = 50 * 10^(-3) = 0.05. Normalize trailing zeros: scale = 3 > 0, last digit 0, pop -> digits = "005", scale = 2. Now last digit 5, stop. Remove leading zeros: digits = "05" -> "5", scale = 2. value = 5 * 10^(-2) = 0.05. Good.

OK the normalization works. But I need to be careful: when I remove trailing zeros, I should only do so while scale > 0.

Now let me think about the sign handling. Actually, let me include a sign field.

Let me redefine:

```rust
pub struct Decimal {
    negative: bool,
    digits: Vec<u8>,  // significant digits, most significant first, no leading zeros, value 0 -> [0]
    scale: usize,     // number of digits after decimal point
}
```

Now for arithmetic.

**Addition**: 
To add A and B:
1. Align scales: make both have the same scale. Let scale = max(scale_A, scale_B).
2. Adjust digits: for the one with smaller scale, append zeros to the right to match.
3. Now both have same scale. Compare signs.
   - If same sign: add absolute values, keep sign.
   - If different signs: subtract smaller absolute value from larger, sign of larger.

**Subtraction**: A - B = A + (-B). So negate B's sign and add.

**Multiplication**: 
1. Multiply absolute values.
2. Add scales.
3. Sign = XOR of signs.

**Multiplication details**: digits_A * digits_B. This requires big integer multiplication. Then scale = scale_A + scale_B.

Let me think about big integer multiplication. If I store digits in base 10, multiplication is O(n*m) with the schoolbook method. That's fine for reasonable inputs.

Actually, let me reconsider the representation. Maybe storing as base 10^9 (u32 or u64 digits) would be more efficient, but base 10 is simpler to reason about for decimal manipulation. Let me think about what operations I need:

- Append zeros (multiply by 10^k): In base 10, this is easy (push zeros). In base 10^9, this is trickier.
- Add/subtract: works in any base.
- Multiply: works in any base.
- Compare: works in any base.

The "append zeros" operation is only needed for aligning scales in addition. Actually, I can avoid it by working with a common scale differently. But appending zeros in base 10 is trivial.

Hmm, let me reconsider. Actually, for addition, instead of appending zeros, I could convert both to integers with a common scale = scale_A + scale_B, then... no. Let me just append zeros, it's simplest.

Wait, actually appending zeros to make scales equal: if scale_A >= scale_B, then I keep A as is (scale_A), and multiply B's coefficient by 10^(scale_A - scale_B), which appends (scale_A - scale_B) zeros. Yes.

Let me go with base 10 digit vectors. It's simplest to implement correctly.

Let me define a helper to treat (negative, digits) as a signed big integer, and implement:
- `cmp_abs(&self, other)`: compare absolute values. Returns Ordering.
- `add_abs(&self, other)`: sum of absolute values (both non-negative).
- `sub_abs(&self, other)`: difference, assuming self >= other.

Actually, let me just implement these as free functions operating on Vec<u8> (absolute values).

Let me write:

```rust
fn abs_cmp(a: &[u8], b: &[u8]) -> Ordering {
    // Compare two non-negative integers given as digit vectors (most significant first)
    // Ignore leading zeros
    let a_trimmed = trim_leading_zeros(a);
    let b_trimmed = trim_leading_zeros(b);
    match a_trimmed.len().cmp(&b_trimmed.len()) {
        Ordering::Equal => {
            // same length, compare digit by digit
            a_trimmed.cmp(&b_trimmed)
        }
        other => other,
    }
}
```

Hmm, comparing Vec<u8> with .cmp does lexicographic comparison, which for same-length digit vectors is the same as numeric comparison. Good.

```rust
fn trim_leading_zeros(digits: &[u8]) -> &[u8] {
    let mut start = 0;
    while start < digits.len() - 1 && digits[start] == 0 {
        start += 1;
    }
    &digits[start..]
}
```

Wait, this keeps at least one digit. If all zeros, returns [0]. Good.

```rust
fn abs_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    // Add two non-negative integers
    let mut result = Vec::new();
    let mut carry = 0;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 || j > 0 || carry > 0 {
        let sum = carry
            + if i > 0 { a[i - 1] as u32 } else { 0 }
            + if j > 0 { b[j - 1] as u32 } else { 0 };
        result.push((sum % 10) as u8);
        carry = sum / 10;
        if i > 0 { i -= 1; }
        if j > 0 { j -= 1; }
    }
    result.reverse();
    result
}
```

```rust
fn abs_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    // Subtract b from a, assuming a >= b
    let mut result = Vec::new();
    let mut borrow = 0;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 {
        let mut diff = a[i - 1] as i32 - borrow;
        if j > 0 {
            diff -= b[j - 1] as i32;
            j -= 1;
        }
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i -= 1;
    }
    result.reverse();
    trim_leading_zeros(&result).to_vec()
}
```

Now multiplication:

```rust
fn abs_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() || is_zero(a) || is_zero(b) {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().rev().enumerate() {
        let mut carry = 0;
        for (j, &db) in b.iter().rev().enumerate() {
            let idx = i + j;
            let cur = result[idx] as u32 + da as u32 + carry as u32;
            result[idx] = (cur % 10) as u8;
            carry = cur / 10;
        }
        if carry > 0 {
            // propagate carry
            let mut k = i + b.len();
            while carry > 0 {
                let cur = result[k] as u32 + carry as u32;
                result[k] = (cur % 10) as u8;
                carry = cur / 10;
                k += 1;
            }
        }
    }
    trim_leading_zeros(&result).to_vec()
}
```

Let me double check the multiplication. Standard schoolbook. result has length a.len() + b.len(). For each digit position i in a (from least significant), and j in b, the product da*db contributes to positions i+j and i+j+1.

Let me redo this more carefully. Actually the standard way:

```rust
fn abs_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if is_zero(a) || is_zero(b) {
        return vec![0];
    }
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().rev().enumerate() {
        let mut carry = 0u32;
        for (j, &db) in b.iter().rev().enumerate() {
            let idx = i + j;
            let cur = result[idx] as u32 + da as u32 * db as u32 + carry;
            result[idx] = (cur % 10) as u8;
            carry = cur / 10;
        }
        // carry might be more than 10, propagate
        let mut k = i + b.len();
        while carry > 0 {
            let cur = result[k] as u32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    trim_leading_zeros(&result).to_vec()
}
```

Wait, `da as u32 * db as u32` can be up to 81, plus result[idx] (up to 9) plus carry (up to 8), = 98, fits in u32. Good.

The carry propagation: after the inner loop, carry could be up to... Let me think. In the inner loop, each step: cur = result[idx] + da*db + carry. Max result[idx] = 9, da*db = 81, carry from previous... Let me bound carry. Initially carry = 0. After first iteration, cur <= 9 + 81 + 0 = 90, carry = 9. Next, cur <= 9 + 81 + 9 = 99, carry = 9. So carry <= 9 always. Good.

After inner loop, carry <= 9. Then propagate: cur = result[k] + carry <= 9 + 9 = 18, carry = 1. Next <= 9 + 1 = 10, carry = 1. So it terminates. And result has length a.len()+b.len(), and k starts at i + b.len(). Max i = a.len()-1, so k starts at a.len()-1+b.len(). Then propagates. Could it exceed the array? k could go to a.len()-1+b.len() + something. Hmm, a.len()-1+b.len() is the last valid index (since array length is a.len()+b.len(), valid indices 0..a.len()+b.len()-1). If carry propagates beyond, that's a problem. But actually, the max product of an a.len()-digit and b.len()-digit number is at most 10^(a.len()+b.len()), which has a.len()+b.len()+1 digits (with leading 1). So the result fits in a.len()+b.len()+1 digits, but we allocated only a.len()+b.len(). However, the leading digit would be at position a.len()+b.len(), which is out of bounds.

Wait, let me reconsider. The product of two numbers, one with a digits and one with b digits, has at most a+b digits. So the result fits exactly in a+b digits (positions 0 to a+b-1). The most significant digit is at position a+b-1.

Let me recompute. i ranges over a's digits (0 = least significant, up to a.len()-1). j ranges over b's digits (0 to b.len()-1). The product da * db has value da*db * 10^i * 10^j. So it contributes to position i+j (units) and i+j+1 (tens). The maximum position touched is (a.len()-1) + (b.len()-1) + 1 = a.len()+b.len()-1. So the max index is a.len()+b.len()-1, which is valid. Good.

But the carry propagation: after processing i-th digit of a, carry <= 9. k starts at i+b.len(). For i = a.len()-1, k starts at a.len()-1+b.len() = a.len()+b.len()-1, which is the last valid index. If carry propagates from there, k would become a.len()+b.len(), out of bounds!

Hmm, but can carry actually propagate beyond position a.len()+b.len()-1? Let me think. The total sum is at most (10^a - 1)(10^b - 1) < 10^(a+b). So it fits in a+b digits. The digit at position a+b-1 holds the leading digit(s). Since the total fits in a+b digits, there's no carry beyond position a+b-1. So the carry propagation should terminate within bounds.

But wait, let me reconsider the carry propagation loop. When i = a.len()-1 and we process, after the inner loop we have some carry <= 9, and k = i + b.len() = a.len()+b.len()-1. We do result[k] += carry, which might produce another carry. But we established the total fits in a+b digits, so result[a+b-1] should be the final leading digit and there should be no further carry.

Let me verify with an example. a = [9] (i.e., 9), b = [9] (i.e., 9). result = [0, 0].
- i=0, da=9. Inner loop: j=0, db=9. idx=0. cur = result[0] + 9*9 + 0 = 0 + 81 = 81. result[0] = 1, carry = 8. After inner loop, carry = 8. k = 0 + 1 = 1. result[1] = 0 + 8 = 8, carry = 0. k=2, but carry=0 so stop. result = [1, 8]. Reverse... wait, we reverse at the end. result currently [1, 8] (position 0 = units = 1, position 1 = tens = 8). So value = 81. Correct! trim_leading_zeros([1,8]) = [1,8]. Good.

Another example: a = [9,9] (99), b = [9,9] (99). result = [0,0,0,0].
- i=0, da=9 (units digit of a). 
  - j=0, db=9: idx=0, cur = 0 + 81 + 0 = 81. result[0]=1, carry=8.
  - j=1, db=9: idx=1, cur = 0 + 81 + 8 = 89. result[1]=9, carry=8.
  - After inner, carry=8. k = 0+2 = 2. result[2] = 0+8 = 8, carry=0. result=[1,9,8,0].
- i=1, da=9 (tens digit of a).
  - j=0, db=9: idx=1, cur = result[1] + 81 + 0 = 9 + 81 = 90. result[1]=0, carry=9.
  - j=1, db=9: idx=2, cur = result[2] + 81 + 9 = 8 + 81 + 9 = 98. result[2]=8, carry=9.
  - After inner, carry=9. k = 1+2 = 3. result[3] = 0 + 9 = 9, carry=0. result=[1,0,8,9].
- Reverse: [9,8,0,1]. Value = 9801. Correct! 99*99 = 9801.

Great, the multiplication works.

Now, let me handle the addition with signs.

Actually, let me define a cleaner approach. Let me create a struct that represents a signed big integer with a scale, and implement operations on it. But maybe it's cleaner to have the Decimal struct and helper functions.

Let me think about the structure of the code.

```rust
use std::cmp::Ordering;

pub struct Decimal {
    negative: bool,
    digits: Vec<u8>,
    scale: usize,
}
```

Wait, actually I realize there could be an issue with how I represent the digits and scale for addition. Let me reconsider.

When adding A (digits_A, scale_A) and B (digits_B, scale_B):
- Let common_scale = max(scale_A, scale_B).
- A's digits become digits_A padded with (common_scale - scale_A) zeros on the right.
- B's digits become digits_B padded with (common_scale - scale_B) zeros on the right.
- Now both have common_scale. Compare signs.
  - Same sign: result digits = abs_add(digits_A', digits_B'), sign = that sign, scale = common_scale.
  - Different sign: compare abs values. result digits = abs_sub(larger, smaller), sign = sign of larger, scale = common_scale.

Let me write a helper:

```rust
fn pad_right(digits: &[u8], scale_diff: usize) -> Vec<u8> {
    let mut result = digits.to_vec();
    for _ in 0..scale_diff {
        result.push(0);
    }
    result
}
```

Now let me think about the overall addition:

```rust
fn add_decimals(a: &Decimal, b: &Decimal) -> Decimal {
    // Align scales
    let common_scale = a.scale.max(b.scale);
    let scale_diff_a = common_scale - a.scale;
    let scale_diff_b = common_scale - b.scale;
    let digits_a = pad_right(&a.digits, scale_diff_a);
    let digits_b = pad_right(&b.digits, scale_diff_b);
    
    match (a.negative, b.negative) {
        (false, false) => {
            // both positive
            let sum = abs_add(&digits_a, &digits_b);
            Decimal::new_internal(false, sum, common_scale)
        }
        (true, true) => {
            // both negative
            let sum = abs_add(&digits_a, &digits_b);
            Decimal::new_internal(true, sum, common_scale)
        }
        (false, true) => {
            // a positive, b negative: a - |b|
            add_signed(false, &digits_a, true, &digits_b, common_scale)
        }
        (true, false) => {
            // a negative, b positive: |a| - b
            add_signed(true, &digits_a, false, &digits_b, common_scale)
        }
    }
}
```

Where add_signed handles the subtraction case:

```rust
fn add_signed(a_neg: bool, a: &[u8], b_neg: bool, b: &[u8], scale: usize) -> Decimal {
    // Compute a - b in terms of signed values, but let me think...
    // Actually here a has sign a_neg and b has sign b_neg, and they're different.
    // The result is (a_neg ? -|a| : |a|) + (b_neg ? -|b| : |b|).
    // Since signs differ, it's a subtraction of magnitudes.
    match abs_cmp(a, b) {
        Ordering::Equal => {
            // result is 0
            Decimal::new_internal(false, vec![0], scale)
        }
        Ordering::Less => {
            let diff = abs_sub(b, a);
            // sign is b's sign (since |b| > |a|)
            Decimal::new_internal(b_neg, diff, scale)
        }
        Ordering::Greater => {
            let diff = abs_sub(a, b);
            // sign is a's sign
            Decimal::new_internal(a_neg, diff, scale)
        }
    }
}
```

This looks right.

For subtraction A - B: negate B and add.

```rust
fn sub_decimals(a: &Decimal, b: &Decimal) -> Decimal {
    let neg_b = Decimal { negative: !b.negative, ..*b };
    add_decimals(a, &neg_b)
}
```

For multiplication:

```rust
fn mul_decimals(a: &Decimal, b: &Decimal) -> Decimal {
    let product = abs_mul(&a.digits, &b.digits);
    let scale = a.scale + b.scale;
    let negative = a.negative ^ b.negative;
    Decimal::new_internal(negative, product, scale)
}
```

Now `new_internal` should normalize (remove trailing zeros, leading zeros, handle zero sign).

```rust
impl Decimal {
    fn new_internal(negative: bool, mut digits: Vec<u8>, mut scale: usize) -> Decimal {
        // Normalize
        while scale > 0 {
            if let Some(&0) = digits.last() {
                digits.pop();
                scale -= 1;
            } else {
                break;
            }
        }
        while digits.len() > 1 {
            if digits.first() == Some(&0) {
                digits.remove(0);
            } else {
                break;
            }
        }
        if digits.iter().all(|&d| d == 0) {
            digits = vec![0];
            scale = 0;
            negative = false;
        }
        Decimal { negative, digits, scale }
    }
}
```

Now `try_from`:

```rust
impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        // Parse the string
        // Handle sign
        let bytes = input.as_bytes();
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
            return None;
        }
        // Now parse integer and fractional parts
        let mut digits: Vec<u8> = Vec::new();
        let mut scale = 0;
        let mut seen_dot = false;
        let mut digit_count = 0;
        while idx < bytes.len() {
            let c = bytes[idx];
            if c == b'.' {
                if seen_dot {
                    return None; // second dot
                }
                seen_dot = true;
                idx += 1;
            } else if c.is_ascii_digit() {
                digits.push(c - b'0');
                if seen_dot {
                    scale += 1;
                }
                idx += 1;
            } else {
                return None; // invalid character
            }
        }
        if digits.is_empty() {
            return None; // no digits
        }
        // Normalize
        Decimal::new_internal(negative, digits, scale)
    }
}
```

Now the traits.

```rust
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
        // Compare two decimals
        if self.negative != other.negative {
            return if self.negative { Ordering::Less } else { Ordering::Greater };
        }
        // Same sign
        let common_scale = self.scale.max(other.scale);
        let digits_a = pad_right(&self.digits, common_scale - self.scale);
        let digits_b = pad_right(&other.digits, common_scale - other.scale);
        let ord = abs_cmp(&digits_a, &digits_b);
        if self.negative {
            // reverse
            ord.reverse()
        } else {
            ord
        }
    }
}
```

Wait, for equal values with different representations, cmp should return Equal. Since abs_cmp compares absolute values with common scale, 1.2 and 1.20 would have digits [1,2] and [1,2,0] with common scale 2. abs_cmp([1,2], [1,2,0])... hmm, but abs_cmp trims leading zeros, not trailing. So [1,2] has length 2, [1,2,0] has length 3. Different lengths, so abs_cmp returns Less for [1,2] vs [1,2,0]. That's wrong!

I need to handle trailing zeros in abs_cmp, or pad to equal length first. Let me fix abs_cmp to account for the scale.

Actually, the issue is that when I pad_right for the common scale, the digits might have different lengths because the original digit vectors have different lengths (e.g., [1,2] for 1.2 and [1,2,0] for 1.20, both with scale... wait no).

Let me reconsider. 1.2 is stored as digits=[1,2], scale=1. 1.20 should be normalized to digits=[1], scale=0? No wait. 1.20 = 120 * 10^(-2). After normalization: trailing zeros. scale=2>0, last digit 0, pop -> digits=[1,2], scale=1. Now last digit 2, stop. So 1.20 normalizes to digits=[1,2], scale=1. Same as 1.2. Good, so they'd be identical after normalization.

But in the comparison, I'm comparing self and other which are already normalized (assuming I always normalize on construction). So I don't need to worry about trailing zeros IF everything is normalized.

But wait, in add_decimals etc., I create intermediate digit vectors via pad_right, which might have trailing zeros, but those get normalized by new_internal. But the comparison is between normalized Decimals. So self.digits and other.digits are normalized (no trailing zeros when scale>0, no leading zeros except single leading zero for values < 1).

So for comparison, both are normalized. Let me re-examine. 1.2 -> [1,2], scale 1. 1.20 -> normalized to [1,2], scale 1. So they're equal. Good.

But what about 1.5 and 1.50? 1.50 = 150*10^-2 -> normalize -> [1,5], scale 1. Same as 1.5. Good.

What about comparing 1.2 and 1.25? 1.2 -> [1,2], scale 1. 1.25 -> [1,2,5], scale 2. Common scale 2. pad [1,2] to scale 2: digits_a = [1,2,2]? No wait. pad_right appends zeros, not copies. Let me reconsider.

pad_right([1,2], 1) appends 1 zero -> [1,2,0]. And other is [1,2,5], scale 2, no padding. So digits_a = [1,2,0], digits_b = [1,2,5]. abs_cmp([1,2,0], [1,2,5]): lengths equal (3), compare lexicographically: [1,2,0] < [1,2,5]. So 1.2 < 1.25. Correct!

But wait, [1,2,0] has a trailing zero. abs_cmp compares lengths: both length 3. Then lexicographic. [1,2,0] vs [1,2,5]: first two equal, third 0 < 5. So [1,2,0] < [1,2,5]. Correct.

But what if pad_right creates a trailing zero that affects length comparison? Let me think of a case. Suppose self = [1,2] scale 1 (1.2), other = [1,2] scale 1 (1.2). Common scale 1. No padding. abs_cmp([1,2],[1,2]) = Equal. Good.

Now, the concern: after pad_right, digits_a and digits_b have the same length (= common_scale + max(len_a - scale_a, len_b - scale_b))? Let me verify. 

len_a - scale_a = number of integer digits of a. len_b - scale_b = number of integer digits of b. After padding, len(digits_a) = len_a + (common_scale - scale_a) = (len_a - scale_a) + common_scale. Similarly len(digits_b) = (len_b - scale_b) + common_scale. These are equal iff len_a - scale_a == len_b - scale_b, i.e., same number of integer digits.

If they have different numbers of integer digits, then after padding they have different lengths, and abs_cmp correctly compares by length first. Since no leading zeros (normalized), longer = larger. Good.

But there's a subtle issue: what if one has more integer digits but the other... no, with no leading zeros, more digits = larger. Good.

So abs_cmp works as long as inputs are normalized (no leading zeros). And after padding, the integer parts still have no leading zeros (padding adds trailing zeros). Good.

But wait, I need abs_cmp to compare correctly even with the trailing zeros from padding. Since both padded vectors have the same length when integer parts have same number of digits, lexicographic comparison works. When integer parts have different number of digits, the lengths differ and length comparison works. 

Hold on, let me reconsider. If integer parts have the same number of digits, then after padding both have length = int_digits + common_scale, same length. Trailing zeros are fine for lexicographic comparison. Good.

So abs_cmp as I wrote it (compare by trimmed length, then lexicographic) works. But actually, I should be careful: abs_cmp trims leading zeros. The padded vectors have no leading zeros (since originals are normalized). So trimming does nothing. But to be safe, let me keep the trim.

Actually, wait. There's still a subtle issue. Let me reconsider the case where the padded vector might have a different issue. Let me just make abs_cmp robust: it should compare two non-negative integers. As long as I pass properly-sized vectors, it's fine.

OK here's a cleaner idea for comparison: instead of padding, I can compare by first making scales equal. But I already do that. Let me just double-check abs_cmp handles the padded vectors. It compares lengths first (after trimming leading zeros), then lexicographic. For padded vectors with same integer-digit count, lengths are equal, lexicographic works. Good.

Now, let me reconsider whether I even need the sign in comparison to be handled via the magnitude comparison. Yes: if signs differ, the negative one is smaller. If signs same, compare magnitudes and reverse if negative. Good.

Edge case: 0. Both have digits=[0], scale=0, negative=false. cmp returns Equal. Good.

Now, let me also think about the `Display` trait, which might be needed for tests? The problem says implement PartialEq, PartialOrd, Add, Sub, Mul. Let me also implement Display just in case, but it's probably not required. Let me check the typical exercism tests for decimal.

The exercism decimal tests typically test:
- equality (==)
- ordering (<, <=, >, >=)
- addition, subtraction, multiplication
- construction from string

Let me implement Display to be safe, since some tests might print. Actually, let me look at what's standard. The tests usually do things like `assert_eq!(Decimal::try_from("0.7"), d1)` and arithmetic. Let me implement Display for completeness but it might not be strictly needed.

Let me think about Display. To display a Decimal:
- If negative, prefix '-'.
- Integer part = first (len - scale) digits.
- If scale > 0, '.', then fractional part = last `scale` digits.

E.g., digits=[1,2,3,4], scale=2 -> "12.34". digits=[5], scale=1 -> "0.5". digits=[0], scale=0 -> "0".

```rust
impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        let int_digits = self.digits.len() - self.scale;
        // integer part
        for &d in &self.digits[..int_digits] {
            write!(f, "{}", d)?;
        }
        if self.scale > 0 {
            write!(f, ".")?;
            for &d in &self.digits[int_digits..] {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
}
```

Wait, int_digits = len - scale. For digits=[1,2,3,4], scale=2, int_digits=2. Integer part = digits[0..2] = [1,2] -> "12". Fractional = digits[2..4] = [3,4] -> "34". So "12.34". Good.

For digits=[5], scale=1, int_digits=0. Integer part = digits[0..0] = [] -> "". Then scale>0, write ".", fractional = digits[0..1] = [5] -> "5". So ".5". Hmm, but we want "0.5". Let me handle the case where int_digits == 0: write "0".

```rust
if int_digits == 0 {
    write!(f, "0")?;
}
```

Actually, let me restructure:

```rust
impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        let int_digits = self.digits.len() - self.scale;
        if int_digits == 0 {
            write!(f, "0")?;
        } else {
            for &d in &self.digits[..int_digits] {
                write!(f, "{}", d)?;
            }
        }
        if self.scale > 0 {
            write!(f, ".")?;
            for &d in &self.digits[int_digits..] {
                write!(f, "{}", d)?;
            }
        }
        Ok(())
    }
}
```

For digits=[5], scale=1: int_digits=0, write "0", then ".", then "5" -> "0.5". Good.

Now, let me reconsider the whole thing and think about potential issues.

One concern: the `new_internal` normalization. Let me trace through multiplication. mul_decimals creates product = abs_mul(...), then new_internal. abs_mul already trims leading zeros and returns [0] for zero products. new_internal then removes trailing zeros (if scale>0). Good.

Let me trace 1.2 * 2.5. a=[1,2] scale 1, b=[2,5] scale 1. abs_mul([1,2],[2,5]): 
result = [0,0,0].
- i=0, da=2: j=0, db=5: idx=0, cur=0+10=10, result[0]=0, carry=1. After inner, carry=1, k=1, result[1]=0+1=1, carry=0. result=[0,1,0].
- i=1, da=1: j=0, db=5: idx=1, cur=result[1]+5+0=1+5=6, result[1]=6, carry=0. result=[0,6,0].
- Reverse: [0,6,0] reversed = [0,6,0]. trim_leading_zeros: first is 0, but len>1, remove -> [6,0]. So product=[6,0], scale=2.
- new_internal([6,0], 2): scale>0, last digit 0, pop -> [6], scale=1. Then no more trailing zeros. No leading zeros. Result: [6], scale 1, negative false. Value = 6*10^-1 = 0.6. And 1.2*2.5 = 3.0. Wait, that's wrong!

Let me recompute. 1.2 * 2.5 = 3.0. But I got 0.6. Let me recheck.

Oh wait, I think I made an arithmetic error. abs_mul([1,2],[2,5]) should be 12 * 25 = 300. Let me redo.

a=[1,2] represents 12. b=[2,5] represents 25. Product = 300. digits should be [3,0,0], scale 2, value 300*10^-2 = 3.0.

Let me redo the multiplication:
result = [0,0,0] (length 2+2=4? No, a.len()=2, b.len()=2, so result length = 4). Let me redo. result = [0,0,0,0].

- i=0, da = a[1] = 2 (since we iterate a.iter().rev(), first is last element = 2). 
  - j=0, db = b[1] = 5. idx = 0. cur = result[0] + 2*5 + 0 = 0 + 10 = 10. result[0] = 0, carry = 1.
  - After inner loop, carry = 1. k = i + b.len() = 0 + 2 = 2. result[2] = 0 + 1 = 1, carry = 0.
  - result = [0, 0, 1, 0].
- i=1, da = a[0] = 1.
  - j=0, db = b[1] = 5. idx = 1. cur = result[1] + 1*5 + 0 = 0 + 5 = 5. result[1] = 5, carry = 0.
  - j=1, db = b[0] = 2. idx = 2. cur = result[2] + 1*2 + 0 = 1 + 2 = 3. result[2] = 3, carry = 0.
  - After inner, carry = 0.
  - result = [0, 5, 3, 0].
- Reverse: [0, 3, 5, 0]. trim_leading_zeros: first is 0, remove -> [3, 5, 0]. So product = [3,5,0], scale = 2.
- new_internal: scale=2>0, last digit 0, pop -> [3,5], scale=1. last digit 5, stop. No leading zeros. Result [3,5] scale 1 = 35*10^-1 = 3.5.

Wait, that gives 3.5, but 1.2*2.5 = 3.0. Let me recompute 12*25. 12*25 = 300. Yes. So digits should represent 300, i.e., [3,0,0], scale 2, value 3.0.

But I got [3,5,0]. Let me recheck the multiplication. 12 * 25:
- 12 * 5 = 60.
- 12 * 20 = 240.
- Total = 300.

In my algorithm:
result = [0,0,0,0].
- i=0 (units digit of a, which is 2): 
  - j=0 (units of b, 5): result[0] += 2*5 = 10 -> result[0]=0, carry 1. Propagate: result[2] += 1 -> result[2]=1.
  
  Wait, that's wrong! 2*5 = 10, which should go to positions 0 and 1 (units and tens), not positions 0 and 2.

I see the bug. When I carry, I should propagate to the next position (idx+1), but I did `k = i + b.len()` which jumps. Let me reconsider.

The standard multiplication: for digit i of a and digit j of b, product contributes to position i+j (units part) and i+j+1 (tens part, i.e., carry). So after computing result[i+j] = cur % 10, the carry should go to position i+j+1.

In my inner loop, I do `result[idx] = cur % 10; carry = cur / 10;` where idx = i+j. Then after the inner loop, I propagate the final carry starting at k = i + b.len(). But the final carry should

Time is up. Stop thinking and write the final answer now.