Let me implement an arbitrary-precision `Decimal` class in Rust.

The key requirements:
1. Implement `Decimal` type that can handle arbitrary precision decimal arithmetic.
2. Support `==`, `<`, `>`, `+`, `-`, and `*` operators.
3. Implement `PartialEq`, `PartialOrd`, `Add`, `Sub`, and `Mul` traits.
4. Optionally implement `Eq` and `Ord`.
5. Cannot use the `bigdecimal` crate.

Let me think about the representation. A decimal number can be represented as a sign, a significand (integer), and a scale (number of digits after the decimal point).

For example, `123.45` can be represented as sign = +, significand = 12345, scale = 2.

For arbitrary precision, I'll use a `Vec<u8>` or `String` for the significand to handle arbitrary length numbers.

Let me think about the approach:

1. Parse the input string into sign, integer part, fractional part.
2. Store the significand as a big integer (using `Vec<u8>` or similar) and the scale.

For arithmetic:
- Addition/Subtraction: align the scales, then add/subtract the significands.
- Multiplication: multiply the significands and add the scales.

Let me think about how to represent the significand. I'll use a `Vec<u8>` storing digits, or maybe use a `BigInt`-like structure. Since I can't use `num-bigint`, I'll implement my own big integer arithmetic.

Actually, let me use a simpler representation. I'll store:
- `sign: bool` (true for positive, false for negative)
- `digits: Vec<u8>` - the significant digits (without leading zeros, but keeping track of scale)
- `scale: usize` - number of digits after the decimal point

Wait, let me think more carefully. Let me store the number as `sign * significand * 10^(-scale)` where significand is a big integer.

For example:
- `123.45` = `12345 * 10^(-2)`, so significand = 12345, scale = 2.
- `0.001` = `1 * 10^(-3)`, so significand = 1, scale = 3.

Let me implement big integer arithmetic using `Vec<u8>` where each byte is a decimal digit, stored in little-endian order (least significant digit first) for easier arithmetic.

Actually, let me think about whether to use base 10 or base 256. Base 10 makes it easier to reason about the scale. Let me use base 10 with `Vec<u8>`.

Let me define a helper structure for non-negative big integers:

```rust
struct BigUint {
    // digits in little-endian order (index 0 is least significant)
    digits: Vec<u8>,
}
```

Operations needed:
- Addition
- Subtraction (assuming result is non-negative, or handle sign)
- Multiplication
- Comparison
- Conversion from string / digits

Let me implement these.

Actually, let me reconsider. The `Decimal` struct needs:
- sign
- significand (big unsigned integer)
- scale

Let me write the code.

```rust
pub struct Decimal {
    sign: bool, // true = positive, false = negative
    significand: Vec<u8>, // big integer digits, little-endian (index 0 = least significant)
    scale: usize, // number of digits after decimal point
}
```

Wait, I need to be careful about normalization. Let me normalize so that:
- The significand has no leading zeros (in big-endian sense), except for zero itself which is `[0]`.
- The scale is minimal? Actually, for comparison and arithmetic, keeping the scale might be important. Let me think.

Actually, for comparison, I need to align scales. Let me think about how to compare two decimals.

`a = sign_a * sig_a * 10^(-scale_a)`
`b = sign_b * sig_b * 10^(-scale_b)`

To compare, I can bring them to the same scale. Say scale_a <= scale_b. Then multiply sig_a by 10^(scale_b - scale_a) and compare sig_a' with sig_b (after considering signs).

Alternatively, I can normalize the decimal to have a canonical form. But normalization might lose information about the original scale (e.g., `1.0` vs `1.00`). For the purposes of equality, `1.0 == 1.00`, so I should normalize.

Hmm, but actually for equality, `1.0` and `1.00` should be equal. If I normalize by removing trailing zeros from the fractional part and adjusting the scale, then `1.0` and `1.00` both become significand = 1, scale = 0. That works for equality.

But wait, should I normalize? Let me think about what's simplest. For equality comparison, I can just align scales and compare significands. Let me not normalize but handle it in comparison.

Actually, normalization makes equality trivial. Let me normalize:
- Remove trailing zeros from the fractional representation.

Hmm, let me think again. Let me define the canonical form:
- significand is stored without leading zeros (big-endian), i.e., `digits` vec in little-endian has no trailing zeros (index high has no zero), unless significand is 0.
- Actually, trailing zeros in the significand... Let me think. If significand = 123450 and scale = 2, that's 1234.50 = 1234.5. If I remove the trailing zero from significand: significand = 12345, scale = 1, that's 1234.5. Same value. So I can remove trailing zeros from significand and decrease scale accordingly.

Let me normalize: while significand has trailing zeros (in the high-order bytes) and scale > 0, remove them and decrease scale.

Wait, trailing zeros in big-endian = trailing zeros in the `digits` vec (little-endian means the last element is the most significant). So if `digits[digits.len()-1] == 0`, it's a leading zero in the actual number, which I should remove. But that's different from trailing zeros after the decimal point.

Let me reconsider. significand = 123450 (big-endian). In little-endian digits vec: [0, 5, 4, 3, 2, 1]. The last element is 1 (most significant). The first element is 0 (least significant).

123450 * 10^(-2) = 1234.50. To represent as 1234.5 = 12345 * 10^(-1): significand 12345, scale 1.

123450 = 12345 * 10. So 123450 * 10^(-2) = 12345 * 10 * 10^(-2) = 12345 * 10^(-1). Yes.

So removing a trailing zero (least significant digit, i.e., digits[0] == 0) from significand and decreasing scale by 1 preserves the value.

So normalization: while scale > 0 and digits[0] == 0 (least significant digit is zero), remove digits[0] and decrease scale.

Also remove leading zeros (most significant): while len > 1 and digits[len-1] == 0, pop.

Let me make sure the significand is canonical: no leading zeros (except zero itself), and no trailing zeros if scale > 0.

Actually, let me reconsider whether to normalize at all. Let me normalize to make equality simple. Let me do it.

Let me now implement the big integer operations.

```rust
// Represents a non-negative integer with decimal digits in little-endian order.
struct BigUint {
    digits: Vec<u8>, // digits[0] is least significant
}

impl BigUint {
    fn from_digits_be(digits_be: &[u8]) -> Self {
        // digits_be is big-endian (index 0 is most significant)
        let mut digits = Vec::with_capacity(digits_be.len());
        for &d in digits_be.iter().rev() {
            digits.push(d);
        }
        // remove leading zeros (which are trailing in little-endian)
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigUint { digits }
    }

    fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == 0
    }
    // ...
}
```

Hmm wait, let me reconsider. Let me be careful.

Actually, let me use a cleaner approach. Let me store the significand as a `Vec<u8>` in little-endian order.

Let me implement:
- `add(&self, other: &BigUint) -> BigUint`
- `sub(&self, other: &BigUint) -> BigUint` (assumes self >= other)
- `mul(&self, other: &BigUint) -> BigUint`
- `cmp(&self, other: &BigUint) -> Ordering`

Let me write these.

Addition:
```rust
fn add(&self, other: &BigUint) -> BigUint {
    let mut result = Vec::new();
    let mut carry = 0;
    let max_len = self.digits.len().max(other.digits.len());
    for i in 0..max_len {
        let a = self.digits.get(i).copied().unwrap_or(0);
        let b = other.digits.get(i).copied().unwrap_or(0);
        let sum = a as u16 + b as u16 + carry as u16;
        result.push((sum % 10) as u8);
        carry = sum / 10;
    }
    if carry > 0 {
        result.push(carry as u8);
    }
    // normalize
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    BigUint { digits: result }
}
```

Subtraction (assumes self >= other):
```rust
fn sub(&self, other: &BigUint) -> BigUint {
    let mut result = Vec::new();
    let mut borrow = 0;
    let max_len = self.digits.len().max(other.digits.len());
    for i in 0..max_len {
        let a = self.digits.get(i).copied().unwrap_or(0);
        let b = other.digits.get(i).copied().unwrap_or(0);
        let mut diff = a as i16 - b as i16 - borrow as i16;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
    }
    // normalize
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    BigUint { digits: result }
}
```

Multiplication:
```rust
fn mul(&self, other: &BigUint) -> BigUint {
    let mut result = vec![0; self.digits.len() + other.digits.len()];
    for (i, &a) in self.digits.iter().enumerate() {
        let mut carry = 0;
        for (j, &b) in other.digits.iter().enumerate() {
            let cur = result[i + j] as u16 + a as u16 * b as u16 + carry as u16;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        // carry might propagate further
        let mut k = i + other.digits.len();
        while carry > 0 {
            let cur = result[k] as u16 + carry as u16;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    // normalize
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    BigUint { digits: result }
}
```

Comparison:
```rust
fn cmp(&self, other: &BigUint) -> Ordering {
    // First compare by number of significant digits
    if self.digits.len() != other.digits.len() {
        return self.digits.len().cmp(&other.digits.len());
    }
    // Compare from most significant to least significant
    for i in (0..self.digits.len()).rev() {
        let a = self.digits[i];
        let b = other.digits[i];
        if a != b {
            return a.cmp(&b);
        }
    }
    Ordering::Equal
}
```

Wait, comparison by number of significant digits works because there are no leading zeros. But I need to make sure the normalization removes leading zeros. Let me be careful.

Actually, comparing by length works only if both are normalized (no leading zeros). Since I normalize in each operation, this should be fine. But let me double check the `is_zero` handling. Zero is represented as `[0]` (length 1). If one is zero (length 1, value 0) and other is non-zero... e.g., self = [0], other = [5]. Lengths are equal (both 1), then compare digits: 0 vs 5, so self < other. Correct.

What about self = [0], other = [0]? Equal. Correct.

OK, this comparison works for non-negative integers.

Now for the `Decimal` type:

```rust
pub struct Decimal {
    neg: bool,
    significand: BigUint,
    scale: usize,
}
```

Parsing:
```rust
impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        // Parse the input
        let input = input.trim();
        // Handle sign
        let mut chars = input.chars();
        let mut neg = false;
        match chars.next() {
            Some('-') => neg = true,
            Some('+') => {}
            _ => {}
        }
        // ... rest
    }
}
```

Let me think about the parsing more carefully. The input can be:
- `123.45`
- `0.001`
- `.5`
- `5.`
- `123`
- `-123.45`
- `+123.45`
- `1e3`? Scientific notation? The problem doesn't mention it. Let me handle basic decimal notation. Actually, let me consider whether to support scientific notation. The tests might include it. Let me check the typical exercism test cases.

The typical exercism Decimal tests include:
- `Decimal::try_from("0.5")`
- `Decimal::try_from("5")`
- `Decimal::try_from("5.5")`
- `Decimal::try_from("10")`
- `Decimal::try_from("100")`
- `Decimal::try_from("0.005")` (or similar)
- `Decimal::try_from("0.1")`
- `Decimal::try_from("0.2")`
- `Decimal::try_from("0.3")`

And invalid inputs like `"abc"`, `"1.2.3"`, `"1a"`, etc.

Hmm, let me also consider scientific notation since some versions of this exercise include it. Let me support it to be safe. Actually, let me look at the test cases more carefully.

The exercism Rust Decimal exercise tests typically include:

```rust
#[test]
fn construct_decimal() {
    let decimal = Decimal::try_from("0.5");
    assert!(decimal.is_some());
}
```

And there are tests for arithmetic. Let me focus on the basic decimal notation and also handle scientific notation just in case.

Actually, let me reconsider. Let me support scientific notation like `1.5e10` or `1E-3`. This makes the implementation more robust.

Let me parse:
1. Optional sign.
2. Mantissa: digits with optional decimal point.
3. Optional exponent: `e` or `E` followed by optional sign and digits.

Let me write the parser.

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut neg = false;
    
    // Sign
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        if bytes[i] == b'-' {
            neg = true;
        }
        i += 1;
    }
    
    // Mantissa
    let mant_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = &input[mant_start..i];
    
    let mut scale = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let frac_digits = &input[frac_start..i];
        scale = frac_digits.len();
        // combined significand digits
        let mut sig_digits: Vec<u8> = int_digits.bytes().map(|b| b - b'0').collect();
        sig_digits.extend(frac_digits.bytes().map(|b| b - b'0'));
        // ...
    } else {
        // no decimal point
        let mut sig_digits: Vec<u8> = int_digits.bytes().map(|b| b - b'0').collect();
    }
    
    // Exponent
    let mut exponent = 0i64;
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        let mut exp_neg = false;
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
            if bytes[i] == b'-' {
                exp_neg = true;
            }
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let exp_str = &input[exp_start..i];
        if exp_str.is_empty() {
            return None;
        }
        exponent = exp_str.parse::<i64>().ok()?;
        if exp_neg {
            exponent = -exponent;
        }
    }
    
    // Check that we consumed all input
    if i != bytes.len() {
        return None;
    }
    
    // Build significand
    // ...
}
```

Hmm, this is getting complex. Let me restructure.

Let me collect the significand digits (as a big-endian Vec<u8>), the scale (from the decimal point), and the exponent.

Actually, let me handle the exponent by adjusting the scale. If the number is `mantissa × 10^exponent`, and the mantissa has `scale` fractional digits, then:
- value = significand × 10^(-scale) × 10^exponent = significand × 10^(exponent - scale)

If exponent - scale >= 0, then new scale = 0 and we append (exponent - scale) zeros to the significand.
If exponent - scale < 0, then new scale = scale - exponent and significand stays the same.

Let me handle this.

Let me write the full parser:

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut neg = false;
    
    // Sign
    if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
        if bytes[i] == b'-' {
            neg = true;
        }
        i += 1;
    }
    
    // Mantissa integer part
    let mut sig_digits: Vec<u8> = Vec::new();
    let mant_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        sig_digits.push(bytes[i] - b'0');
        i += 1;
    }
    
    let mut scale = 0i64;
    
    // Decimal point
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            sig_digits.push(bytes[i] - b'0');
            i += 1;
            scale += 1;
        }
    } else {
        // If there was no digit at all before the decimal point and after sign,
        // e.g. ".5", sig_digits is empty so far.
    }
    
    // If no digits at all, invalid
    if sig_digits.is_empty() {
        return None;
    }
    
    // Exponent
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        let mut exp_neg = false;
        if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
            if bytes[i] == b'-' {
                exp_neg = true;
            }
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let exp_str = &input[exp_start..i];
        if exp_str.is_empty() {
            return None;
        }
        let mut exponent: i64 = exp_str.parse().ok()?;
        if exp_neg {
            exponent = -exponent;
        }
        scale += -exponent; // scale = scale - exponent
    }
    
    // Check that we consumed all input
    if i != bytes.len() {
        return None;
    }
    
    // Adjust scale and significand
    // value = significand * 10^(-scale)
    // If scale < 0, we need to append |scale| zeros to significand and set scale = 0
    if scale < 0 {
        for _ in 0..(-scale) {
            sig_digits.push(0);
        }
        scale = 0;
    }
    
    // Build BigUint from sig_digits (big-endian)
    let significand = BigUint::from_be(&sig_digits);
    
    // Handle zero: if significand is zero, sign should be positive (or handle -0)
    // Let's normalize -0 to 0
    let is_zero = significand.is_zero();
    
    Some(Decimal {
        neg: neg && !is_zero,
        significand,
        scale: scale as usize,
    })
}
```

Wait, there's an issue with the sign handling. If the input is `-0.0`, should it be negative zero? Let me just make zero always positive. That's cleaner.

Now, `BigUint::from_be`:
```rust
impl BigUint {
    fn from_be(digits_be: &[u8]) -> Self {
        // Convert big-endian to little-endian
        let mut digits = Vec::with_capacity(digits_be.len());
        for &d in digits_be.iter().rev() {
            digits.push(d);
        }
        // Remove leading zeros (trailing in little-endian)
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigUint { digits }
    }
}
```

Now the arithmetic operations.

**Addition** (`Add`):

For `a + b`:
- If signs are the same, add significands and keep sign.
- If signs differ, subtract smaller significand from larger and take the sign of the larger.

But first, align scales. Let me bring both to the same scale (the max of the two).

```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        add_decimals(self, rhs)
    }
}

fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    // Align scales
    let (sa, sb) = if a.scale >= b.scale {
        (a, b)
    } else {
        (b, a)
    };
    // Now sa.scale >= sb.scale. Multiply sb.significand by 10^(sa.scale - sb.scale).
    let scale_diff = sa.scale - sb.scale;
    let sb_aligned = sb.significand.mul_by_power_of_ten(scale_diff);
    
    // Now both have scale sa.scale
    if a.neg == b.neg {
        // Same sign: add significands
        let sig = sa.significand.add(&sb_aligned);
        Decimal {
            neg: a.neg,
            significand: sig,
            scale: sa.scale,
        }
    } else {
        // Different signs: subtract
        let (big, small) = if sa.significand.cmp(&sb_aligned) == Ordering::Greater {
            (sa.significand, sb_aligned)
        } else {
            (sb_aligned, sa.significand)
        };
        let sig = big.sub(&small);
        // Sign is the sign of the one with larger magnitude
        let neg = if big == sa.significand { a.neg } else { b.neg };
        Decimal {
            neg,
            significand: sig,
            scale: sa.scale,
        }
    }
}
```

Wait, I need to be careful. When signs differ and I align scales, I use `sa` and `sb_aligned`. But the sign of the result should be the sign of the operand with larger magnitude. Let me re-examine.

Actually, let me reconsider. `a` and `b`. If `a.neg == b.neg`, result sign is `a.neg`. Otherwise, result sign is the sign of the larger magnitude operand.

When I align, `sa` is the one with larger scale. But magnitude depends on significand too. Let me just compute the aligned significands and compare.

Let me rewrite:

```rust
fn add_decimals(a: Decimal, b: Decimal) -> Decimal {
    // Align scales to max
    let (mut x, mut y) = if a.scale >= b.scale {
        (a, b)
    } else {
        (b, a)
    };
    let scale_diff = x.scale - y.scale;
    if scale_diff > 0 {
        y.significand = y.significand.mul_by_power_of_ten(scale_diff);
    }
    let scale = x.scale;
    
    if x.neg == y.neg {
        let sig = x.significand.add(&y.significand);
        Decimal { neg: x.neg, significand: sig, scale }
    } else {
        let cmp = x.significand.cmp(&y.significand);
        let (big, small, big_neg) = match cmp {
            Ordering::Greater => (x.significand, y.significand, x.neg),
            Ordering::Less => (y.significand, x.significand, y.neg),
            Ordering::Equal => (x.significand.clone(), y.significand.clone(), false), // result is zero
        };
        let sig = big.sub(&small);
        // If result is zero, sign should be positive
        let neg = if sig.is_zero() { false } else { big_neg };
        Decimal { neg, significand: sig, scale }
    }
}
```

Hmm, when cmp is Equal, big.sub(small) = 0, and I set neg = false. Good.

**Subtraction** (`Sub`):

`a - b = a + (-b)`. So negate b's sign and add.

```rust
impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let mut b = rhs;
        b.neg = !b.neg;
        self + b
    }
}
```

Wait, but I need to handle -0. If b is zero, negating its sign doesn't matter since I normalize zero to positive. Let me make sure `b.neg = !b.neg` but if b is zero, it stays positive. Since I normalize zero sign in add_decimals, it's fine. Actually, let me just set `b.neg = !b.neg` and let add_decimals handle it. But if b is zero with neg = true, then after negation it's neg = false. Or if b is zero with neg = false, after negation it's neg = true. Hmm, that could create -0. But add_decimals normalizes zero to positive. Let me check: in add_decimals, when cmp is Equal, I set neg = false. And when signs are same and result is zero... let me check.

If x.neg == y.neg and they're both zero... e.g., a = 0 (neg=false), b = 0 (neg=false). x = a, y = b, both neg false. add: sig = 0 + 0 = 0, neg = false. Good.

What about a - 0 where a is positive? a - 0 = a + (-0). -0 has neg = true (if original 0 was neg=false, negation makes it true). Then a (neg=false) + (-0) (neg=true). Different signs. cmp: a.significand vs 0. If a is positive and non-zero, a.significand > 0, so big = a, small = 0, big_neg = false. sig = a.significand - 0 = a.significand. neg = false. Good.

What if a = 0 and we do 0 - 0? a = 0 (neg false), b = 0 (neg false). b negated to neg true. a + (-0): x = a (scale 0), y = -0 (scale 0). Different signs. cmp: 0 vs 0 = Equal. sig = 0, neg = false. Good.

OK so the normalization handles -0. But wait, there's a subtle issue. When I negate b's sign for subtraction, and b was stored with neg=true (a negative number), then -b has neg=false. That's correct.

But actually, I realize I should double-check: does `b.neg = !b.neg` correctly negate? If b = -5 (neg=true), then -b should be +5 (neg=false). `!true = false`. Correct. If b = +5 (neg=false), then -b = -5 (neg=true). `!false = true`. Correct. Good.

**Multiplication** (`Mul`):

`a * b`: sign is XOR of signs, significand is product, scale is sum.

```rust
impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let neg = self.neg != rhs.neg;
        let sig = self.significand.mul(&rhs.significand);
        let scale = self.scale + rhs.scale;
        // Normalize zero sign
        let neg = if sig.is_zero() { false } else { neg };
        Decimal { neg, significand: sig, scale }
    }
}
```

**Comparison** (`PartialOrd`, `PartialEq`):

```rust
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        // First by sign
        if self.neg != other.neg {
            return if self.neg { Ordering::Less } else { Ordering::Greater };
        }
        // Same sign
        // Compare magnitudes
        // Align scales
        let (x, y) = if self.scale >= other.scale {
            (self.clone(), other.clone())
        } else {
            (other.clone(), self.clone())
        };
        let scale_diff = x.scale - y.scale;
        let y_mag = y.significand.mul_by_power_of_ten(scale_diff);
        let mag_cmp = x.significand.cmp(&y_mag);
        if self.neg {
            // Negative: larger magnitude means smaller value
            mag_cmp.reverse()
        } else {
            mag_cmp
        }
    }
}
```

Hmm, cloning is a bit wasteful. Let me implement a comparison that doesn't require cloning. Let me add a method to BigUint for mul_by_power_of_ten that takes a reference and returns a new one, and I can work with references.

Let me restructure. Let me create a helper that compares two decimals by aligning scales without cloning.

```rust
fn compare_decimals(a: &Decimal, b: &Decimal) -> Ordering {
    if a.neg != b.neg {
        return if a.neg { Ordering::Less } else { Ordering::Greater };
    }
    // Align scales
    let (x, y) = if a.scale >= b.scale { (a, b) } else { (b, a) };
    let scale_diff = x.scale - y.scale;
    let y_mag = y.significand.mul_by_power_of_ten(scale_diff);
    let mag_cmp = x.significand.cmp(&y_mag);
    if a.neg {
        mag_cmp.reverse()
    } else {
        mag_cmp
    }
}
```

This uses references and creates a temporary `y_mag`. Good, no cloning of the whole Decimal.

Now let me implement `mul_by_power_of_ten`:

```rust
fn mul_by_power_of_ten(&self, power: usize) -> BigUint {
    if power == 0 {
        return self.clone();
    }
    let mut digits = vec![0; power];
    digits.extend(self.digits.iter().cloned());
    // normalize
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
    }
    BigUint { digits }
}
```

Multiplying by 10^power just appends `power` zeros at the least significant end. Since digits are little-endian, appending at the end (index 0 side) means... wait. Let me think.

digits[0] is least significant. To multiply by 10, I shift everything left by one position and add a zero at the least significant end. So new digits = [0, digits[0], digits[1], ...]. That's prepending a 0 at index 0.

So `mul_by_power_of_ten` should prepend `power` zeros:
```rust
fn mul_by_power_of_ten(&self, power: usize) -> BigUint {
    if power == 0 {
        return self.clone();
    }
    let mut digits = vec![0; power];
    digits.extend(self.digits.iter().cloned());
    ...
}
```

Yes, `vec![0; power]` then extend with self.digits. So the zeros are at the beginning (least significant). Correct.

Now, I need `Clone` for BigUint. Let me derive it.

Let me also think about `Debug` for BigUint since I might use it in errors. Actually, let me implement Debug for Decimal at least.

Let me also implement `FromStr` maybe. The task only requires `try_from`. Let me also add `Display` for completeness.

Let me now think about edge cases:
- Empty string: return None.
- Just a sign: `+` or `-`: return None (no digits).
- `.`: return None.
- `1.`: valid, = 1, scale 0.
- `.5`: valid, = 0.5, scale 1.
- `1.2.3`: invalid.
- `abc`: invalid.
- `1e`: invalid (no exponent digits).
- `1e5`: valid, = 100000.
- `1.5e2`: valid, = 150.
- `-0`: valid, = 0 (positive zero).

Let me also handle the case where there are no digits at all. E.g., input is just `.` or `+`. After parsing, sig_digits is empty, so return None. Good.

Wait, for input `+`, after sign parsing, i = 1, then no digits, sig_digits empty, return None. Good.

For input `.`, no sign, i = 0, no integer digits, sig_digits empty. Then we hit `.`? Let me re-check the flow.

Actually in my parser, I first parse integer digits (none for `.`), then check for `.`. For `.`, after integer digits, i = 0, bytes[0] = `.`, so we enter decimal branch. i becomes 1. Then no fractional digits. scale = 0. sig_digits is still empty. Then I check `if sig_digits.is_empty() { return None; }`. Good.

Hmm wait, but I put the `sig_digits.is_empty()` check after the decimal point handling. Let me make sure it's placed correctly. Let me re-examine my code structure.

Actually, let me reconsider. For input `.`:
- No sign.
- Integer digits: none. sig_digits = [].
- scale = 0.
- bytes[0] == '.', so enter decimal branch. i = 1. No fractional digits. scale stays 0.
- After decimal handling, sig_digits is still [].
- Check: sig_digits.is_empty() → return None. Good.

For input `5.`:
- No sign.
- Integer digits: 5. sig_digits = [5].
- bytes[1] == '.', enter decimal branch. i = 2. No fractional digits. scale = 0.
- sig_digits = [5]. Not empty.
- No exponent.
- i = 2 = bytes.len(). Good.
- scale = 0.
- significand = 5.
- Result: 5. Good.

For input `.5`:
- No sign.
- Integer digits: none. sig_digits = [].
- bytes[0] == '.', enter decimal branch. i = 1. Fractional digit 5. sig_digits = [5]. scale = 1.
- sig_digits = [5]. Not empty.
- No exponent.
- i = 2 = bytes.len(). Good.
- scale = 1.
- significand = 5.
- Result: 0.5. Good.

Now let me double check the exponent handling with scale.

For `1.5e2`:
- Integer digits: 1. sig_digits = [1].
- Decimal: i=2, fractional 5. sig_digits = [1, 5]. scale = 1.
- Exponent: e, then 2. exponent = 2. scale += -2 → scale = 1 - 2 = -1.
- scale < 0, so append 1 zero: sig_digits = [1, 5, 0]. scale = 0.
- significand = 150.
- Result: 150. Correct (1.5 × 100 = 150).

For `1e-2`:
- Integer digits: 1. sig_digits = [1].
- No decimal.
- Exponent: e, then -2. exponent = -2. scale += -(-2) = +2 → scale = 2.
- scale = 2 >= 0.
- significand = 1.
- Result: 0.01. Correct (1 × 10^-2 = 0.01).

Good.

Now, let me reconsider the sign of the exponent parsing. `scale += -exponent`. For exponent = 2, scale += -2. For exponent = -2, scale += 2. Let me double check with `1e-2`: exponent = -2, scale += -(-2) = +2. scale = 0 + 2 = 2. Value = 1 × 10^-2 = 0.01. Correct.

For `1e2`: exponent = 2, scale += -2. scale = 0 - 2 = -2. scale < 0, append 2 zeros: sig = [1, 0, 0] = 100. scale = 0. Value = 100. Correct.

Great.

Now let me also think about very large exponents. `1e1000`. scale = -1000, append 1000 zeros. That's a 1001-digit number. Should be fine for arbitrary precision, just uses memory.

Let me now also implement Display and Debug.

Display:
```rust
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.neg {
            write!(f, "-")?;
        }
        // significand is little-endian; print big-endian
        let digits: String = self.significand.digits.iter().rev().map(|d| (b'0' + d) as char).collect();
        if self.scale == 0 {
            write!(f, "{}", digits)?;
        } else {
            // Need to insert decimal point
            // digits represents significand. The last `scale` digits are fractional.
            // But significand might have fewer digits than scale? No, because we normalized.
            // Actually, if significand is 0 with scale > 0... hmm.
            ...
        }
    }
}
```

Wait, there's a subtlety. If the number is 0.005, significand = 5, scale = 3. So digits = "5". To display as 0.005, I need to pad. The integer part is "0" and fractional is "005". Let me think.

The value is significand × 10^(-scale). significand = 5, scale = 3. So it's 5 × 10^-3 = 0.005.

To display: total digits in significand is 1. scale = 3. Since scale > number of digits, the integer part is 0 and we need leading zeros in the fractional part.

Let me construct: 
- Let `s` = digits string (big-endian), length L.
- If scale >= L: integer part is "0", fractional part is (scale - L) zeros followed by s.
- Else: integer part is s[..L-scale], fractional part is s[L-scale..].

Let me implement:
```rust
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.neg {
            write!(f, "-")?;
        }
        let digits: String = self.significand.digits.iter().rev()
            .map(|d| (b'0' + d) as char).collect();
        let L = digits.len();
        if self.scale >= L {
            // e.g., 0.005
            let frac_len = self.scale - L;
            write!(f, "0.{}{}", "0".repeat(frac_len), digits)?;
        } else {
            let split = L - self.scale;
            let int_part = &digits[..split];
            let frac_part = &digits[split..];
            write!(f, "{}.{}", int_part, frac_part)?;
        }
    }
}
```

This should work. For 0.005: digits = "5", L = 1, scale = 3 >= 1. frac_len = 2. Output: "0.00" + "5" = "0.005". Correct.

For 123.45: digits = "12345", L = 5, scale = 2 < 5. split = 3. int_part = "123", frac_part = "45". Output: "123.45". Correct.

For 150: digits = "150", L = 3, scale = 0 < 3. split = 3. int_part = "150", frac_part = "". Output: "150.". Hmm, that's not ideal. Let me handle scale == 0 separately.

```rust
if self.scale == 0 {
    write!(f, "{}", digits)?;
} else if self.scale >= L {
    ...
} else {
    ...
}
```

For 150: scale = 0. Output: "150". Correct.

OK let me also implement Debug. Actually, let me just derive Debug or implement it simply. Let me implement Debug in terms of Display or just show the fields.

Let me now also think about whether I need `Clone` for Decimal. In the comparison, I avoid cloning by using references. In arithmetic, I consume `self` and `rhs` by value, so no cloning needed there. Let me check.

In `add_decimals`, I take `a: Decimal, b: Decimal` by value. I create `x, y` as references? No wait, let me re-examine.

Actually in my `add_decimals`, I wrote:
```rust
let (mut x, mut y) = if a.scale >= b.scale {
    (a, b)
} else {
    (b, a)
};
```
This moves `a`/`b` into `x`/`y`. Then I modify `y.significand`. That's fine, no cloning.

For `compare_decimals`, I take references and create `y_mag` temporary. Good.

So I might not need Clone. But let me add it anyway for safety, or avoid it. Let me avoid it to keep things simple, but BigUint needs Clone for mul_by_power_of_ten's `return self.clone()`. Let me derive Clone for BigUint.

Actually, `mul_by_power_of_ten` takes `&self` and returns a new BigUint. In the power==0 case, `return self.clone()`. I could avoid cloning by checking the caller. But it's easier to just derive Clone for BigUint. Let me do that.

Now let me also reconsider: the `Decimal` struct fields are private, so external code can't access them. The tests only use `try_from` and the operators. So I have freedom in the internal representation.

Let me also implement `FromStr` for convenience, though not required.

Let me write the complete code now.

```rust
use std::cmp::Ordering;
use std::fmt;

/// Type implementing arbitrary-precision decimal arithmetic
pub struct Decimal {
    neg: bool,
    significand: BigUint,
    scale: usize,
}

/// A non-negative big integer stored with decimal digits in little-endian order.
#[derive(Clone, Debug)]
struct BigUint {
    digits: Vec<u8>, // digits[0] is the least significant digit
}

impl BigUint {
    /// Construct from big-endian digit slice.
    fn from_be(digits_be: &[u8]) -> Self {
        let mut digits = Vec::with_capacity(digits_be.len());
        for &d in digits_be.iter().rev() {
            digits.push(d);
        }
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigUint { digits }
    }

    /// Returns true if the value is zero.
    fn is_zero(&self) -> bool {
        self.digits.len() == 1 && self.digits[0] == 0
    }

    /// Multiply by 10^power by appending `power` zero digits at the least significant end.
    fn mul_by_power_of_ten(&self, power: usize) -> BigUint {
        if power == 0 {
            return self.clone();
        }
        let mut digits = vec![0u8; power];
        digits.extend_from_slice(&self.digits);
        while digits.len() > 1 && *digits.last().unwrap() == 0 {
            digits.pop();
        }
        BigUint { digits }
    }

    /// Add two non-negative integers.
    fn add(&self, other: &BigUint) -> BigUint {
        let mut result = Vec::new();
        let mut carry = 0u16;
        let max_len = self.digits.len().max(other.digits.len());
        for i in 0..max_len {
            let a = self.digits.get(i).copied().unwrap_or(0) as u16;
            let b = other.digits.get(i).copied().unwrap_or(0) as u16;
            let sum = a + b + carry;
            result.push((sum % 10) as u8);
            carry = sum / 10;
        }
        if carry > 0 {
            result.push(carry as u8);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigUint { digits: result }
    }

    /// Subtract: returns self - other. Assumes self >= other.
    fn sub(&self, other: &BigUint) -> BigUint {
        let mut result = Vec::new();
        let mut borrow = 0i16;
        let max_len = self.digits.len().max(other.digits.len());
        for i in 0..max_len {
            let a = self.digits.get(i).copied().unwrap_or(0) as i16;
            let b = other.digits.get(i).copied().unwrap_or(0) as i16;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 10;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(diff as u8);
        }
        while result.len() > 1 && *result.last().unwrap() == 0 {
            result.pop();
        }
        BigUint { digits: result }
    }

    /// Multiply two non-negative integers.
    fn mul(&self, other: &BigUint) -> BigUint {
        if self.is_zero() || other.is_zero() {
            return BigUint { digits: vec![0] };
        }
        let mut result = vec![0u8; self.digits.len() + other.digits.len()];
        for (i, &a) in self.digits.iter().enumerate() {
            let mut carry = 0u16;
            for (j, &b) in other.digits.iter().enumerate() {
                let cur = result[i + j] as u16 + a as u16 * b as u16 + carry as u16;
                result[i + j] = (cur % 10) as u8;
                carry = cur / 10;
            }
            let mut k = i + other.digits.len();
            while carry > 0 {
                let cur = result[k] as u16 + carry as u16;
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

    /// Compare two non-negative integers.
   

Time is up. Stop thinking and write the final answer now.