Let me implement an arbitrary-precision Decimal class in Rust.

The key insight is that I need to represent decimals exactly. A decimal number can be represented as an integer mantissa times 10 to some power (the exponent). For example, 0.1 = 1 × 10^(-1), 0.3 = 3 × 10^(-1).

To handle arbitrary precision, I'll use a big integer representation. Since I can't use the bigdecimal crate, I need to implement my own big integer arithmetic or use a Vec of digits.

Let me think about the design:

A Decimal can be represented as:
- sign (positive or negative)
- a big integer mantissa
- an exponent (base 10)

So the value is sign × mantissa × 10^exponent.

For example:
- 0.1 → mantissa=1, exponent=-1
- 123.456 → mantissa=123456, exponent=-3
- 100 → mantissa=1, exponent=2

Let me think about how to normalize. I'll keep the exponent and normalize so that the mantissa has no trailing zeros when possible... Actually, for exact comparison, I need to be careful.

Let me use a representation:
- sign: bool (or i8)
- digits: Vec<u8> representing the integer mantissa (big-endian or little-endian)
- scale/exponent: the power of 10

Actually, let me think about normalization. To make comparison and equality easy, I should normalize each Decimal so that the same value has the same representation. 

One approach: store the value as a rational number with a power-of-10 denominator. So value = numerator / 10^scale where numerator is a big integer and scale >= 0.

For example:
- 0.1 = 1 / 10^1, numerator=1, scale=1
- 0.30 = 30 / 10^2 = 3 / 10, so normalize to numerator=3, scale=1
- 100 = 100 / 10^0, numerator=100, scale=0

To normalize, I divide numerator by 10 while it ends in 0 and scale > 0.

This gives a canonical form. Then:
- Equality: compare numerators and scales
- Comparison: align scales and compare numerators
- Addition: align scales, add numerators
- Subtraction: align scales, subtract numerators
- Multiplication: multiply numerators, add scales

Let me implement a big integer for non-negative numbers. I'll represent it as a Vec<u8> in little-endian (digits base 10) or maybe base 10^9 for efficiency. For simplicity and correctness, let me use base 10 digits, or maybe use u64 arithmetic with a Vec of u64 limbs.

Actually, let me think about efficiency vs simplicity. The tests probably aren't huge, so I'll use a simple approach. Let me use a Vec<u8> representing base-10 digits, little-endian (index 0 is least significant).

Hmm, but multiplication and addition of big numbers... Let me use a cleaner representation.

Let me use a Vec<u64> of limbs in base 10^9 (or just base 10). Actually let me keep it simple with base 10 digits stored as Vec<u8>.

Wait, let me reconsider. Let me use a Vec<u8> where each element is a digit 0-9, little-endian. This makes it easy to work with decimal representation.

Actually, let me think about the operations I need:
1. Parse from string
2. Normalize (remove trailing zeros from mantissa, adjusting scale)
3. Add two big integers
4. Subtract big integers (with sign handling)
5. Multiply big integers
6. Compare big integers
7. Compare two Decimals (align scales)
8. Add/Sub/Mul two Decimals

Let me design a helper for non-negative big integers represented as Vec<u8> little-endian.

Actually, I think it's cleaner to store the mantissa as a Vec<u8> in big-endian order (natural order) or little-endian. Let me use little-endian for easier arithmetic.

Let me define an internal struct for non-negative integers:

```rust
struct BigUint {
    // little-endian, base 10, no leading zeros (except value 0 is empty or [0])
    digits: Vec<u8>,
}
```

Operations:
- `from_str(input)` - parse a string of digits
- `add(&self, other)` 
- `sub(&self, other)` - assumes self >= other
- `mul(&self, other)`
- `cmp(&self, other)`
- `is_zero()`

Let me write these.

For addition of two little-endian base-10 numbers:
```rust
fn add(&self, other: &BigUint) -> BigUint {
    let mut result = Vec::new();
    let mut carry = 0;
    let len = self.digits.len().max(other.digits.len());
    for i in 0..len {
        let a = if i < self.digits.len() { self.digits[i] } else { 0 };
        let b = if i < other.digits.len() { other.digits[i] } else { 0 };
        let sum = a as u16 + b as u16 + carry as u16;
        result.push((sum % 10) as u8);
        carry = sum / 10;
    }
    if carry > 0 {
        result.push(carry as u8);
    }
    BigUint { digits: result }
}
```

For subtraction (self >= other):
```rust
fn sub(&self, other: &BigUint) -> BigUint {
    let mut result = Vec::new();
    let mut borrow = 0;
    for i in 0..self.digits.len() {
        let a = self.digits[i] as i16;
        let b = if i < other.digits.len() { other.digits[i] as i16 } else { 0 };
        let mut diff = a - b - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    // remove leading zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    BigUint { digits: result }
}
```

For multiplication:
```rust
fn mul(&self, other: &BigUint) -> BigUint {
    let mut result = vec![0u8; self.digits.len() + other.digits.len()];
    for (i, &a) in self.digits.iter().enumerate() {
        let mut carry = 0u16;
        for (j, &b) in other.digits.iter().enumerate() {
            let cur = result[i + j] as u16 + a as u16 * b as u16 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        if carry > 0 {
            result[i + other.digits.len()] += carry as u8;
        }
    }
    // remove leading zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    BigUint { digits: result }
}
```

Wait, I need to be careful with `result[i + other.digits.len()] += carry as u8;` because it might exceed 9. Let me handle carry properly. Actually since result[i+j] is at most 9 and we add carry which is at most... hmm. Let me think.

Actually the standard schoolbook multiplication: at position i+j we accumulate. The carry handling: after the inner loop, carry could be up to 9 (from a*b max 81 + previous). Let me just add carry and propagate. Actually `result[i + other.digits.len()] += carry as u8` could make it up to 9 + 8 = 17 which is > 9. That's a bug.

Let me fix by propagating the carry properly:

```rust
fn mul(&self, other: &BigUint) -> BigUint {
    let mut result = vec![0u8; self.digits.len() + other.digits.len()];
    for (i, &a) in self.digits.iter().enumerate() {
        let mut carry = 0u16;
        for (j, &b) in other.digits.iter().enumerate() {
            let cur = result[i + j] as u16 + a as u16 * b as u16 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        let mut k = i + other.digits.len();
        while carry > 0 {
            let cur = result[k] as u16 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    BigUint { digits: result }
}
```

Hmm, but k could exceed the vector length. Since result has length self.digits.len() + other.digits.len(), and i < self.digits.len(), j < other.digits.len(), the max index is (self.digits.len()-1) + (other.digits.len()-1). After the loop, carry propagates starting at i + other.digits.len(). The total number of digits in product is at most self.digits.len() + other.digits.len(), so k won't exceed the vector length... Let me verify: the product of two numbers with m and n digits has at most m+n digits. The result vector has m+n slots. The propagation should fit. Let me not worry too much; the while loop with k incrementing is fine as long as k < result.len(). Since the result can't have more than m+n digits, and we start propagation at position i + n < m + n, and we only add at most one more digit, it should be fine. Actually let me just be safe and it should work.

Actually, let me reconsider. The maximum value of cur during propagation: result[k] is at most 9, carry is at most 8 (from previous division). So cur is at most 17, new digit 7, carry 1. So it propagates fine. And k won't exceed m+n because the product fits. OK good.

For comparison:
```rust
fn cmp(&self, other: &BigUint) -> Ordering {
    // remove leading zeros first (assume normalized)
    match self.digits.len().cmp(&other.digits.len()) {
        Ordering::Less => Ordering::Less,
        Ordering::Greater => Ordering::Greater,
        Ordering::Equal => {
            for i in (0..self.digits.len()).rev() {
                match self.digits[i].cmp(&other.digits[i]) {
                    Ordering::Equal => continue,
                    other => return other,
                }
            }
            Ordering::Equal
        }
    }
}
```

Wait, this assumes no leading zeros. I normalize by removing leading zeros. But value 0 should be represented as empty vec or [0]. Let me use empty vec for 0, or [0]. Let me use empty vec to represent 0, and handle that. Actually, let me keep it as [0] but then len comparison... Hmm. Let me normalize to empty vec for zero. Then cmp handles it: empty vs empty = equal, empty vs [5] = Less.

Actually, let me just make zero represented as empty vec. Then in sub, I remove leading zeros and if it becomes empty, that's zero.

Let me now think about the Decimal struct.

```rust
pub struct Decimal {
    // numerator as BigUint (non-negative), scale (>= 0), sign
    magnitude: BigUint,
    scale: u32,
    is_negative: bool,
}
```

Value = (-1)^is_negative × magnitude × 10^(-scale).

Parsing from string:
- Handle optional leading '+' or '-'
- Parse integer part and fractional part
- Combine: digits = integer_part + fractional_part (as the mantissa)
- scale = length of fractional_part
- Remove leading zeros from mantissa
- If mantissa is zero, is_negative = false
- Normalize? Actually the mantissa might have leading zeros removed during normalization.

Wait, let me think. For "123.456", integer part "123", fractional "456", mantissa = "123456", scale = 3. Value = 123456 × 10^(-3) = 123.456. Good.

For "0.1", integer "0", fractional "1", mantissa = "01" → normalize to "1", scale = 1. Value = 1 × 10^(-1) = 0.1. Good.

For "100", integer "100", no fractional, mantissa = "100", scale = 0. Value = 100. Good.

For "0.30", integer "0", fractional "30", mantissa = "030" → normalize to "3", scale = 1. Value = 3 × 10^(-1) = 0.3. Good.

So normalization removes leading zeros from the mantissa. This ensures canonical form: 0.3 and 0.30 both become mantissa=3, scale=1.

But wait, for equality, 0.30 should equal 0.3. With normalization, both become mantissa=3, scale=1. Good.

But what about 1.0 and 1? "1.0" → mantissa "10", scale 1 → normalize to mantissa "1", scale 0. "1" → mantissa "1", scale 0. Both equal. Good.

Hmm wait, but there's a subtlety. Consider "1.0" and "1.00". "1.00" → mantissa "100", scale 2 → normalize to mantissa "1", scale 0. Good.

So normalization: remove leading zeros from mantissa. This is enough for canonical form because the scale is determined by the number of fractional digits, and leading zeros in the mantissa don't change the value.

Wait, is that right? Let me reconsider. The mantissa is the concatenation of integer and fractional digits. Removing leading zeros: "00123456" → "123456". The scale stays the same. So 0.1 → "01" → "1", scale 1. Yes.

But hold on, what about trailing zeros? "1.50" → mantissa "150", scale 2. Should this equal "1.5" → mantissa "15", scale 1? 

"1.50" = 150 × 10^(-2) = 1.5. "1.5" = 15 × 10^(-1) = 1.5. These are equal as values but have different (magnitude, scale) representations: (150, 2) vs (15, 1).

So I need to handle trailing zeros too! Removing trailing zeros from mantissa and decreasing scale.

"1.50" → mantissa "150", scale 2. Remove trailing zero: mantissa "15", scale 1. Now matches "1.5".

So normalization should:
1. Remove leading zeros from mantissa.
2. Remove trailing zeros from mantissa, decreasing scale accordingly.

Wait, but removing trailing zeros and decreasing scale: "150" scale 2 → "15" scale 1 → "15" scale 1 (no more trailing zeros). Good.

Let me reconsider: mantissa "150", scale 2. The last digit is 0, so remove it: mantissa "15", scale 1. Now last digit is 5, stop. Result: (15, 1). Good.

But careful: I should only remove trailing zeros, and each removal decreases scale by 1. And I should stop when mantissa is 0.

Let me write a normalize function:
```rust
fn normalize(&mut self) {
    // Remove leading zeros
    while self.magnitude.digits.len() > 1 && self.magnitude.digits[... ] == 0 {
        // leading zeros are at the end (big-endian)... 
    }
}
```

Hmm, I need to decide the digit order. Let me reconsider. I said little-endian (index 0 is least significant). So leading zeros (most significant) are at the end of the vec, and trailing zeros (least significant) are at the beginning of the vec.

This is getting confusing. Let me reconsider the representation.

Let me use big-endian: digits[0] is the most significant digit. So "123456" is stored as [1,2,3,4,5,6]. Then:
- Leading zeros are at the front (index 0).
- Trailing zeros are at the end (last index).

Arithmetic is a bit more annoying with big-endian, but let me think. Actually, for arithmetic, little-endian is more natural. Let me keep arithmetic internally with little-endian and convert.

Hmm, let me just be consistent. Let me use little-endian everywhere and be careful.

Little-endian: digits[0] is least significant. So for value 123456, digits = [6,5,4,3,2,1].

Leading zeros (most significant) are at the END of the vec.
Trailing zeros (least significant) are at the BEGINNING of the vec.

For the Decimal, the mantissa is the integer value. Let me store it as little-endian BigUint.

Normalization:
1. Remove leading zeros (at the end): while len > 1 and last digit == 0, pop.
2. Remove trailing zeros (at the beginning) and decrease scale: while len > 0 and first digit == 0 and scale > 0, remove first digit (shift left) and scale -= 1.

Wait, removing the least significant digit and dividing by 10: value = value / 10, scale -= 1. Yes.

Let me write:
```rust
fn normalize(&mut self) {
    // Remove leading zeros (most significant, at end of little-endian vec)
    while self.magnitude.digits.len() > 1 && *self.magnitude.digits.last().unwrap() == 0 {
        self.magnitude.digits.pop();
    }
    // Remove trailing zeros (least significant, at start) and reduce scale
    while self.magnitude.digits.first() == Some(&0) && self.scale > 0 {
        self.magnitude.digits.remove(0);
        self.scale -= 1;
    }
}
```

Wait, but there's an issue. After removing leading zeros, if the value is exactly zero, digits might be [0]. Then the trailing zero removal: first() == Some(&0) and scale > 0. Hmm, if value is 0, e.g., "0.0" → mantissa "00" scale 1. Leading zeros: "00" → pop → "0" (len 1, stop). Then trailing zeros: first() == 0 and scale 1 > 0 → remove → empty, scale 0. So digits = [], scale 0. Value 0. Good. But empty vec for zero.

Actually wait, "0.0": integer "0", fractional "0". mantissa = "00". As little-endian: [0, 0]. Scale 1. Normalize: leading zeros: last is 0, pop → [0]. len 1, stop. Trailing zeros: first is 0, scale 1 > 0: remove(0) → [], scale 0. So digits = [], scale 0. Good, represents zero.

But then for a value like "0.00" → mantissa "000" scale 2 → [0,0,0]. Leading: pop → [0,0] → [0]. Trailing: remove → [] scale 1 → first() is None (empty), stop. So digits = [], scale 1. Hmm, scale is 1 but value is 0. That's fine, 0 × 10^(-1) = 0. But is it canonical? "0" → mantissa "0" scale 0 → [0]. Leading: len 1 stop. Trailing: first is 0 but scale 0, stop. So digits = [0], scale 0.

So "0" → ([0], 0) and "0.00" → ([], 1). These should be equal! But they have different representations. Hmm.

The issue is zero. Let me special-case zero: if the magnitude is zero, always represent as digits = [] (empty) and scale = 0. Or always [0] scale 0.

Let me handle zero specially in normalize:
```rust
fn normalize(&mut self) {
    // If zero, canonical form is empty digits, scale 0
    if self.magnitude.digits.is_empty() {
        self.scale = 0;
        return;
    }
    // ... 
}
```

Wait, but I need the magnitude to become empty when zero. Let me trace "0.00": mantissa "000" → [0,0,0], scale 2. Leading zeros: pop → [0,0] → [0]. Now digits = [0], not empty. Trailing zeros: first == 0 and scale 2 > 0 → remove → [] scale 1. Now empty. So after this loop, digits is empty. Then I check is_empty → set scale 0. 

Let me reorder: do the trailing zero removal first (which empties the vec for zero), then check.

Actually let me just do:
```rust
fn normalize(&mut self) {
    // Remove leading zeros
    while self.magnitude.digits.len() > 1 && *self.magnitude.digits.last().unwrap() == 0 {
        self.magnitude.digits.pop();
    }
    // Remove trailing zeros and reduce scale
    while self.magnitude.digits.first() == Some(&0) && self.scale > 0 {
        self.magnitude.digits.remove(0);
        self.scale -= 1;
    }
    // Canonical zero
    if self.magnitude.digits.is_empty() {
        self.scale = 0;
    }
}
```

Trace "0.00": mantissa [0,0,0] scale 2. Leading: pop → [0,0] → [0] (len 1 stop). Trailing: first==0, scale 2>0 → remove → [] scale 1. first() is None now, stop. Empty → scale 0. Result ([], 0). 

Trace "0": mantissa [0] scale 0. Leading: len 1 stop. Trailing: first==0 but scale 0, stop. Not empty. Result ([0], 0).

Hmm, "0" → ([0], 0) and "0.00" → ([], 0). Still different! Because "0" never gets its single zero removed.

The problem: for "0", the mantissa is a single [0], and my trailing-zero removal stops because... wait no. Let me re-trace "0". mantissa "0" → [0], scale 0. Trailing removal: first() == Some(&0) is true, but scale 0, so condition `self.scale > 0` is false. So no removal. Digits stays [0]. 

For "0.00", scale was 2 so removal happened. The difference is the scale.

To make them consistent, I should remove trailing zeros regardless of scale, but keep at least... hmm. Actually the issue is that "0" with scale 0 and "0.00" with scale reduced to 0 should both be the same.

Let me think differently. When the value is zero, I want a canonical representation. Let me just check: if magnitude is zero (all digits zero), set to canonical zero.

Actually, the cleanest: after normalization, if the value is zero, force digits = [] and scale = 0. But "0" has digits [0] which represents zero. So:

```rust
fn normalize(&mut self) {
    // Remove leading zeros
    while self.magnitude.digits.len() > 1 && *self.magnitude.digits.last().unwrap() == 0 {
        self.magnitude.digits.pop();
    }
    // Remove trailing zeros and reduce scale
    while self.magnitude.digits.first() == Some(&0) && self.scale > 0 {
        self.magnitude.digits.remove(0);
        self.scale -= 1;
    }
    // If the remaining value is zero, canonicalize
    if self.magnitude.digits.iter().all(|&d| d == 0) {
        self.magnitude.digits.clear();
        self.scale = 0;
    }
}
```

Trace "0": mantissa [0] scale 0. Leading: stop (len 1). Trailing: first==0 but scale 0, stop. Then check all zeros: [0] all zero → clear → [] scale 0. Result ([], 0). 

Trace "0.00": → ([], 0) as before. 

Trace "100": mantissa "100" → little-endian [0,0,1] scale 0. Leading: last is 1, stop. Trailing: first==0 but scale 0, stop. All zeros? No (has 1). So stays [0,0,1] scale 0. Value = 100. Good.

Wait, but "100" should equal "1e2" etc. Let me check "100.0": mantissa "1000" → [0,0,0,1] scale 1. Leading: last is 1, stop. Trailing: first==0, scale 1>0 → remove → [0,0,1] scale 0. first==0 but scale 0, stop. All zeros? No. Stays [0,0,1] scale 0. Matches "100". 

Now, what about the sign of zero? -0. Should be treated as 0. In parse, if magnitude is zero, set is_negative = false. Let me handle that.

Now for the BigUint, I need to handle the empty vec as zero. Let me make sure add/sub/mul/cmp handle empty vec as zero.

cmp: if both empty, Equal. If self empty and other not, Less. Etc. My cmp implementation:
```rust
fn cmp(&self, other: &BigUint) -> Ordering {
    match self.digits.len().cmp(&other.digits.len()) {
        Ordering::Less => Ordering::Less,
        Ordering::Greater => Ordering::Greater,
        Ordering::Equal => {
            for i in (0..self.digits.len()).rev() {
                match self.digits[i].cmp(&other.digits[i]) {
                    Ordering::Equal => continue,
                    o => return o,
                }
            }
            Ordering::Equal
        }
    }
}
```
For empty vs empty: len equal (0), loop doesn't run, Equal. Good.
For empty vs [5]: len 0 vs 1, Less. Good.
For [0] vs [0]: len equal, loop i=0, 0==0 continue, Equal. Good.

OK. Now let me think about the Decimal comparison.

To compare two Decimals, I need to align scales. value = sign × magnitude × 10^(-scale).

To compare a and b:
- If signs differ, the negative one is smaller (unless both zero).
- If signs same, compare magnitudes with aligned scales.

To align scales: multiply the one with smaller scale by 10^(difference) to make scales equal. Or just compare magnitude_a × 10^(scale_b) vs magnitude_b × 10^(scale_a).

Actually, simplest: bring both to the same scale (the max scale) by padding the smaller-scale one with trailing zeros (in the least significant position, i.e., prepend zeros to the little-endian vec).

Wait, padding with trailing zeros in decimal means multiplying by 10. If I have magnitude with scale s, and I want scale s+k, I multiply magnitude by 10^k, which means prepending k zeros at the least significant end (front of little-endian vec).

Let me write a helper to align:
```rust
fn scaled_magnitude(&self, target_scale: u32) -> BigUint {
    if self.scale >= target_scale {
        self.magnitude.clone()
    } else {
        // need to multiply by 10^(target_scale - self.scale)
        // prepend (target_scale - self.scale) zeros
        let diff = (target_scale - self.scale) as usize;
        let mut digits = vec![0u8; diff];
        digits.extend_from_slice(&self.magnitude.digits);
        BigUint { digits }
    }
}
```

Then compare:
```rust
fn partial_cmp(&self, other: &Decimal) -> Option<Ordering> {
    // handle sign
    if self.is_negative != other.is_negative {
        // if both zero... but zero can't be negative due to normalization
        return if self.is_negative { Some(Ordering::Less) } else { Some(Ordering::Greater) };
    }
    let scale = self.scale.max(other.scale);
    let a = self.scaled_magnitude(scale);
    let b = other.scaled_magnitude(scale);
    let ord = a.cmp(&b);
    if self.is_negative {
        ord.reverse()
    } else {
        Some(ord)
    }
}
```

Wait, but if both are zero and same sign... since zero is never negative, both would have is_negative = false. Then sign same, compare magnitudes: both zero, Equal. Good.

But what if one is -0? We normalize -0 to +0, so is_negative = false. Good.

Hmm, but what if self is negative zero and other is positive zero? After normalization both are positive zero. So no issue.

Now addition. a + b:
- If signs differ, it's like subtraction of magnitudes.
- If signs same, add magnitudes.

Let me handle:
```rust
fn add(&self, other: &Decimal) -> Decimal {
    if self.is_negative != other.is_negative {
        // different signs: subtract smaller magnitude from larger
        let scale = self.scale.max(other.scale);
        let a = self.scaled_magnitude(scale);
        let b = other.scaled_magnitude(scale);
        match a.cmp(&b) {
            Ordering::Less => {
                // |other| > |self|, result has other's sign
                let mut result = Decimal {
                    magnitude: b.sub(&a),
                    scale,
                    is_negative: other.is_negative,
                };
                result.normalize();
                result
            }
            Ordering::Greater => {
                let mut result = Decimal {
                    magnitude: a.sub(&b),
                    scale,
                    is_negative: self.is_negative,
                };
                result.normalize();
                result
            }
            Ordering::Equal => {
                // zero
                Decimal { magnitude: BigUint { digits: vec![] }, scale: 0, is_negative: false }
            }
        }
    } else {
        // same sign
        let scale = self.scale.max(other.scale);
        let a = self.scaled_magnitude(scale);
        let b = other.scaled_magnitude(scale);
        let mut result = Decimal {
            magnitude: a.add(&b),
            scale,
            is_negative: self.is_negative,
        };
        result.normalize();
        result
    }
}
```

Subtraction: a - b = a + (-b). So I can implement sub in terms of add, or directly. Let me just negate the sign of other and add.

```rust
fn sub(&self, other: &Decimal) -> Decimal {
    let negated = Decimal {
        magnitude: other.magnitude.clone(),
        scale: other.scale,
        is_negative: !other.is_negative,
    };
    self.add(&negated)
}
```

Multiplication: a × b:
- sign = self.is_negative XOR other.is_negative
- magnitude = self.magnitude.mul(other.magnitude)
- scale = self.scale + other.scale

```rust
fn mul(&self, other: &Decimal) -> Decimal {
    let mut result = Decimal {
        magnitude: self.magnitude.mul(&other.magnitude),
        scale: self.scale + other.scale,
        is_negative: self.is_negative != other.is_negative,
    };
    result.normalize();
    result
}
```

Now, parsing. Let me write try_from.

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut idx = 0;
    let mut is_negative = false;
    if bytes[idx] == b'+' {
        idx += 1;
    } else if bytes[idx] == b'-' {
        is_negative = true;
        idx += 1;
    }
    if idx >= bytes.len() {
        return None;
    }
    // Now parse digits
    let mut mantissa: Vec<u8> = Vec::new(); // little-endian
    let mut scale: u32 = 0;
    let mut seen_dot = false;
    let mut any_digit = false;
    while idx < bytes.len() {
        let c = bytes[idx];
        if c == b'.' {
            if seen_dot {
                return None;
            }
            seen_dot = true;
            idx += 1;
        } else if c.is_ascii_digit() {
            any_digit = true;
            mantissa.push(c - b'0'); // little-endian, so push appends more significant... 
            // wait, this is wrong for little-endian
            idx += 1;
        } else {
            return None;
        }
    }
    if !any_digit {
        return None;
    }
    // mantissa is currently big-endian (in order of appearance). Convert to little-endian.
    // ...
}
```

Hmm, I'm pushing digits in order of appearance, which gives big-endian. But my BigUint is little-endian. Let me reverse, or build little-endian directly.

Actually, let me reconsider. When parsing "123.456", I encounter '1', '2', '3', '.', '4', '5', '6'. The mantissa digits in order are 1,2,3,4,5,6 (big-endian). To store little-endian, I reverse: 6,5,4,3,2,1.

But the scale: after the dot, each digit increases scale by 1. So scale = 3 for "123.456".

Let me build the mantissa as big-endian first (in order), then convert to little-endian. Or build little-endian directly by inserting at front. Let me just build big-endian and reverse at the end. Actually, let me store as little-endian directly.

When I read a digit after the dot, scale += 1. The mantissa as a string is integer_part + fractional_part. The least significant digit is the last fractional digit.

Let me build the mantissa in big-endian order (as I read), then reverse to get little-endian.

Actually, simpler: collect all digit chars into a String in order (big-endian), then create BigUint from that string.

Let me write a BigUint::from_str for a digit string:
```rust
impl BigUint {
    fn from_digits(s: &str) -> BigUint {
        // s is big-endian digit string, e.g. "123456"
        let mut digits: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
        digits.reverse(); // now little-endian
        BigUint { digits }
    }
}
```

But wait, I need to handle scale separately. Let me collect the full digit string and the scale.

Let me restructure parse:
```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut idx = 0;
    let mut is_negative = false;
    if bytes[idx] == b'+' {
        idx += 1;
    } else if bytes[idx] == b'-' {
        is_negative = true;
        idx += 1;
    }
    if idx >= bytes.len() {
        return None;
    }
    let mut digit_chars: Vec<u8> = Vec::new(); // big-endian digit values
    let mut scale: u32 = 0;
    let mut seen_dot = false;
    let mut any_digit = false;
    while idx < bytes.len() {
        let c = bytes[idx];
        match c {
            b'.' => {
                if seen_dot { return None; }
                seen_dot = true;
                idx += 1;
            }
            b'0'..=b'9' => {
                any_digit = true;
                if seen_dot {
                    scale += 1;
                }
                digit_chars.push(c - b'0');
                idx += 1;
            }
            _ => return None,
        }
    }
    if !any_digit {
        return None;
    }
    // Build big-endian digit string and reverse to little-endian
    let mut digits: Vec<u8> = digit_chars.clone();
    digits.reverse();
    let mut magnitude = BigUint { digits };
    // normalize leading zeros handled in normalize; but let's also handle sign of zero
    let mut decimal = Decimal {
        magnitude,
        scale,
        is_negative,
    };
    decimal.normalize();
    if decimal.magnitude.digits.is_empty() {
        // zero
        decimal.is_negative = false;
    }
    Some(decimal)
}
```

Wait, but I moved normalization to the end. But the BigUint's digits might have leading zeros (e.g., "007" → [0,0,7] big-endian → reverse → [7,0,0] little-endian). The normalize function handles leading zeros. Good.

But hold on, there's a subtle issue with the leading-zero removal in normalize and the scale. Let me re-examine.

For "0.1": digit_chars = [0, 1] (big-endian), scale = 1. Reverse → digits = [1, 0] little-endian. So magnitude = [1, 0], scale 1. Value = ? Little-endian [1,0] means 0×10 + 1 = 1. So magnitude value is 1, scale 1. Value = 1 × 10^(-1) = 0.1. Good.

Normalize: leading zeros: last digit is 0, pop → [1]. Trailing zeros: first is 1, stop. Not empty. Result ([1], 1). Value 0.1. 

For "123.456": digit_chars = [1,2,3,4,5,6], scale 3. Reverse → [6,5,4,3,2,1]. Magnitude = 123456, scale 3. Value = 123456 × 10^-3 = 123.456. Good.

For "100": digit_chars = [1,0,0], scale 0. Reverse → [0,0,1]. Magnitude = 100, scale 0. Good.

For "0.30": digit_chars = [0,3,0], scale 2. Reverse → [0,3,0]. Magnitude = little-endian [0,3,0] = 0×1 + 3×10 + 0×100 = 30. Scale 2. Value = 30 × 10^-2 = 0.3. Normalize: leading zeros: last is 0, pop → [0,3]. last is 3, stop. Trailing: first is 0, scale 2 > 0 → remove(0) → [3], scale 1. first is 3, stop. Not empty. Result ([3], 1). Value = 3 × 10^-1 = 0.3. 

Now, let me double check the add function's subtraction requires self >= other (in magnitude). In my add, when signs differ, I compute a.sub(&b) where a >= b (I check cmp first). And b.sub(&a) where b >= a. So sub always has self >= other. Good.

But wait, in sub function (Decimal sub), I negate other's sign and add. Let me check: a - b. If a = 0.5, b = 0.3. negated b = -0.3. a + (-0.3): signs differ (a positive, negated negative). |a| = 0.5 > |b| = 0.3. So result magnitude = a.sub(b) = 0.5 - 0.3 = 0.2, sign positive. Value 0.2. Good.

Let me verify 0.5 - 0.3 in detail. a = 0.5: magnitude [5], scale 1. b = 0.3: magnitude [3], scale 1. negated b: is_negative true, magnitude [3], scale 1. add: signs differ. scale = max(1,1) = 1. a_scaled = [5], b_scaled = [3]. cmp [5] vs [3]: len equal, i=0, 5 vs 3 → Greater. So result = a.sub(b) = [5].sub([3]). 

sub: i=0: a=5, b=3, diff=2, borrow 0. result [2]. Remove leading zeros: none. So [2]. scale 1. is_negative = self.is_negative = false. normalize: ([2], 1). Value 0.2. 

Now 0.1 + 0.2 should equal 0.3 (the famous case). a = 0.1: magnitude [1], scale 1. b = 0.2: magnitude [2], scale 1. add: same sign. scale = 1. a_scaled [1], b_scaled [2]. add: i=0: 1+2+0=3, result [3]. carry 0. So [3]. scale 1. Value 0.3. And 0.3 parsed is ([3], 1). Equal! 

Now let me also verify multiplication. 0.1 × 0.2 = 0.02. a = [1] scale 1, b = [2] scale 1. mul: magnitude [1].mul([2]) = [2] (i=0: cur = 0 + 1*2 + 0 = 2, result[0]=2, carry 0). scale = 1+1 = 2. is_negative false. Value = 2 × 10^-2 = 0.02. normalize: leading zeros last is 2, stop. trailing: first 2, stop. ([2], 2). 

Now let me also handle the PartialEq, PartialOrd, Eq, Ord, Add, Sub, Mul, Display (maybe), and FromStr.

Let me also add a Display impl for debugging/testing, though not strictly required. The tests might check equality via ==. Let me add Display too for good measure, but it's optional. Actually, let me focus on required traits.

Let me also implement FromStr and From<i32> or From<i64>? The tests use try_from(&str). Let me implement try_from as specified.

Let me also make sure I implement the traits properly.

```rust
use std::cmp::Ordering;
use std::fmt;

pub struct Decimal {
    magnitude: BigUint,
    scale: u32,
    is_negative: bool,
}

struct BigUint {
    digits: Vec<u8>, // little-endian, base 10, no leading zeros (value 0 = empty)
}
```

Wait, I realize I should double check: in normalize, after removing leading zeros, the value could be like [0] (single zero). Then trailing zero removal: first() == Some(&0) and scale > 0. If scale > 0, remove. But if the value is [0] and scale is 0, we keep [0]. Then the "all zeros" check catches it and clears. Good.

But actually, let me reconsider the case where magnitude is [0] and scale is 0: that's value 0. The all-zeros check: [0] all zeros → clear → [] scale 0. Good.

Now, one concern: in `sub`, I assume self >= other. Let me make sure the result is correct when they're equal: [5].sub([5]) = [0] → remove leading zeros → [] (empty). Good, represents zero.

Let me also reconsider `add` when result might have issues. Should be fine.

Now, let me reconsider the `scaled_magnitude` for alignment. If self.scale < other.scale, I prepend zeros. Let me verify: a = 1.25 (magnitude [5,2,1] little-endian = 125, scale 2), b = 0.3 (magnitude [3], scale 1). a + b: same sign, scale = max(2,1) = 2. a_scaled = [5,2,1] (scale 2 already). b_scaled: b.scale 1 < 2, diff = 1, prepend 1 zero → [0,3] little-endian = 30. So b_scaled = 30, scale 2. add: [5,2,1].add([0,3]): 
i=0: 5+0=5, result [5]
i=1: 2+3=5, result [5,5]
i=2: 1+0=1, result [5,5,1]
carry 0. So [5,5,1] = 125, scale 2. Value 1.25. Wait, 1.25 + 0.3 = 1.55. Let me recompute. 1.25 + 0.3 = 1.55. But I got 125 scale 2 = 1.25. That's wrong!

Let me recheck. b = 0.3, magnitude [3] scale 1. b_scaled to scale 2: I prepend zeros to make it scale 2. But prepending zeros to the least significant end means multiplying by 10. So b_scaled magnitude = 30, scale 2. Value = 30 × 10^-2 = 0.3. Correct. b_scaled = [0, 3] little-endian = 30. 

a = 1.25, magnitude [5,2,1] = 125, scale 2. a_scaled = [5,2,1] = 125, scale 2. Value 1.25. Correct.

add: 125 + 30 = 155. Let me redo the addition.
[5,2,1] + [0,3]:
i=0: a=5, b=0, sum=5, result [5], carry 0.
i=1: a=2, b=3, sum=5, result [5,5], carry 0.
i=2: a=1, b=0 (b out of range), sum=1, result [5,5,1], carry 0.
So result [5,5,1] = 155, scale 2. Value = 155 × 10^-2 = 1.55. 

I made an arithmetic error before (I said 125 but it's 155). [5,5,1] little-endian = 1×100 + 5×10 + 5 = 155. Yes! 1.55. Correct. Phew.

OK so the addition is correct. My earlier "125" was a mental slip.

Now let me also verify comparison across scales. a = 0.3 ([3], scale 1), b = 0.30 ([3], scale 1 after normalize). Equal. Good.

a = 0.3 ([3], scale 1), b = 0.25 ([5,2] = 25, scale 2). Compare: signs same. scale = max(1,2) = 2. a_scaled: a.scale 1 < 2, diff 1, prepend zero → [0,3] = 30. b_scaled = [5,2] = 25. cmp [0,3] vs [5,2]: len equal (2). i=1: 3 vs 2 → Greater. So a > b. 0.3 > 0.25. Correct.

Now let me write the full code.

Let me also think about whether I need `Eq` and `Ord`. The task says implement PartialEq, PartialOrd, Add, Sub, Mul at minimum, and optionally Eq and Ord. Let me implement all for completeness.

For Ord, I use partial_cmp and expect Some. Let me implement:
```rust
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}
impl Eq for Decimal {}
```

Now, let me also consider: should I implement Display? Not required by tests probably, but nice. Let me add a simple one. Actually, let me add it for completeness but keep it simple. Hmm, formatting a decimal from magnitude and scale requires care. Let me add it.

Actually, let me not over-engineer. The tests check ==, <, >, +, -, *. Let me implement those plus Display for debugging. Let me add Display.

For Display: value = sign × magnitude × 10^(-scale). 
- If scale == 0: just print magnitude digits (big-endian) with sign.
- If scale > 0: print integer part (magnitude digits beyond scale) and fractional part (last scale digits).

Let me convert magnitude (little-endian) to big-endian string.

```rust
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_negative && !(self.magnitude.digits.is_empty()) {
            write!(f, "-")?;
        }
        let be: Vec<u8> = self.magnitude.digits.iter().rev().cloned().collect(); // big-endian
        if be.is_empty() {
            write!(f, "0")?;
        } else if self.scale == 0 {
            for d in &be { write!(f, "{}", d)?; }
        } else {
            let n = be.len();
            if n <= self.scale as usize {
                // integer part is 0
                write!(f, "0.")?;
                for _ in 0..(self.scale as usize - n) { write!(f, "0")?; }
                for d in &be { write!(f, "{}", d)?; }
            } else {
                let int_part = &be[0..n - self.scale as usize];
                let frac_part = &be[n - self.scale as usize..];
                for d in int_part { write!(f, "{}", d)?; }
                write!(f, ".")?;
                for d in frac_part { write!(f, "{}", d)?; }
            }
        }
        Ok(())
    }
}
```

This should work for display. But there might be edge cases. Let me not worry too much; Display isn't tested.

Hmm wait, actually there's a subtle issue with the sign of zero in Display. If is_negative is false (which it always is for zero after normalization),

Time is up. Stop thinking and write the final answer now.