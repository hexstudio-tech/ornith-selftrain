The task is to implement an arbitrary-precision `Decimal` class in Rust. Let me think about the design.

We need to implement:
- `Decimal` struct
- `Decimal::try_from(input: &str) -> Option<Decimal>`
- `PartialEq`, `PartialOrd`, `Eq`, `Ord`, `Add`, `Sub`, `Mul`
- Also probably `FromStr` since tests might use `.parse()`

Let me think about the internal representation. A decimal number can be represented as a mantissa (arbitrary precision integer) and a scale (number of digits after the decimal point).

For example:
- `1.23` = `123 * 10^-2`, so mantissa = 123, scale = 2
- `-0.001` = `-1 * 10^-3`, so mantissa = -1, scale = 3
- `100` = `100 * 10^0`, so mantissa = 100, scale = 0

For arbitrary precision, we need big integers. We can't use the `bigdecimal` crate, but we could potentially use a custom big integer implementation or just use `Vec<u8>` or something. Actually, let me think - we can implement our own big integer arithmetic, or we could use a simpler approach.

Actually, the cleanest way without external dependencies is to implement a simple big integer. But that's a lot of work. Let me think about whether there's a simpler approach.

Hmm, one approach: store the number as a string of digits plus a sign plus scale. Then implement arithmetic directly on digit strings.

Actually, let me think about using a big integer represented as a `Vec<u64>` in little-endian, implementing addition, subtraction, multiplication, and comparison. That's the cleanest.

Let me design a `BigInt`-like internal type. Actually, I'll just implement the arithmetic directly on the Decimal using a big integer representation.

Let me define the internal representation:

```rust
pub struct Decimal {
    sign: bool,        // false for positive, true for negative
    digits: Vec<u8>,   // decimal digits, big-endian (digits[0] is most significant)
    scale: usize,      // number of digits after the decimal point
}
```

Wait, but I need to handle arbitrary precision. Let me think about how to do arithmetic.

Actually, let me reconsider. Let me use a big integer internally. I'll represent the mantissa as a big integer. Let me implement a simple big integer using `Vec<u8>` where each element is a decimal digit, stored little-endian (least significant first) for easier arithmetic.

Actually, let me think about the operations needed:
1. Parse from string
2. Compare (equal, less than, etc.)
3. Add, Sub, Mul

For comparison: normalize both decimals to the same scale, then compare mantissas.

For addition/subtraction: normalize to the same scale, then add/subtract mantissas.

For multiplication: multiply mantissas, add scales.

The tricky part is big integer arithmetic. Let me implement a helper for big integer operations on digit vectors.

Let me define an internal representation using `Vec<u8>` for the absolute value of the mantissa, little-endian (index 0 = least significant digit).

Actually, let me think about this more carefully. Let me store:
- `sign: bool` (true = negative)
- `mantissa: Vec<u8>` (little-endian, absolute value, no leading zeros, empty = zero)
- `scale: usize` (number of fractional digits)

Wait, but for the scale, if I have mantissa 123 and scale 2, that's 1.23. Good.

Hmm, but there's ambiguity: 1.23 could be mantissa=123, scale=2, or mantissa=1230, scale=3. I should normalize to have a canonical form. Let me normalize by removing trailing zeros from the mantissa and reducing the scale accordingly. So 1.230 → mantissa=123, scale=2. And 100 → mantissa=1, scale=-2? No, scale can't be negative in my representation.

Let me reconsider. Maybe I should allow the number to be represented as `mantissa * 10^scale` where scale can be negative (integer part) or positive (fractional part).

Hmm, let me think again. Let me define:
- value = mantissa * 10^(-scale) where scale >= 0 is the number of fractional digits.

So 1.23: mantissa=123, scale=2, value = 123 * 10^-2 = 1.23. Good.
100: mantissa=1, scale=-2? No.

Let me instead allow scale to be any integer: value = mantissa * 10^scale.
1.23: mantissa=123, scale=-2.
100: mantissa=1, scale=2.

Hmm, that's a bit awkward too. Let me think about the standard approach.

Actually the cleanest is: value = mantissa / 10^scale where scale >= 0.
- 1.23: mantissa=123, scale=2
- 100: mantissa=100, scale=0
- 0.001: mantissa=1, scale=3

To add two numbers with different scales, bring them to the same scale by multiplying the mantissa by appropriate power of 10.

E.g., 1.23 (mantissa=123, scale=2) + 0.001 (mantissa=1, scale=3):
Common scale = 3. 1.23 → mantissa=1230, scale=3. 0.001 → mantissa=1, scale=3. Sum = 1231, scale=3 = 1.231. 

For multiplication: 1.23 * 0.001 = (123/100) * (1/1000) = 123/100000 = 0.00123. mantissa=123, scale=5. So scale adds.

OK so let me use: value = mantissa * 10^(-scale), scale >= 0.

Now for big integer arithmetic, I need:
- Compare two big integers (absolute values)
- Add two big integers
- Subtract two big integers (assuming first >= second, or handle sign)
- Multiply two big integers
- Multiply/divide by powers of 10 (shift digits)

Let me represent the big integer as `Vec<u8>` little-endian (index 0 = least significant). Each element is a single decimal digit (0-9). This makes multiplication by 10 easy (append 0), and division by 10 easy (remove last element).

Wait, but for multiplication, single-digit-by-single-digit with carry works but full multiplication is more complex. Let me think.

Actually, for multiplication of two big numbers, I can do the standard long multiplication. But that requires handling multi-digit intermediate products. Let me use a base that avoids overflow, or just do digit-by-digit.

Let me use base 10^9 (each u32 or u64 holds up to 9 decimal digits) for efficiency, but that complicates the "multiply by 10" operation. Actually, for simplicity and correctness, let me just use base 10 with digits stored as u8.

Hmm, but that could be slow for very large numbers. But correctness first. Let me think about what the tests need. The tests probably test reasonable precision. Let me use base 10 digits for simplicity, or maybe I'll use a u64-based approach.

Actually, let me reconsider the whole design. Let me use a cleaner approach: represent the mantissa as a `Vec<u64>` in base 10^9 (each limb holds 9 decimal digits), little-endian. This is efficient and standard.

But then operations become more complex. Let me weigh:
- Digit-by-digit (base 10): simpler code, potentially slower.
- Base 10^9: more complex code, faster.

For an exercise, correctness matters most. Let me go with base 10 digits stored as u8, little-endian. Actually wait, let me reconsider — I want to keep the code manageable and correct.

Let me think about implementing big integer operations on `Vec<u8>` (little-endian, base 10):

**Compare** (a, b as absolute big ints):
Compare lengths (after trimming leading zeros which are at the end of the little-endian vector). The longer one is bigger. If same length, compare from most significant digit.

**Add** (a + b):
Standard addition with carry.

**Subtract** (a - b, assuming a >= b):
Standard subtraction with borrow.

**Multiply** (a * b):
Long multiplication. For each digit of b, multiply a by that digit and add shifted.

**Multiply by 10^k**: append k zeros (shift left).

**Divide by 10^k** (for normalization, when scale reduces): remove k least significant digits. This is exact if we ensure the digits removed are zero. Actually, for normalization, I remove trailing zeros from the mantissa and reduce scale. Let me handle that separately.

Hmm, let me reconsider normalization. After computing a result, I want canonical form:
- Remove trailing zeros from mantissa (which are the least significant digits, i.e., at the end of the little-endian vector).
- For each trailing zero removed, reduce scale by 1.
- If mantissa becomes empty (zero), set sign to positive, scale to 0.

Wait, in little-endian, the least significant digits are at the end of the vector. Trailing zeros in the number = zeros at the end of the vector. So I pop from the back.

E.g., mantissa = [3, 2, 1] (little-endian) = 123, scale = 2. If I had mantissa = [0, 3, 2, 1] = 1230, scale = 2, that represents 123.0. Normalize: pop the 0, scale becomes 1, mantissa = [3, 2, 1] = 123, scale = 2. 

Let me now think about parsing.

Parse from string:
- Handle optional leading '+' or '-'.
- Handle optional leading/trailing whitespace? Probably trim. Let me trim.
- The string is like `[-]digits[.digits]`.
- If there's a '.', the part after it gives the scale.
- Combine integer and fractional parts into the mantissa.

E.g., "-1.23": sign negative, integer part "1", fractional part "23". Mantissa digits = "1" + "23" = "123", little-endian [3,2,1], scale = 2.

Handle empty integer part (e.g., ".5"): integer part empty, mantissa = "5", scale = 1 = 0.5.
Handle empty fractional part (e.g., "1."): mantissa = "1", scale = 0.

Handle "0", "0.0", "-0": value zero. Sign should be normalized to positive (or handle -0 as 0).

Validate: reject strings with invalid characters, multiple dots, empty mantissa, etc. Return None for invalid.

Let me also consider scientific notation? The problem says "arbitrary-precision decimal", probably just plain decimal notation. Let me not support scientific notation unless needed. Actually, let me check - typical exercism tests for Decimal don't use scientific notation. Let me support plain decimal.

Now let me think about the traits.

`FromStr`:
```rust
impl FromStr for Decimal {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::try_from(s)
    }
}
```

Actually, the test might use `Decimal::try_from` directly, or `.parse()`. Let me implement both. The signature given is `try_from(input: &str) -> Option<Decimal>`. Note this is not the standard `TryFrom` trait (which takes `Self` by value). It's a custom associated function. So I'll implement it as an associated function.

Let me now write the code.

```rust
use std::str::FromStr;

pub struct Decimal {
    sign: bool,        // true = negative
    digits: Vec<u8>,   // little-endian base-10 digits of |mantissa|, no leading zeros, empty = zero
    scale: usize,      // number of fractional digits; value = mantissa * 10^(-scale)
}

impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let s = input.trim();
        if s.is_empty() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut idx = 0;
        let mut sign = false;
        match bytes[idx] {
            b'+' => idx += 1,
            b'-' => { sign = true; idx += 1; }
            _ => {}
        }
        if idx >= bytes.len() {
            return None;
        }
        
        // Parse integer part
        let mut int_start = idx;
        while idx < bytes.len() && bytes[idx] == b'.' {
            // dot right after int part start means empty int part
            break;
        }
        // Actually let me handle dot detection differently.
        ...
    }
}
```

Let me restructure parsing more carefully.

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut sign = false;
    match bytes[i] {
        b'+' => i += 1,
        b'-' => { sign = true; i += 1; }
        _ => {}
    }
    
    let mut digits: Vec<u8> = Vec::new(); // will store all significant digits as u8 (0-9)
    let mut scale = 0usize;
    let mut dot_seen = false;
    let mut any_digit = false;
    
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'.' {
            if dot_seen {
                return None; // second dot
            }
            dot_seen = true;
            i += 1;
        } else if b.is_ascii_digit() {
            any_digit = true;
            digits.push(b - b'0');
            if dot_seen {
                scale += 1;
            }
            i += 1;
        } else {
            return None; // invalid char
        }
    }
    
    if !any_digit {
        return None; // no digits, e.g. "abc" or "." or "-"
    }
    
    // Now digits contains all significant digits, big-endian order (first pushed = most significant)
    // scale = number of fractional digits
    
    // Normalize: trim trailing zeros (least significant digits at end of vec)
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
        scale -= 1;
    }
    
    // If value is zero
    if digits.len() == 1 && digits[0] == 0 {
        return Some(Decimal { sign: false, digits: vec![0], scale: 0 });
    }
    
    // Convert to little-endian
    digits.reverse();
    
    Some(Decimal { sign, digits, scale })
}
```

Wait, there's an issue with trailing zero trimming and scale. Let me reconsider.

digits is big-endian: digits[0] is most significant. The least significant digit is digits[len-1]. Trailing zeros (in the number) are at the end of the vector. So popping from the end removes least significant zeros. Good. Each pop reduces scale by 1. Good.

But wait, I need to be careful: after reversing to little-endian, the "end of vector" becomes the most significant. Let me do the trimming before reversing.

Actually let me reconsider the whole flow. Let me keep digits big-endian throughout parsing, trim trailing zeros, then reverse to little-endian at the end.

Let me trace: "1.230"
- digits = [1, 2, 3, 0], scale = 3
- trim: last is 0, pop → digits=[1,2,3], scale=2. last is 3, stop.
- not zero.
- reverse → [3,2,1]
- Result: sign=false, digits=[3,2,1], scale=2 → 123 * 10^-2 = 1.23. Correct.

"100":
- digits = [1, 0, 0], scale = 0
- trim: last is 0, pop → [1,0], scale=-1. Uh oh, scale becomes negative!

Problem. The issue: when the integer part has trailing zeros, trimming them would make scale negative. I shouldn't trim zeros that are part of the integer representation.

Hmm, so normalization should only reduce scale down to 0, not below. Let me reconsider.

Actually, the value is mantissa * 10^(-scale). For "100", mantissa=100, scale=0. If I trim a zero, mantissa=10, scale=-1, value = 10 * 10^1 = 100. Still correct value, but scale is negative which I don't want.

So I should only trim while scale > 0. Let me change the condition: `while scale > 0 && digits.len() > 1 && last == 0`.

"100": scale=0, so no trimming. mantissa=100, scale=0. Good.
"1.230": scale=3, trim zeros → scale=2, mantissa=123. Good.
"10.0": digits=[1,0,0], scale=1. trim: last=0, scale>0 → pop, scale=0, digits=[1,0]. last=0 but scale=0, stop. mantissa=10, scale=0 = 10. Correct.

Good. But wait, there's still the zero check. Let me reconsider "0.0":
- digits=[0,0], scale=1.
- trim: scale>0, last=0, len>1 → pop, scale=0, digits=[0]. last=0, scale=0, stop.
- digits=[0], so value is zero → return sign:false, digits=[0], scale=0.

Good.

"0": digits=[0], scale=0. Not trimmed (len==1). digits[0]==0 → zero. Good.

"-0": sign=true, digits=[0], scale=0 → normalized to zero, sign=false. Good (we treat -0 as 0).

Now, one concern: when I trim and digits becomes [0] with scale 0, that's fine. But what if digits is like [0, 0, 5]? That can't happen because leading zeros... wait, can leading zeros happen? E.g., "00.5"? digits=[0,0,5], scale=1. Trim: last=5, stop immediately. So digits=[0,0,5], scale=1. That represents 005 * 10^-1 = 5 * 0.1 = 0.5. Correct value. But it's not canonical — leading zeros in mantissa. Hmm.

Actually, leading zeros don't affect the value, but they make the representation non-canonical, which could cause equality issues if two different parses produce different leading-zero representations of the same value. But since parsing is deterministic, "00.5" always gives [0,0,5]. And "0.5" gives [0,5]. These are different representations but... wait, are they equal?

00.5 = 0.5. But my representation would have digits=[0,0,5] vs [0,5]. When I compare, I need to handle leading zeros. Let me make comparison robust to leading zeros, OR normalize away leading zeros during parsing.

Let me normalize away leading zeros during parsing. After collecting digits, remove leading zeros (from the front of the big-endian vector), and adjust scale accordingly.

Wait, removing leading zeros: "00.5" → remove two leading zeros → digits=[5], but then scale needs adjustment. Original: 005 * 10^-1. Removing leading zeros: 5 * 10^-(1+2) = 5 * 10^-3? No wait.

00.5 = 0.5. The digits "005" represent the number 5 (ignoring leading zeros). But the scale accounts for position. Hmm, let me think.

The value is: (all digits as integer) * 10^(-scale). For "00.5": digits as integer = 005 = 5, scale = 1, value = 5 * 10^-1 = 0.5. For "0.5": digits = 05 = 5, scale=1, value = 0.5. Same.

So leading zeros in the integer part don't change the value as long as we treat the digit string as an integer. "005" as integer is 5. So if I strip leading zeros from the digit string, I get "5", and value = 5 * 10^-1 = 0.5. Correct!

Wait, so stripping leading zeros from the big-endian digit vector is fine and doesn't require scale adjustment, because leading zeros don't contribute to the integer value.

Let me verify: "005" as integer = 5. Strip leading zeros → "5" = 5. Same integer. Value = 5 * 10^-scale. Same. 

But careful with all-zeros: "00" → integer 0. Strip leading zeros → "" (empty). Need to handle: if empty after stripping, it's zero, represent as [0], scale 0.

So let me add leading-zero stripping:
```rust
// strip leading zeros (big-endian front)
while digits.len() > 1 && digits[0] == 0 {
    digits.remove(0);
}
```
This is O(n^2) but fine for reasonable sizes. Or I can track an offset. Let me just do it simply.

Then trailing zero trimming (with scale>0 condition), then reverse.

Hmm wait, but actually order matters. Let me think: should I strip leading zeros before or after trailing zeros? They're independent, so order doesn't matter for the result. Let me strip leading zeros first, then trailing zeros.

Actually, let me reconsider. Let me just strip leading zeros, then handle trailing zeros. Let me rewrite:

```rust
// strip leading zeros
while digits.len() > 1 && digits[0] == 0 {
    digits.remove(0);
}
// strip trailing zeros (only reducing scale, not below 0)
while scale > 0 && digits.len() > 1 && *digits.last().unwrap() == 0 {
    digits.pop();
    scale -= 1;
}
// zero check
if digits[0] == 0 {  // now digits[0] is the only digit if it's zero, or represents zero
    return Some(Decimal { sign: false, digits: vec![0], scale: 0 });
}
digits.reverse();
```

Wait, after stripping leading zeros, if the number is zero, digits = [0]. Then trailing zero loop: scale>0? For "0.0", digits=[0,0]→strip leading: len>1 and digits[0]==0 → remove → digits=[0], scale=1. Now len==1, stop. Then digits[0]==0 → zero. Good.

Hmm wait, for "0.0": let me re-trace. digits=[0,0], scale=1. Strip leading: digits.len()=2>1 and digits[0]==0 → remove(0) → digits=[0], scale=1. Now digits.len()=1, stop. digits[0]==0 → return zero. Good.

For "00.50": digits=[0,0,5,0], scale=2. Strip leading: remove 0 → [0,5,0], remove 0 → [5,0]. Now digits=[5,0], scale=2. Trailing: scale>0, len>1, last=0 → pop → [5], scale=1. last... len==1 stop. digits=[5], scale=1 → 0.5. Correct!

OK this works. Let me now think about arithmetic.

**Common scale for add/sub**: Given two decimals a and b, I want to represent both with the same scale. Let max_scale = max(a.scale, b.scale). Multiply the one with smaller scale by 10^(max_scale - its_scale).

To multiply mantissa by 10^k: append k zeros to the little-endian vector (shift left). E.g., [3,2,1] (123) * 10 = [3,2,1,0] (1230).

**Addition** (a + b):
- If signs same: add magnitudes, keep sign.
- If signs differ: subtract smaller magnitude from larger, sign of larger magnitude.
- Need common scale.

**Subtraction** (a - b):
- a - b = a + (-b). Negate b's sign, then add.

**Multiplication** (a * b):
- sign = a.sign XOR b.sign
- mantissa = a.mantissa * b.mantissa (big int multiply)
- scale = a.scale + b.scale
- normalize.

Let me implement big int operations on little-endian `Vec<u8>` (base 10).

**cmp_abs(a, b)**: compare absolute values.
```rust
fn cmp_abs(a: &[u8], b: &[u8]) -> Ordering {
    // a, b little-endian, no leading zeros (leading zeros = at end of vec)
    // trim to remove any leading zeros (trailing in vec)
    let la = trim_leading(a); // returns length of significant part
    let lb = trim_leading(b);
    if la != lb {
        return if la > lb { Ordering::Greater } else { Ordering::Less };
    }
    // compare from most significant
    for i in 0..la {
        let ad = a[la - 1 - i];
        let bd = b[lb - 1 - i];
        if ad != bd {
            return if ad > bd { Ordering::Greater } else { Ordering::Less };
        }
    }
    Ordering::Equal
}
```

Hmm, but my mantissa should already have no leading zeros (after normalization). Let me ensure that. Actually after parsing and after each operation I normalize. But intermediate operations... Let me be careful to keep mantissas normalized (no leading zeros). I'll add a normalize function.

Let me define normalize:
```rust
fn normalize(digits: &mut Vec<u8>, scale: &mut usize) {
    // remove leading zeros (trailing in little-endian vec)
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
        *scale -= 1;  // but careful, scale could go negative?
    }
    ...
}
```

Wait, here's the issue again. If I normalize after multiplication, scale = a.scale + b.scale which is >= 0. And mantissa could have trailing zeros (e.g., 2 * 5 = 10). So scale >= 0, and trimming trailing zeros reduces scale but not below 0 (since we stop when len==1). Actually if mantissa is "10" (digits [0,1] little-endian), trailing zero → pop, scale -= 1, mantissa=[1]. len==1 stop. Good, scale won't go negative here because we stop at len==1.

But what about the case where after popping all but one digit, that digit is zero? E.g., mantissa [0] (value 0). Then it's zero, scale should be 0. Let me handle zero specially.

Let me write normalize to handle zero:
```rust
fn normalize(digits: &mut Vec<u8>, scale: &mut usize) {
    // Remove leading zeros (trailing in little-endian representation)
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
        if *scale > 0 {
            *scale -= 1;
        }
    }
    // If zero
    if digits.len() == 1 && digits[0] == 0 {
        *scale = 0;
    }
}
```

Hmm wait, but the scale adjustment during trimming. When I pop a trailing zero (least significant digit), the value stays the same only if I also reduce scale by 1. Because value = mantissa * 10^(-scale). If mantissa loses a factor of 10 (trailing zero removed), to keep value same, scale must decrease by 1. So `*scale -= 1`. But I guard with `if *scale > 0` to avoid negative scale. But if scale is 0 and there's a trailing zero, that means... the trailing zero is a significant integer digit, so I should NOT remove it. So the guard `if *scale > 0` combined with the pop is wrong — I should only pop if scale > 0.

Let me restructure:
```rust
fn normalize(digits: &mut Vec<u8>, scale: &mut usize) {
    while *scale > 0 && digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
        *scale -= 1;
    }
    if digits.len() == 1 && digits[0] == 0 {
        *scale = 0;
    }
}
```

This only trims trailing zeros when scale > 0, which is correct. And handles zero.

But wait, after multiplication, can scale be 0 with trailing zeros? E.g., a = 2.0 (digits [2], scale 1), b = 5.0 (digits [5], scale 1). Product mantissa = 10 (digits [0,1]), scale = 2. Normalize: scale>0, last=0, pop → [1], scale=1. Now last=1, stop. Result: 1, scale=1 = 1.0 = 1. Correct (2.0 * 5.0 = 10.0 = 10).

Another: a=10 (digits [0,1], scale 0), b=2 (digits [2], scale 0). Product mantissa = 20 (digits [0,2]), scale 0. Normalize: scale=0, no trim. Result [0,2], scale 0 = 20. Correct.

OK good.

Now the big int operations. Let me write them.

**add_abs(a, b)**: returns a + b (both little-endian, non-negative).
```rust
fn add_abs(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut carry = 0u8;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry
            + if i < a.len() { a[i] } else { 0 }
            + if i < b.len() { b[i] } else { 0 };
        result.push(sum % 10);
        carry = sum / 10;
        i += 1;
    }
    result
}
```

**sub_abs(a, b)**: returns a - b (a >= b, both little-endian, non-negative).
```rust
fn sub_abs(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(a.len());
    let mut borrow = 0i32;
    let mut i = 0;
    while i < a.len() {
        let diff = a[i as usize] as i32 - borrow - (if i < b.len() { b[i as usize] } else { 0 }) as i32;
        if diff < 0 {
            result.push((diff + 10) as u8);
            borrow = 1;
        } else {
            result.push(diff as u8);
            borrow = 0;
        }
        i += 1;
    }
    result
}
```

**mul_abs(a, b)**: returns a * b.
```rust
fn mul_abs(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; a.len() + b.len()];
    for (bi, &db) in b.iter().enumerate() {
        let mut carry = 0u8;
        for (ai, &da) in a.iter().enumerate() {
            let cur = result[ai + bi] as u32 + da as u32 * db as u32 + carry as u32;
            result[ai + bi] = (cur % 10) as u8;
            carry = (cur / 10) as u8;
        }
        if carry > 0 {
            result[a.len() + bi] += carry;
        }
    }
    // trim leading zeros
    while result.len() > 1 && *result.last().unwrap() == 0 {
        result.pop();
    }
    result
}
```

Wait, `result[a.len() + bi] += carry` — the result array has length a.len()+b.len(), and bi goes up to b.len()-1, so a.len()+bi goes up to a.len()+b.len()-1. Good, in bounds. And `+= carry` is safe because result[ai+bi] was computed to be < 10, and this position might get an additional carry. Actually, could result[a.len()+bi] overflow? It's at most 9 + 9 = 18, fits in u8. But actually it could accumulate? No, each bi writes to a different position a.len()+bi, and within the inner loop we write to ai+bi for ai in 0..a.len(), i.e., bi..bi+a.len(). The position a.len()+bi is written only by the `+= carry` after the inner loop (when ai would be a.len(), which is out of the loop). Hmm, actually let me reconsider.

In the inner loop, ai goes 0..a.len(), writing to ai+bi (bi to bi+a.len()-1). After the loop, we write carry to a.len()+bi. So each position gets contributions from multiple bi's but the `+=` handles accumulation. Since these are single digit additions, no overflow. Good.

Actually wait, I realize there might be an issue: after `result[ai+bi] = (cur % 10)`, the value is < 10. Then for the next bi' (larger), when we do `result[ai+bi']` we read it and add. The carry from previous bi lands at a.len()+bi via +=. Let me just trust the standard algorithm. It's correct.

Let me double check with a simple example: a=[2] (2), b=[5] (5). result = [0,0]. 
bi=0, db=5: carry=0. ai=0, da=2: cur = result[0] + 2*5 + 0 = 0+10 = 10. result[0] = 0, carry=1. After loop: result[1] += 1 → result=[0,1]. 
Result [0,1] = 10. Correct.

**shift_left(digits, k)**: multiply by 10^k, append k zeros.
```rust
fn shift_left(digits: &mut Vec<u8>, k: usize) {
    for _ in 0..k {
        digits.push(0);
    }
}
```

Now the Decimal operations.

**Common scale**:
```rust
fn common_scale(a: &Decimal, b: &Decimal) -> (Vec<u8>, Vec<u8>, usize) {
    // returns magnitudes with same scale
    if a.scale == b.scale {
        (a.digits.clone(), b.digits.clone(), a.scale)
    } else if a.scale > b.scale {
        let mut bd = b.digits.clone();
        shift_left(&mut bd, a.scale - b.scale);
        (a.digits.clone(), bd, a.scale)
    } else {
        let mut ad = a.digits.clone();
        shift_left(&mut ad, b.scale - a.scale);
        (ad, b.digits.clone(), b.scale)
    }
}
```

**Add**:
```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        // a + b
        if self.sign == rhs.sign {
            // same sign: add magnitudes
            let (ma, mb, s) = common_scale(&self, &rhs);
            let mut mag = add_abs(&ma, &mb);
            let mut scale = s;
            normalize(&mut mag, &mut scale);
            Decimal { sign: self.sign, digits: mag, scale }
        } else {
            // different signs: subtract smaller from larger
            let (ma, mb, s) = common_scale(&self, &rhs);
            match cmp_abs(&ma, &mb) {
                Ordering::Equal => {
                    Decimal { sign: false, digits: vec![0], scale: 0 }
                }
                Ordering::Greater => {
                    let mut mag = sub_abs(&ma, &mb);
                    let mut scale = s;
                    normalize(&mut mag, &mut scale);
                    Decimal { sign: self.sign, digits: mag, scale }
                }
                Ordering::Less => {
                    let mut mag = sub_abs(&mb, &ma);
                    let mut scale = s;
                    normalize(&mut mag, &mut scale);
                    Decimal { sign: rhs.sign, digits: mag, scale }
                }
            }
        }
    }
}
```

**Sub** = Add with negated rhs:
```rust
impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let mut neg = rhs;
        neg.sign = !neg.sign;
        self + neg
    }
}
```

**Mul**:
```rust
impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = self.sign != rhs.sign;
        let mag = mul_abs(&self.digits, &rhs.digits);
        let mut scale = self.scale + rhs.scale;
        let mut m = mag;
        normalize(&mut m, &mut scale);
        Decimal { sign, digits: m, scale }
    }
}
```

**PartialEq**:
```rust
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
```

**PartialOrd**:
```rust
impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
```

**Eq and Ord**:
```rust
impl Eq for Decimal {}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let (ma, mb, _) = common_scale(self, other);
        match cmp_abs(&ma, &mb) {
            Ordering::Equal => Ordering::Equal,
            // signs: negative < positive
            Ordering::Greater => if self.sign { Ordering::Less } else { Ordering::Greater },
            Ordering::Less => if self.sign { Ordering::Greater } else { Ordering::Less },
        }
    }
}
```

Wait, I need to be careful with common_scale when self and other have different scales. common_scale returns magnitudes with common scale. Then cmp_abs compares magnitudes. Then sign determines order. Correct.

Let me double-check the sign logic:
- If |a| == |b|: equal (regardless of sign). E.g., 5 and -5 are... not equal, they're different values! Wait. 5 == -5? No! 5 != -5.

Oops. If |a| == |b| but signs differ, they're not equal. Let me fix.

If magnitudes equal:
- if signs equal → Equal
- if signs differ → the negative one is Less. So if self.sign (self negative) → self < other → Less. Else Greater.

Let me fix Ord:
```rust
fn cmp(&self, other: &Self) -> Ordering {
    let (ma, mb, _) = common_scale(self, other);
    match cmp_abs(&ma, &mb) {
        Ordering::Equal => {
            match (self.sign, other.sign) {
                (false, false) | (true, true) => Ordering::Equal,
                (true, false) => Ordering::Less,   // self negative
                (false, true) => Ordering::Greater, // self positive
            }
        }
        Ordering::Greater => {
            // |self| > |other|
            if self.sign { Ordering::Less } else { Ordering::Greater }
        }
        Ordering::Less => {
            if self.sign { Ordering::Greater } else { Ordering::Less }
        }
    }
}
```

Good. And PartialEq uses cmp == Equal.

Now FromStr:
```rust
impl FromStr for Decimal {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Decimal::try_from(s).ok_or(())
    }
}
```

Let me also add Display maybe? Not required. Let me add it for completeness/debugging but it's optional. Actually, let me add it since it might be useful and harmless.

Let me now also think about whether tests use `.parse::<Decimal>()`. The exercism Rust Decimal test typically does:
```rust
Decimal::try_from("0.1").unwrap() + Decimal::try_from("0.2").unwrap()
```
and compares with `==`. Let me make sure `try_from` is the signature. Yes.

Let me also consider: the test might check `PartialEq` via `assert_eq!`. That requires `PartialEq` and the values must be equal. Since I normalize, 0.1+0.2 = 0.3 should give equal normalized forms. Let me verify: 0.1 = [1], scale 1. 0.2 = [2], scale 1. Sum: same sign, common scale 1, add_abs([1],[2]) = [3], scale 1 → 0.3. And Decimal::try_from("0.3") = [3], scale 1. Equal. 

But wait, the famous 0.1+0.2 != 0.3 in float. In decimal, 0.1+0.2 = 0.3 exactly. Good.

Let me also handle the case in add where result is zero but signs were set. Handled by returning sign:false for zero.

Let me reconsider sub_abs when a and b have different lengths. sub_abs iterates over a.len() (assuming a >= b). Since cmp_abs ensured a >= b in magnitude, a has at least as many digits as b (after trimming leading zeros). Actually cmp_abs compares significant lengths. If |a| >= |b|, then a.len() >= b.len() (since no leading zeros). So sub_abs iterating over a.len() is fine, and b[i] for i >= b.len() is 0. Good.

But wait, in the add branch I call sub_abs(&ma, &mb) when cmp_abs(ma, mb) == Greater, meaning |ma| >= |mb|, so ma.len() >= mb.len(). Good. And sub_abs(&mb, &ma) when Less, |mb| > |ma|, mb.len() >= ma.len(). Good.

Now let me also double check cmp_abs with the trimming. Since I keep digits normalized (no leading zeros except for zero itself [0]), I don't strictly need trim_leading. But let me add safety. Actually, mul_abs trims leading zeros. add_abs and sub_abs produce normalized results (no leading zeros, since they don't produce leading zeros... add_abs could produce a carry making it longer, no leading zeros. sub_abs could produce leading zeros if result has trailing zeros in vec, e.g., 100-99... let me think).

sub_abs example: a = [0,0,1] (100), b = [9,9] (99). 
i=0: diff = 0 - 0 - 9 = -9 <0 → push 1, borrow=1.
i=1: diff = 0 - 1 - 9 = -10 <0 → push 0, borrow=1.
i=2: diff = 1 - 1 - 0 = 0 → push 0, borrow=0.
result = [1,0,0] = 1. Correct (100-99=1). No leading zeros issue.

Another: a=[0,1] (10), b=[0,1] (10). diff: i=0: 0-0=0 push 0. i=1: 1-1=0 push 0. result=[0,0]=0. Then normalize handles it. Good. But sub_abs returns [0,0], and then normalize in add turns it into [0], scale 0. Good.

Hmm, but sub_abs might return leading zeros (trailing in vec) like [0,0]. normalize handles that by trimming (but only if scale>0). Wait, in the add branch, after sub_abs I call normalize. If result is [0,0] with scale s, normalize: if scale>0, trim trailing zeros → [0], scale decreases. If scale==0, [0,0] stays? No: normalize trims while scale>0 && len>1 && last==0. If scale==0 and digits=[0,0], it won't trim, leaving [0,0]. But then digits[0]==0 → set scale=0. But digits=[0,0] has a leading zero (in little-endian, the trailing element 0 is a leading zero). Hmm, [0,0] represents 00 = 0. It's not canonical but represents zero.

Wait, but this can only happen if sub_abs returns all zeros, which means the result is zero. In that case, I should return [0], scale 0. Let me make sure normalize handles all-zero. If digits=[0,0] and scale=0: the while loop condition scale>0 is false, so no trimming. Then `if digits.len()==1 && digits[0]==0` — but len is 2, so this is false. So digits stays [0,0]. That's a non-canonical zero.

I need to handle this. Let me change normalize to also trim leading zeros regardless of scale, but then adjust scale appropriately... no wait, that changes the value.

Hmm. The issue: [0,0] with scale 0. This represents 0. But how did we get here? In the add branch with common scale s. sub_abs(ma, mb) where ma==mb gives all zeros. But if ma==mb, cmp_abs would be Equal, and I handle that case separately (return zero). So sub_abs with all-zero result shouldn't happen in the Greater/Less branches because those require strict inequality. Let me check: in Greater branch, |ma| > |mb|, so ma - mb > 0, result is positive, not all zeros. In Less branch similarly. So sub_abs won't return all zeros in those branches. Good.

But could sub_abs return leading zeros (trailing zeros in vec) without being all zero? E.g., result = [5, 0] (05 = 5)? Let me see: sub_abs iterates over a.len(). The most significant digit of a is a[a.len()-1] which is non-zero (no leading zeros in a). The result's most significant digit: at i=a.len()-1, diff = a[last] - borrow - (b[last] if exists). Could this be zero? If a[last] - borrow equals b[last] (if b has that digit) or equals borrow... Let me think of example: a=[0,1,1] (110), b=[0,1,0] (110)... no that's equal. 

a=[0,1] (10), b=[0,0,1]? No, b can't be longer than a here. Let me think: a=[5,0,1] (105), b=[5,0,0] (100). 
i=0: 5-0-5=0 push 0.
i=1: 0-0-0=0 push 0.
i=2: 1-0-0=1 push 1.
result=[0,0,1]=105? No wait that's wrong, 105-100=5. Let me recompute. Oh I mislabeled. a=[5,0,1] little-endian means 1*100 + 0*10 + 5 = 105. b=[5,0,0] = 100. a-b=5.
i=0: a[0]=5, b[0]=5, diff=5-0-5=0, push 0, borrow 0.
i=1: a[1]=0, b[1]=0, diff=0-0-0=0, push 0, borrow 0.
i=2: a[2]=1, b[2]=0, diff=1-0-0=1, push 1, borrow 0.
result=[0,0,1] little-endian = 1*100 = 100?? That's wrong!

Wait, [0,0,1] little-endian = 0*1 + 0*10 + 1*100 = 100. But 105-100=5, not 100. Let me recompute.

Hmm, I think I mislabeled b. b=[5,0,0] little-endian = 5*1 + 0 + 0 = 5, not 100! Let me redo. Oh I see my confusion. Let me be careful.

a = 105 → little-endian digits: 105 = 5 + 0*10 + 1*100 → [5, 0, 1]. Correct.
b = 100 → 100 = 0 + 0*10 + 1*100 → [0, 0, 1]. 

I had b wrong. Let me redo with b=[0,0,1] (100).
i=0: a[0]=5, b[0]=0, diff=5-0-0=5, push 5, borrow 0.
i=1: a[1]=0, b[1]=0, diff=0, push 0, borrow 0.
i=2: a[2]=1, b[2]=1, diff=0, push 0, borrow 0.
result=[5,0,0] little-endian = 5. Correct! 105-100=5.

OK so I made an arithmetic error before. sub_abs gives [5,0,0]. This has trailing zeros (leading zeros in the number). Then normalize: scale... in the add branch, scale is the common scale. If scale>0, it trims: [5,0,0]→[5,0]→[5], scale decreases by 2. If scale==0, it won't trim, leaving [5,0,0]=5. Is [5,0,0] with scale 0 canonical? It represents 5, but has leading zeros (trailing in vec). Not canonical, but represents the correct value.

But this could cause equality issues! If one computation yields [5,0,0] scale 0 and another yields

Time is up. Stop thinking and write the final answer now.