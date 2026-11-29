Let me implement an arbitrary-precision Decimal class in Rust.

The key challenge is representing arbitrary-precision decimals exactly. I'll use a representation based on a big integer coefficient and a scale (number of decimal places).

Let me think about the design:

A decimal number can be represented as `coefficient × 10^(-scale)` where:
- `coefficient` is a signed big integer
- `scale` is a non-negative integer (number of digits after the decimal point)

For the big integer, I need to implement arbitrary-precision integer arithmetic. This is the tricky part. Let me implement a simple big integer using a `Vec<u8>` or `Vec<u32>` in base 10 or base 1000000000.

Actually, let me think about what operations I need:
- Parsing from string
- Addition
- Subtraction
- Multiplication
- Comparison

For addition/subtraction, I need to align the scales (make them equal), then add/subtract the coefficients.

For multiplication, I multiply the coefficients and add the scales.

For comparison, I need to align scales and compare coefficients.

Let me implement a big integer type internally. I'll use a signed big integer.

Let me think about the representation. I'll use a `Vec<u32>` for magnitude in some base, plus a sign.

Actually, let me use base 10^9 representation for efficiency and simplicity.

Let me design a `BigInt` helper:

```rust
struct BigInt {
    sign: bool, // true if positive/zero, false if negative
    digits: Vec<u32>, // base 10^9, little-endian, no leading zeros
}
```

Hmm, this is getting complex. Let me think about whether I can avoid implementing full arbitrary-precision integer arithmetic.

Alternative approach: Use `Vec<i8>` or `Vec<u8>` to store digits directly, and implement addition, subtraction, multiplication on digit arrays. This might be simpler to reason about.

Actually, let me just implement a BigInt using base 10^9 with Vec<u32>. Let me be careful.

Let me define:

```rust
const BASE: u32 = 1_000_000_000;
```

A BigInt stores:
- `is_negative: bool`
- `digits: Vec<u32>` where `digits[0]` is the least significant limb, each limb is in `[0, BASE)`.

Operations needed:
- from string (parse digits)
- add (with sign handling)
- sub
- mul
- compare
- normalize (remove leading zeros)
- to_string maybe

Let me write this carefully.

Actually, for the Decimal, let me store:
- `coeff: BigInt` (the significand, can be negative)
- `scale: usize` (number of decimal digits after the decimal point)

Wait, but I want to be able to compare and add. Let me think about normalization.

For addition, I align scales to the max, then add coefficients.
For comparison, align scales, compare coefficients.
For multiplication, multiply coefficients, add scales.

Let me implement BigInt.

Let me write the BigInt:

```rust
const BASE: u64 = 1_000_000_000;

struct BigInt {
    neg: bool,
    limbs: Vec<u32>, // base BASE^... wait, u32 can't hold 10^9 * 10^9
}
```

Hmm, for multiplication, I need to multiply two limbs and add carry, which can exceed u32. 10^9 * 10^9 = 10^18, which fits in u64 (max ~1.8*10^19). So I should use u64 for limbs? But then multiplication of limbs would overflow u64.

Let me use base 10^9 with u32 limbs, and use u64 for intermediate products.

limb * limb = up to (10^9-1)^2 ≈ 10^18, plus carry up to 10^9, fits in u64. Good.

So:
```rust
const BASE: u32 = 1_000_000_000;

struct BigInt {
    neg: bool,
    limbs: Vec<u32>,
}
```

Let me implement:

```rust
impl BigInt {
    fn new(neg: bool, limbs: Vec<u32>) -> Self {
        let mut b = BigInt { neg, limbs };
        b.normalize();
        b
    }
    
    fn normalize(&mut self) {
        while self.limbs.len() > 1 && *self.limbs.last().unwrap() == 0 {
            self.limbs.pop();
        }
        if self.limbs.len() == 1 && self.limbs[0] == 0 {
            self.neg = false;
        }
    }
    
    fn is_zero(&self) -> bool {
        self.limbs.len() == 1 && self.limbs[0] == 0
    }
    
    fn from_u64(v: u64) -> Self {
        let mut limbs = Vec::new();
        let mut rem = v;
        while rem > 0 {
            limbs.push((rem % (BASE as u64)) as u32);
            rem /= BASE as u64;
        }
        if limbs.is_empty() {
            limbs.push(0);
        }
        BigInt { neg: false, limbs }
    }
    
    fn from_decimal_str(...) -> ...
}
```

Hmm, actually for the Decimal, I'm storing the coefficient as a BigInt. Let me think about how to build the coefficient from the string.

Let me parse the decimal string:
- Optional sign
- Integer part
- Optional decimal point and fractional part

Example: "-123.456" -> sign = negative, integer part = "123", fractional = "456", scale = 3, coefficient = 123456, neg = true.

Example: "0.00" -> coefficient = 0, scale = 2.

Example: "100" -> coefficient = 100, scale = 0.

Example: ".5" -> integer part = "" (0), fractional = "5", scale = 1, coefficient = 5.

Example: "5." -> integer part = "5", fractional = "", scale = 0, coefficient = 5.

Let me write the parsing.

Now for BigInt, I need to construct it from a decimal digit string (the combined integer+fractional digits with scale). Actually, I can construct the BigInt by parsing the full digit string (integer part + fractional part concatenated) into base 10^9.

Let me write `from_decimal_digits(digits: &str, neg: bool)`:
- Remove leading zeros? Keep at least one digit.
- Parse in base 10^9.

Actually, let me parse the digits from the most significant. Let me process in chunks.

Let me write a helper to convert a string of decimal digits (possibly with leading zeros) to BigInt:

```rust
fn from_decimal_digits(digits: &str, neg: bool) -> BigInt {
    // trim leading zeros but keep at least one
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() {
        return BigInt { neg: false, limbs: vec![0] };
    }
    let mut limbs = Vec::new();
    // process from least significant
    let bytes: Vec<u32> = trimmed.chars().map(|c| c as u32).collect();
    // We'll accumulate: result = result * 10 + digit, from most significant
    // But that's O(n^2). For large numbers, better to chunk.
    // Let's do chunking from the right.
    let n = trimmed.len();
    let mut i = n;
    while i > 0 {
        let start = i.saturating_sub(9).max(0);
        let chunk = &trimmed[start..i];
        let val: u32 = chunk.parse().unwrap();
        limbs.push(val);
        i = start;
    }
    // limbs is little-endian already since we started from the right
    BigInt { neg, limbs }
}
```

Wait, this processes from the right, pushing chunks, so limbs[0] is least significant. Good. But there's a subtlety with leading zeros in chunks. E.g., "000000001" -> chunk "000000001" = 1. That's fine. But if chunk is "00000000" that would be 0 and we'd push a 0 limb. But since we trimmed leading zeros from the whole string, the most significant chunk won't be all zeros. But intermediate chunks could be like "000000012"? No wait, chunks are 9 digits from the right. E.g., digits = "1234567890123". From right: "90123" (wait, 5 digits), then "234567890", then "12". Let me recompute: n = 13. i=13, start = 13-9 = 4, chunk = trimmed[4..13] = 9 chars. i=4, start=0, chunk = trimmed[0..4] = 4 chars. OK.

But what about a chunk that's all zeros in the middle? E.g., "10000000000000" (1 followed by 13 zeros). n=14. i=14, start=5, chunk = trimmed[5..14] = "000000000" = 0. So limbs.push(0). Then i=5, start=0, chunk = trimmed[0..5] = "10000". So limbs = [0, 10000]. That represents 10000 * 10^9 + 0 = 10^13. Correct! And normalize will keep the 0 limb? No—limbs = [0, 10000], last is 10000 != 0, so it stays. Good.

But wait, what if the leading chunk is fine but a middle chunk is 0? That's fine, it just adds a zero limb in the middle which is correct representation.

Hmm, but actually there's still the issue: after the loop, could there be trailing zero limbs (most significant)? Only if the last chunk pushed is zero. The last chunk is the most significant, which after trimming leading zeros is non-zero (unless the whole thing was zeros, handled separately). So normalize won't remove it. Good. But to be safe, I'll call normalize anyway.

Now BigInt arithmetic:

Comparison:
```rust
fn cmp(&self, other: &BigInt) -> Ordering {
    if self.is_zero() && other.is_zero() {
        return Ordering::Equal;
    }
    let self_abs = self.magnitude();
    let other_abs = other.magnitude();
    match self_abs.cmp(&other_abs) {
        Ordering::Equal => {
            if self.neg == other.neg { Ordering::Equal }
            else if self.neg { Ordering::Less }
            else { Ordering::Greater }
        }
        Ordering::Less => {
            if self.neg { Ordering::Greater } else { Ordering::Less }
        }
        Ordering::Greater => {
            if self.neg { Ordering::Less } else { Ordering::Greater }
        }
    }
}
```

where magnitude is the limbs compared as big-endian numbers.

Let me implement magnitude comparison:
```rust
fn cmp_abs(&self, other: &BigInt) -> Ordering {
    // compare limbs as numbers, most significant last
    if self.limbs.len() != other.limbs.len() {
        return self.limbs.len().cmp(&other.limbs.len());
    }
    let mut i = self.limbs.len();
    while i > 0 {
        i -= 1;
        if self.limbs[i] != other.limbs[i] {
            return self.limbs[i].cmp(&other.limbs[i]);
        }
    }
    Ordering::Equal
}
```

Addition and subtraction: I'll implement signed addition where I handle signs.

Let me implement:
- `add_signed(self, other)`: adds two BigInts with signs.
- If signs same: add magnitudes, keep sign.
- If signs differ: subtract smaller magnitude from larger, sign of larger.

Let me implement magnitude add and sub:

```rust
fn add_abs(&self, other: &BigInt) -> BigInt {
    let mut result = Vec::new();
    let mut carry = 0u32;
    let n = self.limbs.len().max(other.limbs.len());
    for i in 0..n {
        let a = *self.limbs.get(i).unwrap_or(&0);
        let b = *other.limbs.get(i).unwrap_or(&0);
        let sum = a as u64 + b as u64 + carry as u64;
        result.push((sum % (BASE as u64)) as u32);
        carry = (sum / (BASE as u64)) as u32;
    }
    if carry > 0 {
        result.push(carry);
    }
    BigInt { neg: false, limbs: result }
}

fn sub_abs(&self, other: &BigInt) -> BigInt {
    // self >= other in magnitude assumed
    let mut result = Vec::new();
    let mut borrow = 0i32;
    let n = self.limbs.len();
    for i in 0..n {
        let a = self.limbs[i] as i32;
        let b = *other.limbs.get(i).unwrap_or(&0) as i32;
        let mut diff = a - b - borrow;
        if diff < 0 {
            diff += BASE as i32;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u32);
    }
    BigInt { neg: false, limbs: result }
}
```

Now signed add:
```rust
fn add_signed(&self, other: &BigInt) -> BigInt {
    if self.is_zero() {
        return other.clone();
    }
    if other.is_zero() {
        return self.clone();
    }
    match self.cmp_abs(other) {
        Ordering::Equal => BigInt::zero(), // opposite signs cancel
        Ordering::Greater => {
            let diff = self.sub_abs(other);
            BigInt { neg: self.neg, limbs: diff.limbs }
        }
        Ordering::Less => {
            let diff = other.sub_abs(self);
            BigInt { neg: other.neg, limbs: diff.limbs }
        }
    }
}
```

Wait, if cmp_abs is Equal but both have same sign, they should add, not cancel. Let me handle:

```rust
fn add_signed(&self, other: &BigInt) -> BigInt {
    if self.is_zero() {
        return other.clone();
    }
    if other.is_zero() {
        return self.clone();
    }
    if self.neg == other.neg {
        // same sign, add magnitudes
        let sum = self.add_abs(other);
        BigInt { neg: self.neg, limbs: sum.limbs }
    } else {
        // different signs
        match self.cmp_abs(other) {
            Ordering::Equal => BigInt::zero(),
            Ordering::Greater => {
                let diff = self.sub_abs(other);
                BigInt { neg: self.neg, limbs: diff.limbs }
            }
            Ordering::Less => {
                let diff = other.sub_abs(self);
                BigInt { neg: other.neg, limbs: diff.limbs }
            }
        }
    }
}
```

Subtraction: `self - other` = `self + (-other)`. So flip other's sign and add. But careful with zero sign. Let me implement:
```rust
fn sub_signed(&self, other: &BigInt) -> BigInt {
    let neg_other = BigInt { neg: !other.neg, limbs: other.limbs.clone() };
    self.add_signed(&neg_other)
}
```

Hmm, but flipping sign of zero is fine (still zero).

Multiplication:
```rust
fn mul(&self, other: &BigInt) -> BigInt {
    let mut result = vec![0u32; self.limbs.len() + other.limbs.len()];
    for i in 0..self.limbs.len() {
        let mut carry = 0u32;
        for j in 0..other.limbs.len() {
            let prod = self.limbs[i] as u64 * other.limbs[j] as u64 + result[i+j] as u64 + carry as u64;
            result[i+j] = (prod % (BASE as u64)) as u32;
            carry = (prod / (BASE as u64)) as u32;
        }
        // carry may need to propagate further
        let mut k = i + other.limbs.len();
        while carry > 0 {
            let prod = result[k] as u64 + carry as u64;
            result[k] = (prod % (BASE as u64)) as u32;
            carry = (prod / (BASE as u64)) as u32;
            k += 1;
        }
    }
    let neg = self.neg != other.neg;
    BigInt { neg, limbs: result }
}
```

Wait, the result vector size is self.limbs.len() + other.limbs.len(). During the inner carry propagation, k could go up to i + other.limbs.len(), and we might write result[k] where k could equal the length. Let me check: max i = self.limbs.len()-1, max j = other.limbs.len()-1. The final carry after inner loop is added at position i + other.limbs.len(). Since result has length self.limbs.len() + other.limbs.len(), the index i + other.limbs.len() with i up to self.limbs.len()-1 gives max index self.limbs.len()-1 + other.limbs.len() = length - 1. OK that's valid. And the while loop starting at k = i + other.limbs.len() writes result[k], and k increments. If carry still > 0 after writing at length-1... can that happen? The max value of the product is (BASE-1)^2 * (number of limbs)... Actually the result fits in self.limbs.len() + other.limbs.len() limbs, so the final result[k] for k = length-1 won't produce carry beyond. Let me think: the total product is less than BASE^(self.len + other.len), so it fits in self.len + other.len limbs, indices 0..length-1. So the while loop won't exceed. But to be safe, I should ensure the loop doesn't write out of bounds. Since we proved it fits, k stays < length. Actually wait, let me reconsider. After processing i, the partial result occupies up to index i + other.len. The carry propagation writes at k = i+other.len which is < length as long as i < self.len. Since i < self.len (from outer loop), k = i + other.len < self.len + other.len = length. And subsequent k increments: k+1, etc. Could k reach length? The value at position k after adding carry: result[k] + carry. If this overflows BASE, carry propagates. But the total is bounded, so it terminates within length. Let me just trust it but add a guard or resize. Actually, let me be careful and just make sure. Let me use a safer approach:

Actually, the standard schoolbook multiplication: result has at most m+n limbs. Let me just ensure result is sized m+n and the while loop condition k < result.len(). If carry somehow remains, that's a bug, but it shouldn't. Let me add `while carry > 0 && k < result.len()`. But if carry remains and k reaches len, we'd lose it. Let me instead resize result as needed. Hmm.

Let me reconsider. Actually the cleanest: since product of two numbers with m and n limbs has at most m+n limbs, and result is pre-sized m+n, the propagation will fit exactly. Let me verify with the bound: The product P < BASE^m * BASE^n = BASE^(m+n). So P has at most m+n limbs (indices 0 to m+n-1). During computation, we build P exactly, so all fits. The while loop writes to positions up to m+n-1. Let me double check the max position written: In iteration i, after inner loop, carry is at most... the inner loop processes positions i to i+other.len-1, and the final carry goes to position i+other.len. Max i+other.len = (m-1) + n = m+n-1. Good, within bounds. And the while loop continues from there, but since total fits, it stops before exceeding m+n-1. 

Actually, let me reconsider whether the while loop could write beyond. Suppose at position m+n-1 we add carry and it produces another carry. Then we'd write to position m+n which is out of bounds. But that can't happen because P < BASE^(m+n) means the digit at position m+n-1 is < BASE after all additions, no carry out. Since we compute P exactly, this holds. So we're safe. But for defensive coding, I could resize. Let me just trust the math but I'll write it carefully.

Hmm, actually let me reconsider. Let me just make result a bit more robust by resizing if needed. Actually, let me keep it simple and trust the math.

Now the Decimal type:

```rust
pub struct Decimal {
    coeff: BigInt,
    scale: usize,
}
```

For addition: align scales.
```rust
fn add(&self, other: &Decimal) -> Decimal {
    if self.scale == other.scale {
        Decimal { coeff: self.coeff.add_signed(&other.coeff), scale: self.scale }
    } else if self.scale > other.scale {
        // make other's coeff larger by scale difference
        let factor = BigInt::from_u64(BASE_pow(...)); // 10^(self.scale - other.scale)
        ...
    } else {
        ...
    }
}
```

Hmm, I need to multiply a coefficient by 10^k to align scales. Let me implement `mul_by_pow10(k)` on BigInt, or just use from_u64 for the power and multiply.

Actually, multiplying by 10^k: I can construct BigInt from 10^k and multiply. But 10^k could be large. Let me implement a `pow10` function or a `mul_pow10` on BigInt.

Let me implement `mul_by_pow10(&self, k: usize)`:
```rust
fn mul_by_pow10(&self, k: usize) -> BigInt {
    if k == 0 {
        return self.clone();
    }
    // multiply limbs by 10^k
    let mut result = vec![0u32; self.limbs.len()];
    let mut carry = 0u32;
    // We need to multiply by 10^k. Do it in steps or directly.
    // Directly multiply by 10^k is hard since 10^k may exceed u32.
    // Let's do k sequential multiplications by 10.
    let mut cur = self.clone();
    for _ in 0..k {
        cur = cur.mul_by_10();
    }
    cur
}
```

That's O(k * n). For typical decimal scales this is fine. But scales could be large. Let me implement mul_by_10:
```rust
fn mul_by_10(&self) -> BigInt {
    let mut result = Vec::with_capacity(self.limbs.len() + 1);
    let mut carry = 0u32;
    for &limb in &self.limbs {
        let prod = limb as u64 * 10 + carry as u64;
        result.push((prod % (BASE as u64)) as u32);
        carry = (prod / (BASE as u64)) as u32;
    }
    if carry > 0 {
        result.push(carry);
    }
    BigInt { neg: self.neg, limbs: result }
}
```

That's cleaner. O(k) multiplications each O(n). Fine for reasonable inputs.

Actually, for aligning scales, the difference is usually small. Let me just use mul_by_pow10 via repeated mul_by_10.

Now for comparison of Decimals:
```rust
fn cmp(&self, other: &Decimal) -> Ordering {
    if self.scale == other.scale {
        self.coeff.cmp(&other.coeff)
    } else if self.scale > other.scale {
        // scale up other's coeff
        let other_scaled = other.coeff.mul_by_pow10(self.scale - other.scale);
        self.coeff.cmp(&other_scaled)
    } else {
        let self_scaled = self.coeff.mul_by_pow10(other.scale - self.scale);
        self_scaled.cmp(&other.coeff)
    }
}
```

Now let me implement the traits.

PartialEq:
```rust
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
```

Eq:
```rust
impl Eq for Decimal {}
```

PartialOrd:
```rust
impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
```

Ord:
```rust
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        Decimal::cmp(self, other)
    }
}
```

Wait, I have a method `cmp` on Decimal and also the trait method. Let

Time is up. Stop thinking and write the final answer now.