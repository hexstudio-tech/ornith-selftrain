Let me implement an arbitrary-precision `Decimal` class in Rust.

The key requirements:
1. Support `==`, `<`, `>`, `+`, `-`, `*` operators
2. Implement `PartialEq`, `PartialOrd`, `Add`, `Sub`, `Mul` (and optionally `Eq`, `Ord`)
3. Parse from string via `try_from`
4. No division required
5. Don't use the `bigdecimal` crate

Let me think about the representation. A decimal number can be represented as a sign, a coefficient (arbitrary precision integer), and a scale (number of digits after the decimal point).

For example, `123.456` could be represented as:
- sign: positive
- coefficient: 123456
- scale: 3

Or we could store it as an integer with a fixed scale.

Let me think about how to handle arbitrary precision. I'll use `Vec<u8>` or a big integer representation for the coefficient. Actually, let me use a `Vec<u8>` to store the digits, or maybe use a signed big integer.

Let me think about the approach:

A decimal number is `sign * digits * 10^(-scale)` where `digits` is a big integer and `scale` is the number of decimal places.

For addition and subtraction, we need to align the scales. For multiplication, we add the scales and multiply the coefficients.

Let me implement a simple big integer for the coefficient. I'll store digits in base 10 or base 2^32.

Actually, let me keep it simple and store the coefficient as a `Vec<u8>` in base 10 (each byte is a decimal digit), or maybe use a larger base for efficiency. But for correctness, base 10 is fine.

Wait, actually let me think about this more carefully. Let me use a representation where I store the number as a signed big integer with a scale.

Let me define:
- `sign: bool` (false = positive, true = negative)
- `digits: Vec<u8>` - the significant digits in base 10, most significant first (or least significant first, let me decide)
- `scale: usize` - number of digits after the decimal point

Actually, let me think about normalization. We want to normalize so that there are no trailing zeros in the digits (except for the value zero). And we want a canonical form for comparison.

Let me store digits least-significant first for easier arithmetic.

Hmm, let me reconsider. Let me store the number as:
- `sign: i8` (+1 or -1)
- `coeff: Vec<u8>` - digits in base 10, least significant first
- `scale: usize`

For example, `123.456`:
- sign: 1
- coeff: [6, 5, 4, 3, 2, 1] (least significant first)
- scale: 3

The value is `1 * 123456 * 10^(-3) = 123.456`. Good.

For parsing:
- Parse sign (leading `-`)
- Parse integer part and fractional part
- Combine into coeff with appropriate scale

Let me write the parsing logic:

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    
    let mut sign = 1i8;
    let mut chars = input.chars();
    
    // Handle sign
    let first = chars.clone().next()?;
    match first {
        '-' => { sign = -1; chars.next(); }
        '+' => { chars.next(); }
        _ => {}
    }
    
    // Now parse the rest
    // Split on '.'
    ...
}
```

Let me think about the full parsing. After handling sign:
- Split into integer part and fractional part by '.'
- The integer part gives digits with scale 0
- The fractional part gives digits with scale = length of fractional part

Let me combine: `coeff` = integer_part_digits followed by fractional_part_digits, and `scale` = length of fractional part.

Example: `123.456`
- integer part: "123"
- fractional part: "456"
- coeff digits: 1, 2, 3, 4, 5, 6 (least significant first: 6, 5, 4, 3, 2, 1)
- scale: 3

Example: `0.001`
- integer part: "0"
- fractional part: "001"
- coeff digits: 0, 0, 0, 1 (least significant first: 1, 0, 0, 0)
- scale: 3

Example: `100`
- integer part: "100"
- fractional part: ""
- coeff: 1, 0, 0 (least significant first: 0, 0, 1)
- scale: 0

Let me handle edge cases:
- Empty integer and fractional parts: `.` should be invalid? Or `1.` should be `1`. Let me handle `1.` as integer part "1", fractional part "". And `.5` as integer part "", fractional part "5".
- What about just `+` or `-`? Invalid.
- What about non-digit characters? Invalid.

Let me also handle the case where both parts are empty → invalid.

Now normalization: after constructing, remove trailing zeros from coeff (which are leading zeros in most-significant-first, but since I store least significant first, trailing zeros are at the end of the vec... wait).

Hmm, let me reconsider. If I store least significant first, then `100` is `[0, 0, 1]`. The trailing zeros (value zeros) are at the front of the vec (index 0). Let me think about how to normalize.

Actually, trailing zeros in the decimal representation (most significant first) correspond to leading zeros in the least-signature-first storage. Wait no.

`100` as a number: the significant digit is `1`, and there are two trailing zeros. In least-signature-first storage: `[0, 0, 1]`. So the trailing zeros are at indices 0 and 1.

To normalize, I want to remove the trailing zeros. In terms of the value, `100 * 10^0` should become `1 * 10^2`. So I remove zeros from the front of the vec (least significant side) and increase the scale... no wait, that changes the value.

Hmm, let me reconsider. `100` has scale 0. If I remove the trailing zeros to get `1`, I need scale 2 to keep the value: `1 * 10^2 = 100`. 

But actually, for comparison purposes, I don't necessarily need to normalize the scale. Let me think about what normalization I need.

For comparison, I need two decimals with the same value to be recognized as equal. E.g., `1.0` and `1.00` should be equal. And `1.0` and `1` should be equal.

`1.0`: coeff `[0, 1]`, scale 1. Value = 10 * 10^-1 = 1.
`1.00`: coeff `[0, 0, 1]`, scale 2. Value = 100 * 10^-2 = 1.
`1`: coeff `[1]`, scale 0. Value = 1.

To compare these, I can align the scales. Let me think of a canonical form.

One approach: normalize so that coeff has no trailing zeros (removing zeros that don't affect value) and scale is minimized... Actually, let me think.

The cleanest canonical form: represent the number as `coeff * 10^(-scale)` where coeff is not divisible by 10 (i.e., no trailing zeros in the standard sense). 

For `1.0`: coeff `[0,1]` = 10, scale 1. 10 is divisible by 10, so divide by 10 → coeff 1, scale 2. Now coeff `[1]` = 1, scale 2. Value = 1 * 10^-2 = 0.01? No, that's wrong.

Wait, I'm confusing myself. Let me redo.

`1.0`: The digits are `1, 0` with scale 1. So coeff = 10 (digits 1,0), scale = 1. Value = 10 * 10^-1 = 1. Correct.

To normalize: remove trailing zeros from coeff. Coeff 10 = [0, 1] (LSB first). Trailing zero means... the value 10 ends in 0. To remove it: 10 / 10 = 1, and scale increases by 1: scale = 2. Value = 1 * 10^-2 = 0.01. That's WRONG.

I have the direction backwards. Let me reconsider.

If coeff = 10 and scale = 1, value = 10 * 10^-1 = 1.
If I remove a trailing zero from coeff: coeff = 1. To keep value the same, I need 1 * 10^x = 1, so x = 0. So scale should be 0.

So removing a trailing zero from coeff (dividing by 10) requires DECREASING the scale by 1.

Let me redo: `1.0`: coeff 10, scale 1. Remove trailing zero: coeff 1, scale 0. Value = 1 * 10^0 = 1. Correct!

OK so I need to be careful. Let me define normalization: while coeff is divisible by 10 (i.e., least significant digit is 0 AND there are more digits), divide coeff by 10 and decrease scale by 1.

Wait, but I need to handle the case where coeff is exactly 0. If coeff = 0, then scale should be... well, 0 * anything = 0. Let me set scale to 0 for zero.

Hmm, but actually there's subtlety. Let me think about `0.00`. coeff = 00 = 0, scale = 2. Normalize: coeff is 0, we want scale 0. So set scale = 0.

Let me be careful with the normalization loop:
```
while coeff.len() > 1 && coeff[0] == 0 {  // least significant digit is 0 and more than one digit
    coeff.remove(0);
    scale -= 1;
}
```
Wait, this isn't right either. Let me think again.

coeff stored least-significant-first. `10` is `[0, 1]`. The least significant digit is coeff[0] = 0. To divide by 10: remove the least significant zero, giving `[1]`, and decrease scale by 1.

But wait, `10` divided by 10 is `1`. And `[0, 1]` → remove index 0 → `[1]`. Yes. And scale decreases.

But what about `100`? coeff `[0, 0, 1]`. Remove index 0 → `[0, 1]` (which is 10), scale decreases. Remove index 0 again → `[1]` (which is 1), scale decreases again. So `100` with scale 0 → after normalization scale -2? That's wrong.

Hmm wait. Let me recompute. `100` parsed: integer part "100", fractional part "". coeff = [0, 0, 1] (LSB first), scale = 0. Value = 100 * 10^0 = 100.

To normalize: remove trailing zeros. 100 / 10 = 10, scale should become -1? No, that doesn't make sense for a decimal.

Hmm, the issue is that `100` is an integer and doesn't have a fractional representation issue. The trailing zeros are significant here (they're part of the integer value 100).

So normalization to remove trailing zeros only makes sense when scale > 0. If scale = 0, the number is an integer and trailing zeros are significant.

Wait, but `1.0` and `1.00` and `1` should all be equal. Let me think about what canonical form achieves this.

`1`: coeff [1], scale 0. Value 1.
`1.0`: coeff [0, 1], scale 1. Value 1.
`1.00`: coeff [0, 0, 1], scale 2. Value 1.

To canonicalize, I remove trailing zeros from coeff while scale > 0:
- `1.0`: coeff [0,1], scale 1. coeff[0] = 0, scale > 0. Remove: coeff [1], scale 0. Now coeff[0] = 1, stop. Result: coeff [1], scale 0.
- `1.00`: coeff [0,0,1], scale 2. coeff[0]=0, scale>0. Remove: coeff [0,1], scale 1. coeff[0]=0, scale>0. Remove: coeff [1], scale 0. Result: coeff [1], scale 0.
- `1`: coeff [1], scale 0. coeff[0] = 1, stop. Result: coeff [1], scale 0.

Great, all canonicalize to coeff [1], scale 0. 

Now for `100`: coeff [0,0,1], scale 0. coeff[0] = 0 but scale = 0, so we stop. Result: coeff [0,0,1], scale 0. Value 100. Good, trailing zeros preserved for integers.

For `0.00`: coeff [0,0,0], scale 2. coeff[0]=0, scale>0. Remove: coeff [0,0], scale 1. coeff[0]=0, scale>0. Remove: coeff [0], scale 0. Now coeff[0]=0 but scale=0, stop. Result: coeff [0], scale 0. Value 0. Good.

So the normalization:
```rust
while scale > 0 && coeff.last()... 
```
Wait, I need to remove the least significant digit (coeff[0]) when it's 0 and scale > 0.

```rust
while scale > 0 && coeff[0] == 0 {
    coeff.remove(0);
    scale -= 1;
}
```

Wait, but if I remove coeff[0] and it's 0, then the next digit becomes coeff[0]. Let me re-examine `1.00`: coeff [0,0,1], scale 2.
- Iteration 1: scale=2>0, coeff[0]=0. Remove index 0. coeff becomes [0,1], scale=1.
- Iteration 2: scale=1>0, coeff[0]=0. Remove index 0. coeff becomes [1], scale=0.
- Iteration 3: scale=0, stop.
Result: coeff [1], scale 0. Correct.

Good. This works.

But hold on, there's a subtle issue. What if coeff = [0, 5] (which is 50) with scale 1? That's `5.0`. coeff[0] = 0, scale = 1. Remove: coeff [5], scale 0. Value 5. Correct.

What about coeff = [0, 0, 5] scale 2 = `5.00`? Same thing, canonicalizes to [5], scale 0.

What about coeff = [5, 0] scale 1? That's `05` = 50 * 10^-1 = 5.0. coeff[0] = 5 ≠ 0, so stop. Result coeff [5,0], scale 1. Hmm, but this is `5.0` which should equal `5`. But here coeff[0]=5, so we don't remove. But wait, is [5, 0] scale 1 a valid representation? The digits are 5, 0 (LSB first), so the number is 05 = 50, times 10^-1 = 5. But actually the representation [5, 0] means the most significant digit is 0 (coeff[1] = 0). That's a leading zero in the significant digits.

Hmm, this is a problem. Leading zeros in the significant digits (most significant side) should be removed. Let me reconsider.

Actually, this situation ([5, 0] with scale 1) shouldn't arise from parsing because I'd parse "5.0" as integer "5", fractional "0", giving coeff [5, 0] (LSB first: 5, 0) and scale 1. Wait let me recompute.

"5.0": integer part "5", fractional part "0". Digits: 5 (from integer), 0 (from fractional). LSB first: [0, 5]. Scale = 1. Value = 05 = 5 * 10^-1... wait, [0, 5] LSB first means 0*1 + 5*10 = 50, times 10^-1 = 5. Correct.

So it's [0, 5] not [5, 0]. I made an error. Let me redo.

Integer part "5" gives digit 5. Fractional part "0" gives digit 0. Combined LSB first: the integer digits come first (LSB), then fractional digits. So [5, 0]? Or [0, 5]?

Hmm, let me think. The number is `5.0`. The full digit string is "50" (concatenating integer and fractional parts). The value is 50 * 10^(-scale) where scale = length of fractional part = 1. So value = 50 * 10^-1 = 5. 

The digit string "50" LSB first is [0, 5] (0 is least significant, 5 is most significant). So coeff = [0, 5], scale 1.

OK so I had it right. coeff = [0, 5] LSB first. coeff[0] = 0, so normalization removes it: coeff [5], scale 0. Value 5. Correct.

Let me make sure my parsing produces the right order. The digit string is integer_part + fractional_part = "5" + "0" = "50". Reading LSB first means reversing: [0, 5]. So coeff[0] = last char of "50" = '0', coeff[1] = '5'. Yes, [0, 5]. Good.

So in general, coeff = reverse of (integer_digits + fractional_digits) as digits.

Let me now think about comparison. After normalization, two equal decimals have the same coeff and scale. So comparison is straightforward: compare sign, then compare coeff+scale.

But comparing coeff+scale across different scales requires care. Let me think.

To compare two normalized decimals a and b:
1. Compare signs. If different, the negative one is smaller.
2. If same sign, compare magnitudes.

To compare magnitudes of `coeff_a * 10^-scale_a` and `coeff_b * 10^-scale_b`:
- Align scales: make them equal. If scale_a < scale_b, multiply coeff_a by 10^(scale_b - scale_a) (append zeros). Then compare coeff_a and coeff_b as integers.

Actually, since after normalization the coeffs have no trailing zeros (except possibly for the value 0), and scales are aligned... hmm, let me think of a simpler approach.

Let me pad the smaller-scale coeff with trailing zeros (in LSB-first storage, that means prepending zeros, i.e., at the high end). Wait, appending a zero at the most-significant end multiplies by 10. In LSB-first storage, the most significant end is the end of the vec. So to multiply by 10, I push a 0 at the end.

Let me align scales:
```rust
fn compare_magnitude(a: &Decimal, b: &Decimal) -> Ordering {
    if a.scale == b.scale {
        compare_coeffs(&a.coeff, &b.coeff)
    } else if a.scale < b.scale {
        // a needs to be multiplied by 10^(b.scale - a.scale)
        let mut a_padded = a.coeff.clone();
        for _ in 0..(b.scale - a.scale) {
            a_padded.push(0);
        }
        compare_coeffs(&a_padded, &b.coeff)
    } else {
        let mut b_padded = b.coeff.clone();
        for _ in 0..(a.scale - b.scale) {
            b_padded.push(0);
        }
        compare_coeffs(&a.coeff, &b_padded)
    }
}
```

And `compare_coeffs` compares two LSB-first digit vectors as base-10 integers:
```rust
fn compare_coeffs(a: &[u8], b: &[u8]) -> Ordering {
    // First compare by number of significant digits (length, ignoring leading zeros in LSB-first = trailing zeros in MSB-first)
    // Actually, since they're LSB first, the length directly relates to magnitude (after removing leading zeros which are at the end)
    // Trim trailing zeros (most significant)
    let a_len = trim_len(a);
    let b_len = trim_len(b);
    if a_len != b_len {
        return a_len.cmp(&b_len);
    }
    // Same number of digits, compare from most significant
    for i in (0..a_len).rev() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

fn trim_len(v: &[u8]) -> usize {
    let mut len = v.len();
    while len > 0 && v[len-1] == 0 {
        len -= 1;
    }
    len
}
```

Hmm wait, but after normalization, the coeffs shouldn't have leading zeros (most significant zeros) except for the value 0. Let me make sure normalization also removes those.

Actually, normalization removes trailing zeros from the LSB side (coeff[0]) when scale > 0. But what about leading zeros on the MSB side?

Consider "007.5". Hmm, should that be valid? Let me not worry about leading zeros in input for now, but handle them. Actually "007.5" — integer part "007", fractional "5". Digit string "0075", LSB first [5, 7, 0, 0], scale 1. Value = 750 * 10^-1 = 75? No wait. "0075" as a number is 75. 75 * 10^-1 = 7.5. Yes correct. But coeff [5, 7, 0, 0] has leading zeros (MSB side). 

Hmm, so I should trim leading zeros (MSB side) too. Let me add that to normalization:
```rust
// Trim most significant zeros
while coeff.len() > 1 && *coeff.last().unwrap() == 0 {
    coeff.pop();
}
```

Wait, but this would break the scale alignment. If I trim [5,7,0,0] to [5,7], the value changes from 750 to 75 unless I adjust scale. So trimming MSB zeros requires INCREASING scale by the number of zeros trimmed.

Hmm, this is getting complicated. Let me reconsider the normalization strategy.

Actually, let me reconsider. The cleanest approach:
1. Build coeff (LSB first) and scale from parsing.
2. Trim leading zeros from the digit string (MSB side) — these don't affect value, so no scale change needed. E.g., "0075" → "75", coeff [5, 7], scale 1. Value 75 * 10^-1 = 7.5. Correct.

Wait, "0075" trimmed to "75": the digit string is now "75", LSB first [5, 7], scale 1. Value = 75 * 10^-1 = 7.5. Correct! Because trimming leading zeros from the front of the digit string doesn't change the numeric value of the digit string.

3. Then normalize trailing zeros: while scale > 0 and coeff[0] == 0, remove coeff[0] and decrease scale.

Let me redo "007.5": 
- digit string "0075", trim leading zeros → "75", coeff [5, 7], scale 1.
- Normalize trailing zeros: coeff[0] = 5 ≠ 0, stop.
- Result: coeff [5, 7], scale 1. Value 7.5. Correct.

Let me redo "5.00":
- digit string "500", trim leading zeros → "500" (no leading zeros), coeff [0, 0, 5], scale 2.
- Normalize trailing zeros: coeff[0] = 0, scale 2 > 0. Remove → coeff [0, 5], scale 1. coeff[0] = 0, scale 1 > 0. Remove → coeff [5], scale 0. coeff[0] = 5, stop.
- Result: coeff [5], scale 0. Value 5. Correct.

OK so the two-step normalization works. But wait, in step 2, trimming leading zeros from the digit string — I need to do this before or the coeff construction. Let me just trim leading zeros from the combined digit string before building coeff.

Actually, let me reconsider. Let me build the digit string (integer + fractional), then:
- Trim leading zeros from digit string. But careful: if the digit string becomes empty, it's zero.
- Build coeff by reversing.
- Normalize trailing zeros with scale adjustment.

Hmm, but there's a subtlety with the fractional part. If integer part is "0" and fractional is "001", digit string is "0001". Trim leading zeros → "1". coeff [1], scale 3. Value 1 * 10^-3 = 0.001. Correct.

But wait, what if integer part is "0" and fractional is "0"? digit string "00". Trim → "0". coeff [0], scale 2. Then normalize trailing zeros: coeff[0] = 0, scale 2 > 0. Remove → coeff [], scale 1. Empty coeff! That's a problem.

Let me handle zero specially. If the value is zero, set coeff = [0], scale = 0.

Let me reconsider the normalization to handle this. When removing trailing zeros, if coeff becomes empty, that means the value is 0, so set coeff = [0] and scale = 0.

Actually, let me restructure. Let me think of it differently:

After building coeff and scale:
1. If all digits are zero (value is 0), set coeff = [0], scale = 0.
2. Otherwise, normalize:
   a. Trim MSB zeros (pop from end while last is 0 and len > 1). No scale change.
   b. Trim trailing zeros (coeff[0] == 0 and scale > 0): pop from front, decrease scale. But need to handle the case where this would leave... actually if value is non-zero, coeff[0] can't be 0 after step a unless there are more digits. Hmm, let me think.

Wait, actually after trimming MSB zeros, the most significant digit is non-zero. The least significant digit (coeff[0]) might be zero if the number has trailing zeros in fractional part. E.g., "5.0" → coeff [0, 5], after MSB trim coeff [0, 5] (MSB is 5, non-zero, stop). Then trailing zero trim: coeff[0] = 0, scale 1 > 0, remove → coeff [5], scale 0. Good.

For "100" → coeff [0, 0, 1]. MSB trim: last is 1, non-zero, stop. Trailing zero trim: scale = 0, so stop. Result coeff [0, 0, 1], scale 0. Value 100. Good.

For "0.00" → value is zero, handled by step 1: coeff [0], scale 0.

OK this is getting complex. Let me simplify by just being careful.

Let me reconsider. Maybe a cleaner approach is to not store the scale separately but instead always normalize to a canonical form.

Alternative approach: store the decimal as a big integer numerator and a fixed large denominator? No, that limits precision.

Let me just go with sign, coeff (LSB-first digits), scale, and be careful with normalization.

Let me write the normalization function:

```rust
fn normalize(coeff: &mut Vec<u8>, scale: &mut usize) {
    // Check if all zeros
    if coeff.iter().all(|&d| d == 0) {
        *coeff = vec![0];
        *scale = 0;
        return;
    }
    
    // Trim most significant zeros (from the end of LSB-first vec)
    while coeff.len() > 1 && *coeff.last().unwrap() == 0 {
        coeff.pop();
    }
    
    // Trim trailing zeros (least significant, coeff[0]) by decreasing scale
    while *scale > 0 && coeff[0] == 0 {
        coeff.remove(0);
        *scale -= 1;
    }
}
```

Wait, but there's still an issue. After trimming MSB zeros, could coeff[0] be 0 with scale > 0 and this leaves us in a weird state? Let me think about "10.0": digit string "100", coeff [0, 0, 1], scale 1. 
- Not all zeros.
- MSB trim: last is 1, stop.
- Trailing zero trim: coeff[0] = 0, scale 1 > 0. Remove → coeff [0, 1], scale 0. coeff[0] = 0, scale 0, stop.
- Result: coeff [0, 1], scale 0. Value = 10 * 10^0 = 10. Correct! (10.0 = 10)

Hmm wait, but coeff [0, 1] has a "trailing zero" in LSB-first which is actually a leading zero in the number "10". That's fine, it's a significant zero in "10". Value is 10. Good.

Let me check "100.0": digit string "1000", coeff [0,0,0,1], scale 1.
- Not all zeros.
- MSB trim: last is 1, stop.
- Trailing zero trim: coeff[0]=0, scale 1>0. Remove → coeff [0,0,1], scale 0. coeff[0]=0, scale 0, stop.
- Result coeff [0,0,1], scale 0. Value 100. Correct.

Now, is there a case where after MSB trim, coeff[0] = 0 and scale > 0, and removing it causes issues? Let me think "1.010": digit string "1010", coeff [0,1,0,1], scale 3.
- Not all zeros.
- MSB trim: last is 1, stop.
- Trailing zero trim: coeff[0]=0, scale 3>0. Remove → coeff [1,0,1], scale 2. coeff[0]=1, stop.
- Result coeff [1,0,1], scale 2. Value = 101 * 10^-2 = 1.01. Correct! (1.010 = 1.01)

Good.

Now let me also double check the MSB trim doesn't remove significant info. "10" → coeff [0,1], scale 0. MSB trim: last is 1, stop. Good, "10" stays "10".

What about "010"? digit string "010", trim leading zeros → "10", coeff [0,1], scale 0. Value 10. Good.

Hmm wait, I need to trim leading zeros from the digit string. Let me incorporate that. Actually, the MSB trim in normalize handles it, but combined with the digit string construction. Let me just trim leading zeros from the combined digit string before building coeff. Or rely on MSB trim. Let me rely on MSB trim but make sure it works.

"010": digit string "010", coeff LSB first = [0, 1, 0], scale 0.
- Not all zeros.
- MSB trim: last is 0, len > 1. Remove → coeff [0, 1]. last is 1, stop.
- Trailing zero trim: scale 0, stop.
- Result coeff [0, 1], scale 0. Value 10. Correct.

Good, MSB trim handles leading zeros in input.

Now, one concern: the MSB trim could interact with scale. Consider "0.010": digit string "0010", coeff [0,1,0,0], scale 3.
- Not all zeros.
- MSB trim: last is 0, remove → [0,1,0]. last is 0, remove → [0,1]. last is 1, stop.
- Trailing zero trim: coeff[0]=0, scale 3>0. Remove → [1], scale 2. coeff[0]=1, stop.
- Result coeff [1], scale 2. Value 1 * 10^-2 = 0.01. Correct! (0.010 = 0.01)

Good.

Now let me handle the parsing more carefully. Let me write it:

```rust
pub fn try_from(input: &str) -> Option<Decimal> {
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    
    let mut idx = 0;
    let mut negative = false;
    
    // Sign
    match bytes[idx] {
        b'+' => { idx += 1; }
        b'-' => { negative = true; idx += 1; }
        _ => {}
    }
    
    if idx >= bytes.len() {
        return None; // just a sign
    }
    
    // Find decimal point
    let mut dot_pos = None;
    let mut i = idx;
    while i < bytes.len() {
        if bytes[i] == b'.' {
            dot_pos = Some(i);
            break;
        }
        i += 1;
    }
    
    // Determine integer and fractional parts
    let int_end = dot_pos.unwrap_or(bytes.len());
    let frac_start = dot_pos.map_or(bytes.len(), |d| d + 1);
    
    // Validate and build digit string
    let mut digits: Vec<u8> = Vec::new();
    let mut scale = 0usize;
    let mut any_digit = false;
    
    // Integer part
    let mut j = idx;
    while j < int_end {
        match bytes[j] {
            b'0'..=b'9' => { digits.push(bytes[j] - b'0'); any_digit = true; }
            _ => return None,
        }
        j += 1;
    }
    
    // Fractional part
    if dot_pos.is_some() {
        let mut k = frac_start;
        while k < bytes.len() {
            match bytes[k] {
                b'0'..=b'9' => { digits.push(bytes[k] - b'0'); any_digit = true; scale += 1; }
                _ => return None,
            }
            k += 1;
        }
    }
    
    if !any_digit {
        return None;
    }
    
    // digits is most-significant first. Reverse to least-significant first.
    digits.reverse();
    
    let mut coeff = digits;
    let mut normalized_scale = scale;
    normalize(&mut coeff, &mut normalized_scale);
    
    Some(Decimal {
        negative,
        coeff,
        scale: normalized_scale,
    })
}
```

Wait, I need to double-check the digit order. Integer part "123", fractional "456". Digits pushed: 1, 2, 3 (from integer), then 4, 5, 6 (from fractional). So digits = [1,2,3,4,5,6] (MSB first). Reverse → [6,5,4,3,2,1] (LSB first). coeff[0] = 6 (least significant). Value = 654321 * 10^-3 = 654.321? No wait.

Hmm, "123.456". The full number is 123456 * 10^-3 = 123.456. The digit string is "123456", which as a number is 123456. LSB first: [6,5,4,3,2,1]. coeff[0] = 6. Value = (6 + 5*10 + 4*100 + 3*1000 + 2*10000 + 1*100000) * 10^-3 = 123456 * 10^-3 = 123.456. Correct!

Good.

Now let me reconsider: the digit string is integer_part_digits followed by fractional_part_digits, MSB first. Reversing gives LSB first. Correct.

Now, arithmetic. Let me implement Add, Sub, Mul.

**Addition**: To add two decimals, align scales. If scales differ, pad the one with smaller scale with zeros at the MSB end (which multiplies by 10 each). Then add coefficients digit by digit.

Wait, padding at MSB end means pushing zeros at the end of the LSB-first vec. Let me verify: coeff [5] (value 5) scale 0, and coeff [3, 7] (value 73) scale 1. To align, the first has smaller scale (0 < 1). Multiply first by 10^(1-0) = 10: push a 0 at end → [5, 0] (value 50), scale 1. Now both scale 1. Add [5,0] + [3,7] = [8, 7] (value 78), scale 1. Result 78 * 10^-1 = 7.8. Let me verify: 5 + 7.3 = 12.3. Hmm, that doesn't match.

Wait, I think I mismatched. Let me redo. coeff [5] scale 0 = 5. coeff [3, 7] scale 1: [3, 7] LSB first = 3 + 7*10 = 73, times 10^-1 = 7.3. So 5 + 7.3 = 12.3.



Time is up. Stop thinking and write the final answer now.