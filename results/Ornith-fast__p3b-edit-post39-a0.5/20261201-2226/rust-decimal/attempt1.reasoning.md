The user wants me to implement an arbitrary-precision `Decimal` class in Rust. Let me think about the design.

The key requirements:
1. Implement `Decimal` type
2. Support `try_from(input: &str)` to create a Decimal from a string
3. Implement `PartialEq`, `PartialOrd`, `Add`, `Sub`, `Mul` (and optionally `Eq`, `Ord`)
4. Support `==`, `<`, `>`, `+`, `-`, `*` operators
5. Don't use the `bigdecimal` crate

Let me think about how to represent a Decimal.

A common approach is to store the number as a sign, a big integer (or a vector of digits), and a scale (number of digits after the decimal point).

Let me think about the representation:
- `sign: bool` (or a sign indicator)
- `digits: Vec<u8>` or a big integer representation
- `scale: usize` (number of digits after the decimal point)

Actually, let me think more carefully. To handle arbitrary precision, I need a big integer type. I could implement my own, or use `Vec<u32>` for limbs.

Let me design a clean approach.

I'll represent a Decimal as:
- `sign: i8` (1 or -1)
- `mantissa`: a big integer (as a Vec of limbs)
- `scale`: the number of digits after the decimal point

Actually, let me think about this differently. The simplest robust approach is to store the decimal as a scaled integer.

For example, `123.456` = `123456` with scale `3`.
`-0.001` = `-1` with scale `3`.
`100` = `100` with scale `0`.

To add two decimals with different scales, I need to align them. `1.23` (scale 2, mantissa 123) + `4.5` (scale 1, mantissa 45). To add, I need the same scale. So I convert `4.5` to `45` with scale 2, then add `123 + 45 = 168` with scale 2 = `1.68`.

For multiplication, `1.23 * 4.5`: mantissa `123 * 45 = 5535`, scale `2 + 1 = 3` = `5.535`.

So I need a big integer type that supports:
- Multiplication
- Addition
- Comparison
- Sign handling

Let me implement a big integer using `Vec<u32>` in little-endian order (limb[0] is least significant).

Actually, let me think about whether I can avoid a full big integer and just use `Vec<u8>` for the digits. Hmm, but multiplication of big numbers is easier with limbs.

Let me implement a `BigInt`-like structure. Actually, let me just implement the operations on the digits directly.

Let me think about the cleanest design.

I'll create a private helper structure for a non-negative big integer:

```rust
struct BigUint {
    // little-endian limbs, base 10^9 or base 2^32
    limbs: Vec<u32>,
}
```

Actually, to keep it simple and correct, let me use base 10 digits stored in a Vec, or use base 10^9.

Hmm, let me think about correctness vs. simplicity. Since this is an exercise, correctness matters most. Let me use a representation that's easy to reason about.

Option 1: Store as a Vec of decimal digits plus a scale.

Let me think. Actually, I think the cleanest is:

`Decimal` stores:
- `sign: bool` (false = positive, true = negative)
- `digits: Vec<u8>` - the significant digits (most significant first), no leading zeros, empty means zero
- `scale: usize` - number of digits after the decimal point

Wait, but then to add I need to align scales and add digit-by-digit. Let me think about whether to store as big integer limbs or as decimal digits.

Let me go with the big integer approach but implement it carefully.

Actually, I realize the cleanest approach might be to store the number as a sign, a big integer in base 10^9 (limbs), and a scale. Let me implement BigUint operations.

Let me define:

```rust
struct BigUint {
    limbs: Vec<u32>, // little-endian, base 10^9
}
```

Wait, base 10^9 makes decimal parsing/conversion awkward but arithmetic clean. Let me use base 2^32 or base 10^9.

Hmm, let me reconsider. Actually, let me use a base that makes decimal conversion easy. But multiplication produces carries...

Let me just use base 10^9 for limbs. Actually for multiplication, if limbs are base B = 10^9, then product of two limbs is up to (B-1)^2 ≈ 10^18 which fits in u64. And we add up to a few of them. So u64 is enough for intermediate. Good.

Let me implement:

```rust
const BASE: u64 = 1_000_000_000; // 10^9

struct BigUint {
    limbs: Vec<u32>, // little-endian, each limb in [0, BASE)
}

impl BigUint {
    fn new() -> Self { BigUint { limbs: vec![] } }
    
    fn is_zero(&self) -> bool { self.limbs.iter().all(|&l| l == 0) }
    
    fn trim(&mut self) {
        while matches!(self.limbs.last(), Some(&l) if l == 0) {
            self.limbs.pop();
        }
    }
    
    fn from_u64(v: u64) -> Self { ... }
    fn from_decimal_str(s: &str) -> Option<Self> { ... } // parse a non-negative integer string
    
    fn add(&self, other: &BigUint) -> BigUint { ... }
    fn mul(&self, other: &BigUint) -> BigUint { ... }
    fn compare(&self, other: &BigUint) -> Ordering { ... }
}
```

This is getting complex. Let me think about whether there's a simpler representation.

Alternative: store the number as a scaled integer where I keep the integer as a `Vec<u8>` of decimal digits (most significant first), plus sign and scale. Then:
- Addition with aligned scales: standard grade-school addition
- Multiplication: standard grade-school multiplication
- Comparison: align scales, then compare digit sequences

This avoids needing a separate big integer type. But multiplication is O(n^2) with digit-by-digit, which is fine for an exercise.

Actually, let me reconsider. The scale alignment for addition requires padding. Let me think.

Let me represent each Decimal as:
- `sign: i8` (+1 or -1), but actually store as bool
- `digits: Vec<u8>` (most significant first), representing the significant digits with no leading zeros
- `scale: usize`

The value is `sign * (digits interpreted as integer) * 10^(-scale)`.

For example:
- "123.456" → digits = [1,2,3,4,5,6], scale = 3, sign = +1. Value = 123456 * 10^-3 = 123.456. ✓
- "0.001" → digits = [1], scale = 3, sign = +1. Value = 1 * 10^-3 = 0.001. ✓
- "100" → digits = [1,0,0], scale = 0, sign = +1. Value = 100. ✓
- "0" → digits = [], scale = 0, sign = +1 (zero is positive). Value = 0.

For zero, I'll store digits = [] (empty) and scale = 0, sign = +1.

Now operations:

**Parsing**: Parse the string into sign, integer part digits, fractional part digits, and scale.

**Addition/Subtraction**: To add/subtract, align scales. The result scale is the max of the two scales. Then scale up the smaller-scale numbers (append zeros to digits) and add/subtract the integer mantissas.

Wait, but if I append zeros to digits, that changes the digit representation. Let me think. If a = 1.23 (digits [1,2,3], scale 2) and b = 4.5 (digits [4,5], scale 1), to add I need same scale. Max scale = 2. So b becomes digits [4,5,0], scale 2. Then add mantissas: 123 + 450 = 573, scale 2 → 5.73. ✓

So I need to add trailing zeros (in terms of the integer mantissa) to align. That's easy: append zeros to the digits vector.

But wait, the digits are most-significant-first. Appending zeros to the end (least significant side) is correct for increasing precision. E.g., [4,5] with scale 1 = 4.5. [4,5,0] with scale 2 = 4.50 = 4.5. ✓

**Multiplication**: Multiply the mantissas (grade-school), scale = sum of scales.

**Comparison**: Align scales (pad the smaller-scale one with trailing zeros), then compare digit sequences as integers (compare length first after removing leading zeros, then digit by digit).

OK here's the thing about addition: when I align scales by padding, I need to actually do the arithmetic on the padded digit vectors. Let me implement add_sub on digit vectors.

Let me think about the cleanest way to handle this. I think implementing a small big-integer abstraction on `Vec<u8>` (big-endian digits) is cleanest. Let me do that.

Actually, let me reconsider using base 10^9 limbs. The issue is conversion to/from decimal strings. For parsing, I'd build up the number. For output... wait, do I need output? The tests probably use `assert_eq!` with other Decimals, or maybe format. Let me check what operations are needed.

The task says implement `==`, `<`, `>`, `+`, `-`, `*`. Tests likely:
- Create decimals from strings
- Compare them
- Add/sub/mul them
- Check equality of results

For equality checks, they'll create a Decimal from the expected result string and compare. So I don't strictly need a Display/format implementation. But it might be nice. Let me focus on the required operations.

Actually, let me reconsider. Let me look at typical exercism Decimal tests. They usually test:
- Construction from valid strings
- Construction from invalid strings returns None
- Equality
- Ordering
- Addition, subtraction, multiplication
- Some edge cases like negative numbers, zero, many digits

Let me implement a robust version.

I'll go with the representation: sign (bool), digits (Vec<u8> big-endian, no leading zeros, empty for zero), scale (usize).

Let me implement helper operations on the mantissa (Vec<u8> big-endian non-negative integer):

1. `add_mantissas(a, b)` → sum (big-endian digits)
2. `sub_mantissas(a, b)` where a >= b → difference
3. `mul_mantissas(a, b)` → product
4. `compare_mantissas(a, b)` → Ordering

Let me implement these.

For big-endian digit vectors, let me normalize first (remove leading zeros, empty = zero).

**compare_mantissas(a, b)**:
- If both empty → Equal
- Compare lengths: longer non-zero = bigger
- If same length, compare digit by digit from most significant

**add_mantissas(a, b)**:
Standard addition with carry, processing from least significant (end of vec) to most significant.

```
result = []
carry = 0
i = a.len()-1, j = b.len()-1
while i >= 0 or j >= 0 or carry > 0:
    da = a[i] if i >= 0 else 0
    db = b[j] if j >= 0 else 0
    s = da + db + carry
    result.push(s % 10)
    carry = s / 10
    i--, j--
reverse result
```

**sub_mantissas(a, b)** where a >= b:
```
result = []
borrow = 0
i = a.len()-1, j = b.len()-1
while i >= 0:
    da = a[i]
    db = b[j] if j >= 0 else 0
    d = da - db - borrow
    if d < 0: d += 10; borrow = 1 else borrow = 0
    result.push(d)
    i--, j--
reverse result
trim leading zeros
```

**mul_mantissas(a, b)**:
If either is zero → return empty (zero).
Standard: for each digit of b (from least significant), multiply a by that digit plus carry, add to accumulator at the right position.

Let me implement with an accumulator in big-endian or use a temporary.

Actually, let me implement multiplication using a big-endian accumulator approach:

```
if a is zero or b is zero: return zero
result = vec![0; a.len() + b.len()]  // or use Vec<u16 to avoid overflow
for j in range(b.len()-1 down to 0):
    carry = 0
    for i in range(a.len()-1 down to 0):
        prod = result[pos] + a[i]*b[j] + carry
        result[pos] = prod % 10
        carry = prod / 10
        pos--
    // handle remaining carry
    ...
```

Hmm, this needs care. Let me use a Vec<u32> accumulator indexed properly.

Actually, let me index result as big-endian with result[0] = most significant. Position for a[i]*b[j]: a[i] is at position (a.len()-1-i) from the right, b[j] is at position (b.len()-1-j) from the right. Sum of positions = (a.len()-1-i) + (b.len()-1-j). Total length is a.len()+b.len(), so index from left = (a.len()+b.len()-1) - [(a.len()-1-i)+(b.len()-1-j)] = i + j. So a[i]*b[j] goes into result[i+j] (big-endian index). 

Let me implement:
```
fn mul_mantissas(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() { return vec![]; }
    let mut acc = vec![0u32; a.len() + b.len()];
    for (ai, &da) in a.iter().enumerate() {
        for (bj, &db) in b.iter().enumerate() {
            // da at big-endian index ai, db at index bj
            // product contributes to acc[ai+bj] and carries to the right
            let mut carry = (da as u32) * (db as u32) + acc[ai+bj];
            // wait, need to add carry from previous
        }
    }
}
```

Hmm, let me be careful. The standard approach:

```
let mut acc = vec![0u32; a.len() + b.len()];
for i in 0..a.len() {
    let mut carry = 0u32;
    for j in 0..b.len() {
        let cur = acc[i+j] + (a[i] as u32)*(b[j] as u32) + carry;
        acc[i+j] = cur % 10;
        carry = cur / 10;
    }
    // carry propagates beyond b, into acc[i + b.len()] etc.
    let mut k = i + b.len();
    while carry > 0 {
        let cur = acc[k] + carry;
        acc[k] = cur % 10;
        carry = cur / 10;
        k += 1;
    }
}
// convert acc to digits, trim leading zeros
let mut result: Vec<u8> = acc.iter().map(|&x| x as u8).collect();
// trim leading zeros
while matches!(result.first(), Some(&0)) { result.remove(0); }
result
```

This works. a[i]*b[j] max is 81, plus acc (max 9) plus carry (max... carry from previous could be up to (9*9+9+carry_prev)/10, bounded). Actually cur max ≈ 9 + 81 + carry. carry from cur/10 where cur ≤ 9+81+carry_prev. Let's bound: if carry_prev ≤ 8, cur ≤ 98, carry ≤ 9. So bounded. u32 is plenty.

OK this is getting long but manageable. Let me now think about the overall Decimal structure and operations.

```rust
pub struct Decimal {
    sign: bool, // false = positive (including zero), true = negative
    digits: Vec<u8>, // big-endian significant digits, no leading zeros, empty = zero
    scale: usize, // number of digits after decimal point
}
```

Wait, I need to think about normalization. After operations, I should normalize: trim leading zeros from digits, and if zero, set scale to 0 and sign to positive.

Also, for comparison and addition, I need to align scales. Let me think about whether to keep canonical form.

Let me define a normalization step:
- Trim leading zeros from `digits`.
- If `digits` is empty (zero), set `scale = 0` and `sign = false`.

But there's subtlety: "1.20" and "1.2" — are they equal? Yes. With my representation, "1.20" → digits [1,2,0], scale 2. "1.2" → digits [1,2], scale 1. These are equal but not identical. For equality comparison I need to account for this.

I think the cleanest is to make addition/comparison align scales rather than requiring canonical form. But normalization for zero is important.

Actually, let me think about whether I should fully normalize. The issue: "1.20" has trailing zeros that represent precision. In exact arithmetic, "1.20" == "1.2". So for equality, I must treat them as equal.

Approach: For equality and comparison, align scales (pad the shorter with trailing zeros) and compare mantissas. This handles trailing zeros naturally.

For addition: align to max scale, then add mantissas. Result: digits of sum, scale = max scale. Then normalize (trim leading zeros, handle zero).

Hmm wait, but after addition, do I want to keep the max scale or reduce? E.g., 1.23 + 4.5 = 5.73. Scales 2 and 1, max 2. Result scale 2, digits [5,7,3]. That's fine. But 1.20 + 4.5: 1.20 → [1,2,0] scale 2, 4.5 → [4,5] scale 1 → padded [4,5,0] scale 2. Sum = [5,7,0] scale 2 = 5.70. Is that equal to 5.7? Yes. Fine.

But wait, if I always keep scale at max, then repeated additions keep growing scale unnecessarily. E.g., 0.1 + 0.2 + 0.3 + ... each adds scale 1, result stays scale 1 (since all scale 1). Actually no growth. But 1.234 + 5.6789 → scale 4, then + 0.123 → align to scale 4, result scale 4. So scale stays at max. That's fine, no unbounded growth. Good.

Actually wait, let me reconsider. If I have 1.5 (scale 1) + 2.25 (scale 2) = 3.75 (scale 2). Then + 0.125 (scale 3) → align 3.75 to scale 3 → [3,7,5,0], + [1,2,5] = [3,8,7,5] scale 3 = 3.750 = 3.75. Fine. Scale grows only when needed.

OK let me also think: should I reduce trailing zeros in results? It's not necessary for correctness but keeps numbers canonical. Let me trim leading zeros always (for comparison correctness) and handle zero specially. Trailing zeros don't hurt.

Actually, for comparison I align scales, so trailing zeros are fine. Let me make sure compare handles different scales.

Let me now think about subtraction and sign handling.

For addition of two decimals a and b:
- If same sign: result sign = that sign, mantissa = add(a.mantissa, b.mantissa) with aligned scales, scale = max scale.
- If different signs: result sign = sign of the larger-magnitude operand, mantissa = |a.mantissa| - |b.mantissa| with aligned scales, scale = max scale. If magnitudes equal, result is zero.

For subtraction a - b: this is a + (-b). So flip b's sign and add.

For multiplication: result sign = XOR of signs, mantissa = mul(a.mantissa, b.mantissa), scale = a.scale + b.scale.

Let me define a helper that, given two decimals, returns aligned mantissas (padded to same scale) and the common scale.

```rust
fn align(&self, other: &Decimal) -> (Vec<u8>, Vec<u8>, usize) {
    let scale = self.scale.max(other.scale);
    let mut a = self.digits.clone();
    let mut b = other.digits.clone();
    while a.len() < scale { a.insert(0, 0); }  // wait, this prepends... 
    ...
}
```

Hmm wait. Padding to increase scale means adding trailing zeros (least significant). digits are big-endian (most significant first). So trailing = end of vec. Let me append: `while a.len() < scale { a.push(0); }`. 

But wait, the number of digits after the decimal point must equal scale. Currently a has (a.len()) digits total, with `self.scale` of them after the decimal. After padding to `scale` total digits, we have `scale` digits after decimal? No.

Let me reconsider. The value is `mantissa_int * 10^(-scale)` where mantissa_int is the integer formed by `digits`. The number of fractional digits is `scale`. The total number of digits is `digits.len()`. For this to be consistent, we need... hmm, actually `digits.len()` can be less than `scale`? No. If digits = [1] and scale = 3, value = 1 * 10^-3 = 0.001. That has 3 fractional digits but only 1 significant digit. So total digits (1) < scale (3). That's fine and normal (leading zeros after decimal).

So the "scale" is independent of digits.len(). Padding: to increase scale from s to s' > s, I multiply mantissa by 10^(s'-s), which means appending (s'-s) zeros to the big-endian digit vector (least significant side). E.g., [1,2] scale 1 (=1.2) padded to scale 2 → [1,2,0] (=1.20). ✓. And [1] scale 1 (=0.1) padded to scale 3 → [1,0,0] (=0.100). ✓.

So padding to larger scale = push zeros. Good.

So align:
```rust
fn scaled_mantissa(&self, target_scale: usize) -> Vec<u8> {
    let mut d = self.digits.clone();
    while d.len() < target_scale {
        d.insert(0, 0); // prepend zeros if digits shorter than scale
    }
    while self.scale < target_scale {
        d.push(0); // append zeros to increase scale
    }
    d
}
```

Hmm, wait. Let me reconsider. If self.scale = 1 and digits = [1,2] (value 1.2), and target_scale = 3: I want [1,2,0,0]? value 1.200 = 1.2. Yes. So I push 2 zeros → [1,2,0,0]. And self.scale (1) < target_scale (3), so push (3-1)=2 zeros. ✓. The first while loop (d.len() < target_scale) is for when digits.len() < target_scale but that's a different scenario.

Let me reconsider: digits.len() vs scale. For [1] scale 3 (value 0.001), digits.len()=1 < scale=3. If I want to scale to target_scale=4: value should be 0.0001 = [1] scale 4. Push one zero → [1,0] scale 4 = 1*10^-4 = 0.0001. ✓. self.scale(3) < 4 so push 1 zero. And the first while: d.len()=1 < 4, so prepend zero → [0,1], then... hmm that would give [0,1] scale 4 = 0.1, wrong!

Wait, I conflated two things. Let me redo.

The issue: digits.len() and scale are independent. Padding to increase scale: push zeros to the end (least significant). That's the ONLY operation needed for alignment (since we only ever increase scale to the max).

Let me reconsider the [1] scale 3 case. digits=[1], scale=3. To align to scale 4: push one zero → digits=[1,0], scale=4. Value = 10 * 10^-4 = 10^-4 = 0.0001. Original value = 1*10^-3 = 0.001. Wait, 0.0001 ≠ 0.001! That's wrong!

Hmm, let me recompute. [1] scale 3 means mantissa_int = 1, value = 1 * 10^-3 = 0.001. If I push a zero → [1,0], mantissa_int = 10, scale = 4, value = 10 * 10^-4 = 10^-3 = 0.001. ✓. Oh I miscalculated. 10 * 10^-4 = 10^(1-4) = 10^-3 = 0.001. Yes! Correct. I made an arithmetic error. Good.

So padding = push zeros (multiply mantissa by 10, increase scale by 1). This preserves value. 

So the first while loop (prepend zeros when d.len() < target_scale) is WRONG and unnecessary. Let me remove it. Alignment just pushes zeros.

```rust
fn scaled_mantissa(&self, target_scale: usize) -> Vec<u8> {
    let mut d = self.digits.clone();
    while self.scale < target_scale {
        d.push(0);
        self.scale += 1; // can't mutate self here; use local
    }
    d
}
```

Let me use a local variable:
```rust
fn scaled_mantissa(&self, target_scale: usize) -> Vec<u8> {
    let mut d = self.digits.clone();
    let mut s = self.scale;
    while s < target_scale {
        d.push(0);
        s += 1;
    }
    d
}
```

Good.

Now for comparison, I align both to max scale and compare mantissas (as non-negative integers, since I handle sign separately).

Let me now write the comparison:
```rust
fn compare_abs(&self, other: &Decimal) -> Ordering {
    let scale = self.scale.max(other.scale);
    let a = self.scaled_mantissa(scale);
    let b = other.scaled_mantissa(scale);
    compare_mantissas(&a, &b)
}
```

And full ordering considering sign:
```rust
// returns Ordering of self vs other
fn cmp(&self, other: &Decimal) -> Ordering {
    match (self.is_negative(), other.is_negative()) {
        (false, false) => compare_abs(self, other),
        (true, true) => compare_abs(other, self).reverse(),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
    }
}
```

Where is_negative() returns sign && !is_zero().

compare_mantissas:
```rust
fn compare_mantissas(a: &[u8], b: &[u8]) -> Ordering {
    // both are normalized? Not necessarily, but leading zeros don't matter if we compare by value.
    // Actually a and b might have leading zeros? After scaling we push to end, not start, so no leading zeros added. But original digits could have leading zeros? We trim on construction. Let me ensure compare handles leading zeros by comparing numeric value.
    // Simplest: skip leading zeros.
    let ai = a.iter().position(|&d| d != 0).unwrap_or(a.len());
    let bi = b.iter().position(|&d| d != 0).unwrap_or(b.len());
    let al = a.len() - ai;
    let bl = b.len() - bi;
    if al != bl { return al.cmp(&bl); }
    for i in 0..al {
        let c = a[ai+i].cmp(&b[bi+i]);
        if c != Ordering::Equal { return c; }
    }
    Ordering::Equal
}
```

This compares numeric values ignoring leading zeros. Good.

Now addition:
```rust
fn add(&self, other: &Decimal) -> Decimal {
    let scale = self.scale.max(other.scale);
    let a = self.scaled_mantissa(scale);
    let b = other.scaled_mantissa(scale);
    // determine signs
    let sa = self.is_negative();
    let sb = other.is_negative();
    if !sa && !sb {
        // both positive
        let d = add_mantissas(&a, &b);
        Decimal::from_parts(false, d, scale)
    } else if sa && sb {
        // both negative
        let d = add_mantissas(&a, &b);
        Decimal::from_parts(true, d, scale)
    } else if sa && !sb {
        // self negative, other positive: -( |a| - |b| ) if |a|>=|b| else (|b|-|a|) positive
        let c = compare_mantissas(&a, &b);
        match c {
            Ordering::Equal => Decimal::zero(),
            Ordering::Less => {
                let d = sub_mantissas(&b, &a); // |b| - |a|, positive
                Decimal::from_parts(false, d, scale)
            }
            Ordering::Greater => {
                let d = sub_mantissas(&a, &b); // |a| - |b|, but result is negative
                Decimal::from_parts(true, d, scale)
            }
        }
    } else { // !sa && sb
        let c = compare_mantissas(&a, &b);
        match c {
            Ordering::Equal => Decimal::zero(),
            Ordering::Greater => {
                let d = sub_mantissas(&a, &b);
                Decimal::from_parts(false, d, scale)
            }
            Ordering::Less => {
                let d = sub_mantissas(&b, &a);
                Decimal::from_parts(true, d, scale)
            }
        }
    }
}
```

This is verbose. Let me simplify by computing signed addition. Actually, let me think of a cleaner formulation.

Let me define each decimal's signed mantissa conceptually. Actually, let me just handle it via: result = signed_add.

Alternative cleaner approach: 
```
fn signed_add(self_sign, self_mag, other_sign, other_mag, scale):
    if self_sign == other_sign:
        return (self_sign, add(self_mag, other_mag))
    else:
        c = compare(self_mag, other_mag)
        if c == Equal: return zero
        if self_mag > other_mag:  # self dominates
            return (self_sign, sub(self_mag, other_mag))
        else:
            return (other_sign_negated? ...)
```

Hmm, when signs differ and magnitudes differ, the result takes the sign of the larger magnitude. Let me re-examine:
- self negative (sa), other positive (!sb), |a| > |b|: result = -(|a|-|b|), negative. sign = sa = true. ✓ (matches my code above: Greater → true)
- self negative, other positive, |a| < |b|: result = +(|b|-|a|), positive. sign = false. ✓ (Less → false)

So when signs differ: result sign = sign of operand with larger magnitude. And magnitude = |larger - smaller|.

Let me rewrite more cleanly:
```rust
fn signed_add(sa: bool, a: &[u8], sb: bool, b: &[u8], scale: usize) -> (bool, Vec<u8>) {
    if sa == sb {
        (sa, add_mantissas(a, b))
    } else {
        match compare_mantissas(a, b) {
            Ordering::Equal => return (false, vec![]), // zero
            Ordering::Greater => (sa, sub_mantissas(a, b)),
            Ordering::Less => (sb, sub_mantissas(b, a)),
        }
    }
}
```

Wait, when Greater (a > b) and signs differ, result sign = sa (the sign of a, which has larger magnitude). ✓. When Less (a < b), result sign = sb (sign of b, larger magnitude). ✓. 

So:
```rust
fn add(&self, other: &Decimal) -> Decimal {
    let scale = self.scale.max(other.scale);
    let a = self.scaled_mantissa(scale);
    let b = other.scaled_mantissa(scale);
    let (sign, digits) = signed_add(self.is_negative(), &a, other.is_negative(), &b, scale);
    Decimal::from_parts(sign, digits, scale)
}
```

Subtraction: `a - b` = `a + (-b)`. So:
```rust
fn sub(&self, other: &Decimal) -> Decimal {
    let neg_other = Decimal { sign: !other.sign, ... };
    self.add(&neg_other)
}
```

But I need access to other's fields. Since it's the same struct, I can construct. But `sign` field — let me make sure I construct properly. Actually, negation flips sign but if other is zero, flipping sign gives negative zero. I need to handle that. Let me have from_parts normalize zero.

Actually, let me just implement sub directly or handle via add with sign flip and normalization. Let me make from_parts normalize: if digits empty (zero), force sign = false.

```rust
fn from_parts(sign: bool, mut digits: Vec<u8>, scale: usize) -> Decimal {
    // trim leading zeros
    while matches!(digits.first(), Some(&0)) { digits.remove(0); }
    if digits.is_empty() {
        return Decimal { sign: false, digits: vec![], scale: 0 };
    }
    Decimal { sign, digits, scale }
}
```

This handles negative zero → positive zero. Good.

For sub, I'll construct a negated copy. But constructing requires access to fields. Since Decimal methods can access private fields of other Decimal instances of the same type, I can do:
```rust
fn sub(&self, other: &Decimal) -> Decimal {
    let neg = Decimal {
        sign: !other.sign,
        digits: other.digits.clone(),
        scale: other.scale,
    };
    self.add(&neg)
}
```

This works because within impl Decimal, I can construct Decimal with private fields. And from_parts normalization will fix negative zero. Good.

Multiplication:
```rust
fn mul(&self, other: &Decimal) -> Decimal {
    let sign = self.is_negative() != other.is_negative();
    let digits = mul_mantissas(&self.digits, &other.digits);
    let scale = self.scale + other.scale;
    Decimal::from_parts(sign, digits, scale)
}
```

mul_mantissas returns empty if either is zero. from_parts handles empty → zero. Good.

Now parsing. `try_from(input: &str)`.

Parse rules:
- Optional leading '+' or '-'
- Integer part: digits (possibly empty? e.g., ".5")
- Optional '.' followed by fractional digits
- Validate: must have at least one digit somewhere, only digits and at most one '.', leading sign.

Let me handle cases:
- "123" → int "123", frac "", scale 0
- "123.456" → int "123", frac "456", scale 3
- ".5" → int "", frac "5", scale 1
- "5." → int "5", frac "", scale 0
- "-0.001" → sign negative, int "0", frac "001", scale 3
- "+" → invalid
- "" → invalid
- "1.2.3" → invalid
- "12a" → invalid
- ". " etc.

Let me write a parser:
```rust
fn try_from(input: &str) -> Option<Decimal> {
    let bytes = input.as_bytes();
    if bytes.is_empty() { return None; }
    let mut idx = 0;
    let mut negative = false;
    if bytes[idx] == b'+' || bytes[idx] == b'-' {
        negative = bytes[idx] == b'-';
        idx += 1;
    }
    if idx >= bytes.len() { return None; } // sign only
    
    // find decimal point
    let dot_pos = bytes[idx..].iter().position(|&b| b == b'.');
    // Actually find position in original
    let dot_rel = if let Some(p) = bytes[idx..].iter().position(|&b| b == b'.') {
        Some(idx + p)
    } else { None };
    
    // count dots
    let dot_count = bytes[idx..].iter().filter(|&&b| b == b'.').count();
    if dot_count > 1 { return None; }
    
    // parse integer part: bytes[idx .. dot]
    let int_end = dot_rel.unwrap_or(bytes.len());
    let int_str = &input[idx..int_end];
    let frac_str = if let Some(dp) = dot_rel {
        &input[dp+1..]
    } else {
        ""
    };
    
    // validate: int_str and frac_str must contain only digits, at least one digit total
    if int_str.is_empty() && frac_str.is_empty() { return None; }
    if !int_str.bytes().all(|b| b.is_ascii_digit()) { return None; }
    if !frac_str.bytes().all(|b| b.is_ascii_digit()) { return None; }
    
    // build digits: int_str + frac_str
    let mut digits_str = String::with_capacity(int_str.len() + frac_str.len());
    digits_str.push_str(int_str);
    digits_str.push_str(frac_str);
    
    let scale = frac_str.len();
    
    // convert digits_str to Vec<u8>
    let mut digits: Vec<u8> = digits_str.bytes().map(|b| b - b'0').collect();
    
    // normalize leading zeros
    while matches!(digits.first(), Some(&0)) { digits.remove(0); }
    
    if digits.is_empty() {
        // value is zero
        return Some(Decimal { sign: false, digits: vec![], scale: 0 });
    }
    
    Some(Decimal { sign: negative, digits, scale })
}
```

Wait, there's a subtlety with sign and zero. "-0.0" should be... zero. Is it -0 or 0? Mathematically 0. My normalization sets sign false for zero. But should "-0" parse to a Decimal equal to "0"? Yes, they're equal. But is "-0" a valid input? I think yes, it's zero. Let me allow it and normalize to positive zero. Actually, hmm, some might argue "-0" is valid. Let me allow it.

But wait, what about the case where int_str is "0" and frac_str is "001"? digits_str = "0001", digits after trim = [1], scale = 3. Value = 0.001. ✓.

What about ".5"? int_str = "", frac_str = "5". digits_str = "5", scale = 1. digits = [5]. Value = 0.5. ✓.

What about "5."? int_str = "5", frac_str = "". digits_str = "5", scale = 0. ✓.

What about "000.500"? int_str = "000", frac_str = "500". digits_str = "000500", trim leading zeros → [5,0,0], scale = 3. Value = 500 * 10^-3 = 0.5. ✓.

Now, edge: "+.5"? sign positive, int "", frac "5". Fine.

Edge: "1." + sign... handled.

Let me double check the dot counting. I compute dot_rel as position of first dot in bytes[idx..]. Then dot_count counts all dots in bytes[idx..]. If more than one, invalid. Good. But I use dot_rel (first dot) to split. Since there's at most one dot (validated), fine.

Actually wait, if dot_count > 1 I return None before using dot_rel. Let me reorder to check dot_count first. Let me restructure.

Let me also handle the case where there might be a dot but I need to make sure int part or frac part has digits. E.g., "." alone → int_str="", frac_str="" → None. Good.

Let me also consider: what if input has whitespace? Probably not in tests. I'll not trim; treat whitespace as invalid (since ' ' is not a digit or sign). Actually leading '+'/'-' then whitespace → whitespace not digit → None. Fine.

Now let me reconsider: the problem says "arbitrary-precision". My digit-by-digit mul is O(n^2) but works. Addition is O(n). Fine.

Now traits.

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
        // ...
    }
}
```

Let me put the cmp logic in Ord::cmp and have partial_cmp delegate.

Add, Sub, Mul:
```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal { ... }
}
```

Note: the operators take self and rhs by value typically. But my add takes &self, &other. Let me adjust to take ownership or references. Let me make the trait methods take self by value and deref, or take references.

Common pattern:
```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        Self::add_impl(&self, &rhs)
    }
}
```

Or just implement the logic taking &self. Let me make helper methods that take references and have trait impls wrap them.

Actually, let me just implement trait methods directly using references to the fields. Since self and rhs are owned, I can do `self.add_ref(&rhs)`. Let me define private methods `add_ref`, `sub_ref`, `mul_ref` that take `&self, &other`, and the trait impls call them.

Let me write the full code.

Let me also add a constructor `new` maybe, and a way to compare. Let me also think about whether tests call `Decimal::try_from` — yes, the signature is `pub fn try_from(input: &str) -> Option<Decimal>`.

Note: `TryFrom` trait would give `Decimal::try_from(&str)`, but the given signature is an inherent method `try_from` taking `&str`. The test probably calls `Decimal::try_from("1.5")`. Since there's an inherent method, it'll use that. Good. I won't implement TryFrom to avoid conflicts (inherent takes precedence anyway, but let me just keep the inherent method as given).

Actually, wait. If I implement `TryFrom<&str> for Decimal`, then `Decimal::try_from(s)` would be ambiguous? No, inherent methods take precedence over trait methods in method call syntax, but `Decimal::try_from(s)` is a path expression, not method call. Hmm. Actually, `Decimal::try_from(s)` — Rust would look for inherent method first, then trait. Let me just keep the inherent method as specified. That's safest.

Let me now also think: should I implement `Display`? Not required. But might help debugging. Let me add it for completeness since it's easy and could be useful. Actually, let me keep it minimal but maybe add Display for good measure. Hmm, the task says implement the required traits. Let me add Display too since it's harmless and could help. Actually, let me not over-engineer; but Display is nice. Let me add it.

Let me write Display: reconstruct from sign, digits, scale.
```rust
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.sign && !self.is_zero() { write!(f, "-")?; }
        if self.digits.is_empty() {
            write!(f, "0")?;
            return Ok(());
        }
        // digits big-endian, scale = fractional digits
        // if scale == 0: just digits
        // if scale >= digits.len(): need leading zeros after point: 0.00...digits
        // else: split
        let d = &self.digits;
        if self.scale == 0 {
            for &x in d { write!(f, "{}", x)?; }
        } else if self.scale >= d.len() {
            write!(f, "0.")?;
            for _ in 0..(self.scale - d.len()) { write!(f, "0")?; }
            for &x in d { write!(f, "{}", x)?; }
        } else {
            for (i, &x) in d.iter().enumerate() {
                if i == self.scale { write!(f, ".")?; }
                write!(f, "{}", x)?;
            }
        }
        Ok(())
    }
}
```

This is a nice-to-have. Let me include it.

Now let me carefully write the BigUint-free digit operations. Let me define free functions or associated functions.

Let me reconsider compare_mantissas for use in add/sub where a and b are the scaled mantissas (which may have different lengths but both represent the magnitude). They shouldn't have leading zeros except... scaled mantissas: original digits have no leading zeros (trimmed), and we only push zeros to the end. So no leading zeros. But to be safe, compare_mantissas handles leading zeros anyway.

Let me also double check add_mantissas and sub_mantissas produce no leading zeros (except zero itself). add: result could have a leading 1 (carry) but no leading zeros. sub: I trim leading zeros. Good.

Let me also handle: in signed_add, when I call sub_mantissas(b, a) with b > a, result is positive with no leading zeros after trim. Good.

Now, one concern: in add, after computing digits, I pass to from_parts which trims leading zeros and handles zero. Good.

Let me now also reconsider the `is_negative` helper:
```rust
fn is_negative(&self) -> bool {
    self.sign && !self.digits.is_empty()
}
```

And is_zero:
```rust
fn is_zero(&self) -> bool {
    self.digits.is_empty()
}
```

Now let me write compare in Ord:
```rust
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let sa = self.is_negative();
        let sb = other.is_negative();
        let scale = self.scale.max(other.scale);
        let a = self.scaled_mantissa(scale);
        let b = other.scaled_mantissa(scale);
        match (sa, sb) {
            (false, false) => compare_mantissas(&a, &b),
            (true, true) => compare_mantissas(&b, &a).reverse(),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
        }
    }
}
```

Wait, but if both are zero, sa=false, sb=false, compare_mantissas(empty, empty) → Equal. Good. If self is zero (sa=false) and other negative (sb=true): (false, true) → Greater. Correct (0 > -x). Good. If self negative and other zero: (true, false) → Less. Correct.

But careful: what if self is negative zero? That can't happen because from_parts and parsing force sign=false for zero. Good.

Now let me also double-check: the scaled_mantissa clones digits and pushes zeros. For comparison of large numbers this is fine.

Let me now write out the digit operations carefully.

```rust
/// Compare two non-negative integers represented as big-endian digit vectors.
fn compare_mantissas(a: &[u8], b: &[u8]) -> Ordering {
    // skip leading zeros
    let mut i = 0;
    while i < a.len() && a[i] == 0 { i += 1; }
    let mut j = 0;
    while j < b.len() && b[j] == 0 { j += 1; }
    let al = a.len() - i;
    let bl = b.len() - j;
    if al != bl {
        return al.cmp(&bl);
    }
    while i < a.len() {
        let c = a[i].cmp(&b[j]);
        if c != Ordering::Equal {
            return c;
        }
        i += 1;
        j += 1;
    }
    Ordering::Equal
}
```

```rust
/// Add two non-negative integers (big-endian digit vectors).
fn add_mantissas(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u32;
    let mut i = a.len();
    let mut j = b.len();
    while i > 0 || j > 0 || carry > 0 {
        i -= 1;
        j -= 1;
        let da = if i < a.len() { a[i] as u32 } else { 0 };
        let db = if j < b.len() { b[j] as u32 } else { 0 };
        let sum = da + db + carry;
        result.push((sum % 10) as u8);
        carry = sum / 10;
    }
    result.reverse();
    result
}
```

Wait, the decrement logic: I decrement i and j at the start, then check `if i < a.len()`. Initially i = a.len(), after decrement i

Time is up. Stop thinking and write the final answer now.