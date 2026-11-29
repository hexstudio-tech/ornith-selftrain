Let me implement an arbitrary-precision `Decimal` class in Rust.

The key requirements:
1. Support `==`, `<`, `>`, `+`, `-`, `*` operators
2. Implement `PartialEq`, `PartialOrd`, `Add`, `Sub`, `Mul` (and optionally `Eq`, `Ord`)
3. `try_from(input: &str) -> Option<Decimal>` to create from string
4. Don't use bigdecimal crate

Let me think about the representation. I need to store a decimal number exactly. A common approach is to store the coefficient (as a big integer) and the scale (number of digits after the decimal point).

For arbitrary precision, I'll implement my own big integer arithmetic, or I could use a representation that handles the arithmetic.

Let me think about the structure:
- `sign`: bool or sign
- `digits`: the significant digits (as a big integer, e.g., a Vec<u32> or Vec<u8> in base 10 or base 10^9)
- `scale`: number of digits after the decimal point

Actually, let me use a simpler approach. I'll store the number as an integer coefficient times 10^(-scale).

So `Decimal = sign * coefficient * 10^(-scale)`.

For example, `123.45` = `12345 * 10^(-2)`, so coefficient = 12345, scale = 2.

For arithmetic, I need to align scales.

Let me think about the big integer. I'll implement a simple big integer using a Vec of u32 in base 10^9 (limbs), or I could just use Vec<u8> for decimal digits.

Actually, let me think about what operations I need:
- Addition/subtraction: align scales, then add/subtract coefficients
- Multiplication: multiply coefficients, add scales
- Comparison: align scales, then compare coefficients

For multiplication, the coefficient can grow, so I need arbitrary precision multiplication.

Let me implement a big integer internally. I'll use a Vec<u32> with base 10^9 representation, or maybe just implement using Vec<u8> with decimal digits.

Let me think about a clean design.

I'll create an internal `BigInt` type that stores:
- sign
- digits (Vec<u32> in base 10^9, little-endian)

And implement add, sub, mul, compare.

Then `Decimal` stores:
- sign
- coefficient (BigInt)
- scale (usize)

Actually, let me reconsider. Since we only need exact decimal arithmetic, maybe I can work directly with decimal digits.

Let me use a representation where I store the number as a string of digits plus a scale.

Hmm, let me just implement a big integer with base 10^9.

Let me write the code.

```rust
pub struct Decimal {
    sign: i8, // -1, 0, or 1
    coeff: Vec<u32>, // base 10^9 limbs, little-endian, no leading zeros
    scale: usize,
}
```

Wait, but the coefficient is always non-negative (sign stored separately). Let me store the absolute value of coefficient in `coeff`.

Let me implement helper functions.

Actually, let me think about this more carefully. Let me implement a `BigInt` struct for the coefficient.

```rust
struct BigInt {
    // digits in base 10^9, little-endian
    digits: Vec<u32>,
}
```

With methods:
- `from_decimal_digits(digits: &[u8]) -> BigInt` — construct from a slice of decimal digits (e.g., "12345" -> [1,2,3,4,5])
- `add(&self, other: &BigInt) -> BigInt`
- `sub(&self, other: &BigInt) -> BigInt`
- `mul(&self, other: &BigInt) -> BigInt`
- `cmp(&self, other: &BigInt) -> Ordering`
- normalization (remove leading zero limbs)

Let me use base 10^9 = 1_000_000_000. This fits well since 10^9 < 2^30, and multiplying two such numbers gives up to (10^9)^2 = 10^18 < 2^63 (u64 max ~1.8e19). So u64 products work.

Let me write the BigInt:

```rust
const BASE: u64 = 1_000_000_000;

struct BigInt {
    // little-endian, base BASE, no leading zero limbs (except value 0 = [0])
    digits: Vec<u64>,
}

impl BigInt {
    fn is_zero(&self) -> bool {
        self.digits.is_empty() || self.digits.iter().all(|&d| d == 0)
    }

    fn normalize(&mut self) {
        while self.digits.len() > 1 && *self.digits.last().unwrap() == 0 {
            self.digits.pop();
        }
    }
    ...
}
```

Hmm, let me think about the construction from decimal digits.

```rust
fn from_decimal_digits(digits: &[u8]) -> BigInt {
    let mut result = BigInt { digits: vec![] };
    for &d in digits {
        // result = result * 10 + d
        result.mul_by_u64(10);
        result.add_by_u64(d as u64);
    }
    result
}
```

Where:
```rust
fn mul_by_u64(&mut self, mut m: u64) {
    let mut carry: u64 = 0;
    for d in &mut self.digits {
        let prod = *d as u64 * m + carry;
        *d = prod % BASE;
        carry = prod / BASE;
    }
    while carry > 0 {
        self.digits.push(carry % BASE);
        carry /= BASE;
    }
}

fn add_by_u64(&mut self, mut a: u64) {
    let mut carry = a;
    let mut i = 0;
    while carry > 0 {
        if i >= self.digits.len() {
            self.digits.push(0);
        }
        let sum = self.digits[i] as u64 + carry;
        self.digits[i] = sum % BASE;
        carry = sum / BASE;
        i += 1;
    }
}
```

Wait, but `add_by_u64` after `mul_by_u64` — the value added is < 10, and carry logic works.

Actually let me combine: to build from digits, I can do `result.digits = result.digits * 10 + d`. Let me just use mul_by_u64 then add_by_u64.

Now addition of two BigInts:

```rust
fn add(&self, other: &BigInt) -> BigInt {
    let mut result = BigInt { digits: Vec::with_capacity(self.digits.len().max(other.digits.len())) };
    let mut carry: u64 = 0;
    let mut i = 0;
    let n = self.digits.len().max(other.digits.len());
    while i < n {
        let a = *self.digits.get(i).unwrap_or(&0);
        let b = *other.digits.get(i).unwrap_or(&0);
        let sum = a + b + carry;
        result.digits.push(sum % BASE);
        carry = sum / BASE;
        i += 1;
    }
    if carry > 0 {
        result.digits.push(carry);
    }
    result
}
```

Subtraction (assuming self >= other, both non-negative):

```rust
fn sub(&self, other: &BigInt) -> BigInt {
    // assumes self >= other
    let mut result = BigInt { digits: Vec::with_capacity(self.digits.len()) };
    let mut borrow = 0;
    let mut i = 0;
    while i < self.digits.len() {
        let a = self.digits[i] as u64;
        let b = *other.digits.get(i).unwrap_or(&0);
        let mut diff = a - b - borrow;
        if a < b + borrow {
            diff += BASE;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.digits.push(diff);
        i += 1;
    }
    result.normalize();
    result
}
```

Wait, I need to be careful. `a - b - borrow` could underflow. Let me use i64 or check.

```rust
fn sub(&self, other: &BigInt) -> BigInt {
    let mut result = BigInt { digits: Vec::with_capacity(self.digits.len()) };
    let mut borrow: i64 = 0;
    let mut i = 0;
    while i < self.digits.len() {
        let a = self.digits[i] as i64;
        let b = *other.digits.get(i).unwrap_or(&0) as i64;
        let diff = a - b - borrow;
        if diff < 0 {
            let diff = diff + BASE as i64;
            result.digits.push(diff as u64);
            borrow = 1;
        } else {
            result.digits.push(diff as u64);
            borrow = 0;
        }
        i += 1;
    }
    result.normalize();
    result
}
```

Multiplication:

```rust
fn mul(&self, other: &BigInt) -> BigInt {
    let mut result = BigInt { digits: vec![0; self.digits.len() + other.digits.len()] };
    for (i, &a) in self.digits.iter().enumerate() {
        let mut carry: u64 = 0;
        for (j, &b) in other.digits.iter().enumerate() {
            let prod = a as u64 * b as u64 + result.digits[i + j] + carry;
            result.digits[i + j] = prod % BASE;
            carry = prod / BASE;
        }
        if carry > 0 {
            result.digits[i + other.digits.len()] += carry;
        }
    }
    result.normalize();
    result
}
```

Wait, `result.digits[i + other.digits.len()] += carry` — this could overflow if that position already has data? Actually after processing, the max index written is i + (other.len()-1) for the mod, and carry goes to i + other.len(). Since result has self.len() + other.len() positions, indices 0..(self.len()+other.len()-1). The max i is self.len()-1, so i + other.len() = self.len()-1 + other.len() which is the last valid index. Good. And adding carry there: since each position holds < BASE, and carry < BASE (because a*b < BASE^2, plus result digit < BASE, plus carry < BASE, so prod < BASE^2 + 2*BASE < ... hmm). Let me verify carry < BASE.

prod = a*b + result[i+j] + carry. a, b < BASE. So a*b < BASE^2. result[i+j] < BASE, carry < BASE (inductively). So prod < BASE^2 + 2*BASE. prod/BASE < BASE + 2. Hmm, that gives carry could be up to BASE + 1? Let me reconsider.

Actually, let me reconsider. carry starts at 0. At each step, prod = a*b + result[i+j] + carry. If carry < BASE before, then prod < BASE*BASE + BASE + BASE = BASE^2 + 2*BASE. prod / BASE < BASE + 2. So new carry < BASE + 2. This is a problem because it grows.

Hmm wait, let me reconsider. Actually the issue is that a*b can be up to (BASE-1)^2 ≈ BASE^2 - 2*BASE + 1. Adding result digit (< BASE) and carry. If carry is bounded by BASE, then prod < BASE^2 - 2BASE + 1 + BASE + BASE = BASE^2 + 1. So prod/BASE < BASE + 1/BASE, so carry <= BASE. Hmm, so carry <= BASE exactly. That means the final `result.digits[i + other.len()] += carry` could make that position = BASE, which would be a problem for normalization (it expects < BASE).

Wait, let me reconsider. Let me bound more carefully.

Claim: during the inner loop, carry < BASE always.

Base case: carry = 0 < BASE. ✓

Inductive step: Suppose carry < BASE. Then prod = a*b + result[i+j] + carry where a, b < BASE, result[i+j] < BASE, carry < BASE.

prod < (BASE-1)*(BASE-1) + (BASE-1) + (BASE-1) = BASE^2 - 2BASE + 1 + 2BASE - 2 = BASE^2 - 1.

So prod < BASE^2, thus carry_new = prod / BASE < BASE. ✓

Great, so carry < BASE always. Then result[i+j] after = prod % BASE < BASE. And the final carry addition: result[i + other.len()] += carry where carry < BASE. But result[i+other.len()] might already be nonzero from a previous outer iteration.

Hmm, actually the standard multiplication algorithm: for each i (digit of first number), we multiply all digits of second number and add to result starting at position i. The position i + other.len() is where the final carry goes. Is it possible that position i + other.len() was already written by a previous iteration?

Position p = i + other.len(). Previous outer iterations j < i write to positions j + 0 .. j + other.len() - 1 + carry to j + other.len(). For j < i, max position written (with carry) is j + other.len() <= i - 1 + other.len() < i + other.len() = p. So position p is not yet written by previous iterations. Wait, j + other.len() for j = i-1 is i - 1 + other.len() = p - 1. And the carry goes to j + other.len(), so for j = i-1, carry goes to i-1+other.len() = p-1. So position p is never written before iteration i's carry. Good. So result[p] = 0 before, and += carry gives carry < BASE. Good.

Actually wait, I need to double check. In iteration i, the inner loop writes result[i+j] for j = 0..other.len()-1, and then carry goes to result[i + other.len()]. For j ranging 0..other.len()-1, i+j ranges i..i+other.len()-1. The carry goes to i+other.len(). So in iteration i, positions i..i+other.len() are written. In iteration i-1, positions i-1..i-1+other.len()-1 = i-1..i+other.len()-2 are written, plus carry to i-1+other.len() = i+other.len()-1. So the union covers up to i+other.len()-1. Position i+other.len() is first written in iteration i. Good, confirmed result[p] starts at 0.

So multiplication is fine.

Now comparison:

```rust
fn cmp(&self, other: &BigInt) -> Ordering {
    self.normalize();
    other.normalize();
    if self.digits.len() != other.digits.len() {
        return self.digits.len().cmp(&other.digits.len());
    }
    for i in (0..self.digits.len()).rev() {
        if self.digits[i] != other.digits[i] {
            return self.digits[i].cmp(&other.digits[i]);
        }
    }
    Ordering::Equal
}
```

Now the Decimal.

```rust
pub struct Decimal {
    sign: i8, // -1, 0, or 1
    coeff: BigInt,
    scale: usize,
}
```

`try_from`: parse the string.

Format: optional sign, digits, optional decimal point, more digits.

Examples: "0.1", "123.45", "-1.5", "100", ".5", "0.001", maybe "1e2"? The problem says arbitrary-precision decimal, and tests likely include things like "0.1", "0.2", "0.3", "1.0000000000000001", etc. Let me handle optional exponent? The classic exercism decimal tests... Let me recall.

The exercism "decimal" exercise tests. Let me recall the test cases:
- `Decimal::try_from("0.1")` should be `Some(...)`
- `0.1 + 0.2 == 0.3`
- Various arithmetic tests.

I think the input format is just plain decimal numbers, possibly with a sign, decimal point, and digits. Let me not support exponent to keep it simple, but maybe I should. Let me check typical exercism tests.

Actually, the standard exercism decimal tests (from the problem description) include:
```rust
#[test]
fn add_one_decimal() {
    let a = Decimal::try_from("1.00000000000000001");
    ...
}
```

Hmm, I'm not 100% sure of the exact tests. Let me just implement a robust parser that handles:
- optional leading '+' or '-'
- integer part (optional, could be empty)
- optional '.' 
- fractional part (optional, could be empty)

Let me not handle exponents for now, but I could add support. Let me handle the basic case robustly.

Actually, let me reconsider — the exercism test suite for decimal. Let me recall it. I believe the tests are:

```rust
fn decimal_try_from() {
    assert!(Decimal::try_from("0.1").is_some());
    assert!(Decimal::try_from("0.0000000000000000000001").is_some());
    assert!(Decimal::try_from("987654321234567890123456789").is_some());
    assert!(Decimal::try_from("123.456789012345678901234567890").is_some());
    assert!(Decimal::try_from("-1.5").is_some());
    assert!(Decimal::try_from("+0.0").is_some());
    assert!(Decimal::try_from("").is_none());
    assert!(Decimal::try_from("abc").is_none());
    ...
}
```

And arithmetic tests. Let me just implement the parser to handle sign, integer part, decimal point, fractional part. Return None if invalid (empty, non-numeric, multiple dots, etc.).

Let me write the parser:

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut sign: i8 = 1;
    let mut idx = 0;
    if bytes[idx] == b'+' {
        idx += 1;
    } else if bytes[idx] == b'-' {
        sign = -1;
        idx += 1;
    }
    if idx >= bytes.len() {
        return None;
    }
    // Now parse digits and optional decimal point
    let mut int_digits: Vec<u8> = Vec::new();
    let mut frac_digits: Vec<u8> = Vec::new();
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
            if !seen_dot {
                int_digits.push(c);
            } else {
                frac_digits.push(c);
            }
            idx += 1;
        } else {
            return None;
        }
    }
    if !any_digit {
        return None;
    }
    // Combine into coefficient digits
    let mut coeff_digits: Vec<u8> = Vec::with_capacity(int_digits.len() + frac_digits.len());
    coeff_digits.extend_from_slice(&int_digits);
    coeff_digits.extend_from_slice(&frac_digits);
    // scale = number of fractional digits
    let scale = frac_digits.len();
    // Trim leading zeros from coeff_digits (but keep at least one)
    // Actually normalize later in BigInt construction; but leading zeros are fine, they just add limbs.
    // Let's trim leading zeros for cleanliness.
    let mut start = 0;
    while start < coeff_digits.len() - 1 && coeff_digits[start] == b'0' {
        start += 1;
    }
    let coeff_digits = &coeff_digits[start..];
    // Trim trailing zeros from frac_digits to reduce scale? Optional. Let's not, to keep exactness. Actually trailing zeros don't affect value. Let me trim them to normalize scale.
    // Actually, let me keep it simple and not trim trailing zeros; but normalization of scale helps comparison. Let me trim trailing zeros from frac_digits.
    ...
}
```

Hmm, let me think about whether to trim trailing zeros. Trailing zeros in the fractional part don't change the value but increase scale. For comparison, I align scales, so it doesn't matter for correctness, but trimming reduces size. Let me trim trailing zeros to normalize.

Actually, let me trim trailing zeros from the combined coefficient and reduce scale accordingly.

Let me reconsider: coeff_digits = int_digits ++ frac_digits. scale = frac_digits.len(). If I trim trailing zeros from coeff_digits, I should reduce scale by the number trimmed.

```rust
// trim trailing zeros
let mut end = coeff_digits.len();
while end > start && coeff_digits[end - 1] == b'0' {
    end -= 1;
}
// now significant digits are coeff_digits[start..end], scale reduced by (end - original_end)... 
```

Wait, this is getting complicated. Let me just trim trailing zeros from frac_digits before combining.

```rust
// trim trailing zeros from frac_digits
let mut fend = frac_digits.len();
while fend > 0 && frac_digits[fend - 1] == b'0' {
    fend -= 1;
}
let frac_digits = &frac_digits[..fend];
let scale = frac_digits.len();
```

Then combine int_digits + frac_digits, trim leading zeros.

OK let me just write it cleanly.

Now for construction:
```rust
let coeff = BigInt::from_decimal_digits(coeff_digits);
Decimal { sign, coeff, scale }
```

But wait, if all digits are zero (e.g., "0.0"), sign should be 0 (or we keep +1 but coeff is zero). Let me normalize sign to 0 when coeff is zero. Actually, for equality and comparison, sign of zero doesn't matter as long as it's consistent. But "-0.0" vs "0.0" should be equal. Let me set sign = 0 if coeff.is_zero().

Now let me implement the operations.

**Addition**: `Decimal + Decimal`.

I need to align scales. `a = a_sign * a_coeff * 10^(-a_scale)`, `b = b_sign * b_coeff * 10^(-b_scale)`.

To add, bring to common scale = max(a_scale, b_scale). Multiply the one with smaller scale by 10^(diff).

```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        // align scales
        let (mut c1, mut s1) = (self.coeff, self.scale);
        let (mut c2, mut s2) = (rhs.coeff, rhs.scale);
        if s1 > s2 {
            // multiply c2 by 10^(s1 - s2)
            c2 = mul_pow10(c2, s1 - s2);
            s2 = s1;
        } else if s2 > s1 {
            c1 = mul_pow10(c1, s2 - s1);
            s1 = s2;
        }
        // now same scale s1 == s2
        // add with signs
        let result = add_with_signs(self.sign, c1, rhs.sign, c2);
        Decimal { sign: result.sign, coeff: result.coeff, scale: s1 }
    }
}
```

Where `mul_pow10(coeff, n)` multiplies the big int by 10^n. I can implement this by shifting limbs... Actually easier: multiply by 10 n times, but that's slow for large n. Alternatively, precompute 10^n as a BigInt and multiply. Or implement a function that multiplies a BigInt by 10^n directly.

Multiplying by 10^n: I can do it by repeated multiplication, but for large n (like scale differences up to thousands), it's O(n * limbs). That's acceptable but let me do it more efficiently.

Actually, multiplying a BigInt by 10^n is like multiplying by 10^n. I can compute 10^n in base 10^9 and do a full multiplication. Or, since 10^9 = 2^9 * 5^9... hmm. Let me just do repeated multiplication by 10, or better, multiply by chunks.

Actually, the simplest correct approach: implement `mul_pow10` by doing the multiplication in base 10 digits... no.

Let me just multiply by 10 repeatedly but that could be slow. Alternatively, I can shift: multiplying by 10^n in base 10^9. Since 10^9 and 10 are not powers of each other nicely... 

Hmm, let me think. 10^n. Let me write n = 9*q + r. Then 10^n = 10^(9q) * 10^r =

Time is up. Stop thinking and write the final answer now.