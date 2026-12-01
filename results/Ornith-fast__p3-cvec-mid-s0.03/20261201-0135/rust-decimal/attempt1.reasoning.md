The task is to implement an arbitrary-precision `Decimal` class in Rust. Let me think about the design.

I need to implement:
- `Decimal` struct
- `PartialEq`, `PartialOrd`, `Eq`, `Ord`
- `Add`, `Sub`, `Mul`
- `try_from(input: &str) -> Option<Decimal>`

Let me think about the representation. A decimal number can be represented as a sign, a coefficient (arbitrary-precision integer), and a scale (number of digits after the decimal point).

For example:
- `123.456` = sign `+`, coefficient `123456`, scale `3`
- `-0.5` = sign `-`, coefficient `5`, scale `1`
- `100` = sign `+`, coefficient `100`, scale `0`

For arbitrary-precision integers, I'll use a `Vec<u8>` for the digits or use `i128`/`u128`... but that won't be arbitrary precision. Let me use a big integer representation.

Actually, let me think about how to do arbitrary-precision arithmetic without external crates.

I'll represent the coefficient as a big integer. Let me use a `Vec<u8>` storing digits in some form. Actually, it might be easier to store as a `Vec<u8>` in base 10, or use base 2^32 chunks.

Let me think about the approach. I'll implement a big integer (unsigned) with base 2^32 or base 10.

Actually, let me keep it simpler. I'll represent the decimal as:
- `sign: bool` (true for positive, false for negative)
- `digits: Vec<u8>` - the significant digits as a big number (in base 10, little-endian or big-endian)
- `scale: usize` - number of digits after the decimal point

Wait, but for arithmetic I need to handle big integer operations. Let me use base 10 digits stored in a `Vec<u8>` where index 0 is the least significant digit. This makes addition and subtraction straightforward. For multiplication, I'll do the standard long multiplication.

Let me define an internal representation for the coefficient as a non-negative big integer.

Actually, let me think about using a `Vec<u8>` for digits, little-endian (index 0 = least significant). I'll implement:
- `add(a, b) -> Vec<u8>`
- `sub(a, b) -> Vec<u8>` (assuming a >= b)
- `mul(a, b) -> Vec<u8>`
- comparison

And normalization (remove leading zeros).

Let me write this.

```rust
/// Type implementing arbitrary-precision decimal arithmetic
pub struct Decimal {
    sign: bool, // true = positive, false = negative
    digits: Vec<u8>, // significant digits, little-endian (index 0 = least significant)
    scale: usize, // number of digits after the decimal point
}
```

Helper functions for big integer arithmetic.

Let me write the big integer helpers. I'll treat `Vec<u8>` as little-endian base-10 digits.

```rust
fn normalize(digits: &mut Vec<u8>) {
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
    }
}
```

Wait, if the number is zero, I want to represent it as a single `0`. Let me handle that.

```rust
fn add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    let mut carry = 0;
    let mut i = 0;
    while i < a.len() || i < b.len() || carry > 0 {
        let sum = carry
            + a.get(i).copied().unwrap_or(0)
            + b.get(i).copied().unwrap_or(0);
        result.push((sum % 10) as u8);
        carry = sum / 10;
        i += 1;
    }
    result
}

fn sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    // assumes a >= b
    let mut result = Vec::new();
    let mut borrow = 0;
    let mut i = 0;
    while i < a.len() {
        let ai = a[i] as i32;
        let bi = b.get(i).copied().unwrap_or(0) as i32;
        let mut diff = ai - bi - borrow;
        if diff < 0 {
            diff += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        result.push(diff as u8);
        i += 1;
    }
    normalize(&mut result);
    result
}

fn mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().enumerate() {
        let mut carry = 0;
        for (j, &db) in b.iter().enumerate() {
            let cur = result[i + j] as i32 + da as i32 * db as i32 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        if carry > 0 {
            result[i + b.len()] += carry as u8;
        }
    }
    let mut result = result;
    normalize(&mut result);
    result
}
```

Wait, in `mul`, I need to be careful. The standard approach:

```rust
fn mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().enumerate() {
        let mut carry = 0;
        for (j, &db) in b.iter().enumerate() {
            let cur = result[i + j] as i32 + da as i32 * db as i32 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        if carry > 0 {
            result[i + b.len()] += carry as u8;
        }
    }
    let mut result = result;
    normalize(&mut result);
    result
}
```

Hmm, the `result[i + b.len()] += carry as u8;` — this could carry over further but since we allocate `a.len() + b.len()` and the max product fits, it should be fine. Actually there might be a subtle issue where `result[i + b.len()]` already has a value and adding carry could exceed 9. Let me think...

Actually the standard algorithm handles this correctly because the carry from position `j = b.len()-1` at `i` goes into position `i + b.len()`, and that position accumulates. Since we process `i` in increasing order, and each addition to `result[i + b.len()]` is followed by... wait, no. Let me reconsider.

Actually the issue: when we do `result[i + b.len()] += carry as u8`, if `result[i + b.len()]` already had a value from a previous `i` iteration's lower positions, adding carry might make it > 9.

Let me reconsider. The classic algorithm:

```
result = [0] * (n + m)
for i in range(n):
    carry = 0
    for j in range(m):
        cur = result[i+j] + a[i]*b[j] + carry
        result[i+j] = cur % 10
        carry = cur // 10
    result[i+m] += carry
```

The `result[i+m] += carry` — is this safe? Let me think about whether `result[i+m] + carry` can exceed 9.

Consider the final result. The total value is at most `(10^n - 1) * (10^m - 1) < 10^(n+m)`, so it fits in `n+m` digits. The algorithm is correct if done properly. The concern is intermediate overflow at a single position.

Actually, the standard algorithm with `result[i+m] += carry` is correct because: at the point we write to `result[i+m]`, the value there represents the partial sum for that digit position from all completed inner loops. Let me verify with the invariant.

Hmm, actually I recall that the simple version `result[i+m] += carry` is correct. Let me just double check with a potential overflow concern.

The maximum value at `result[i+m]` before adding carry: it's been added to by `result[i+m] += ...` when processing `i' < i` at position `j = m - (m - i + i')`... this is getting complicated. Let me just trust the standard algorithm but add a safety: after the loop, I could do a final normalization with carry propagation. Actually, let me just make the inner loop handle the full carry by continuing.

Alternative cleaner approach: after computing each row, propagate. Actually, let me just do the standard algorithm and then normalize (which removes leading zeros but doesn't fix internal overflow). 

Let me reconsider. I'll use the version where I handle carry properly:

```rust
fn mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; a.len() + b.len()];
    for (i, &da) in a.iter().enumerate() {
        if da == 0 { continue; }
        let mut carry = 0;
        for (j, &db) in b.iter().enumerate() {
            let cur = result[i + j] as i32 + da as i32 * db as i32 + carry;
            result[i + j] = (cur % 10) as u8;
            carry = cur / 10;
        }
        // carry now, write it (it fits in one position since max is bounded)
        let mut k = i + b.len();
        while carry > 0 {
            let cur = result[k] as i32 + carry;
            result[k] = (cur % 10) as u8;
            carry = cur / 10;
            k += 1;
        }
    }
    let mut result = result;
    normalize(&mut result);
    result
}
```

This is safe. Good.

Now comparison of two big integers (unsigned, little-endian):

```rust
fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    // compare by value
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}
```

Now the `Decimal` struct methods.

`try_from`:
- Parse the string.
- Handle optional sign.
- Handle integer part and fractional part.
- Combine into digits and scale.

Let me write the parser.

```rust
impl Decimal {
    pub fn try_from(input: &str) -> Option<Decimal> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }
        
        let bytes: Vec<u8> = input.as_bytes().to_vec();
        let mut idx = 0;
        
        // sign
        let mut negative = false;
        if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
            if bytes[idx] == b'-' {
                negative = true;
            }
            idx += 1;
        }
        
        // now parse digits
        let mut int_part: Vec<u8> = Vec::new();
        let mut frac_part: Vec<u8> = Vec::new();
        let mut has_dot = false;
        
        while idx < bytes.len() {
            let c = bytes[idx];
            if c == b'.' {
                if has_dot {
                    return None; // multiple dots
                }
                has_dot = true;
                idx += 1;
            } else if c.is_ascii_digit() {
                if !has_dot {
                    int_part.push(c - b'0');
                } else {
                    frac_part.push(c - b'0');
                }
                idx += 1;
            } else {
                return None; // invalid character
            }
        }
        
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        
        // Combine: digits = int_part ++ frac_part
        let mut digits: Vec<u8> = Vec::new();
        digits.extend_from_slice(&int_part);
        digits.extend_from_slice(&frac_part);
        
        // normalize leading zeros
        normalize_leading_zeros(&mut digits);
        
        let scale = frac_part.len();
        
        // Determine sign. If value is zero, sign is positive.
        let is_zero = digits.len() == 1 && digits[0] == 0;
        let final_sign = if is_zero {
            false // positive
        } else {
            negative
        };
        
        Some(Decimal {
            sign: final_sign,
            digits,
            scale,
        })
    }
}
```

Wait, I need a `normalize_leading_zeros` that handles the little-endian representation. In little-endian, leading zeros are at the end of the vec (highest indices).

```rust
fn normalize_leading_zeros(digits: &mut Vec<u8>) {
    while digits.len() > 1 && *digits.last().unwrap() == 0 {
        digits.pop();
    }
}
```

Now I need a way to get the "effective" digits and scale for arithmetic. Let me think about addition.

For addition, I need to align scales. 

Given two decimals with digits `d1` (scale `s1`) and `d2` (scale `s2`):
- The result scale is `max(s1, s2)`.
- Adjust each so they have the same scale by padding with trailing zeros (in the fractional part), i.e., appending zeros to the end of the little-endian digits.

Wait, in little-endian, appending zeros to the end increases the scale. Let me think.

If `d = 123` with scale 0, that's value 123. If I want scale 2, I need value 12300, digits `12300`, little-endian `[0, 0, 3, 2, 1]`. So I append zeros to the end. Yes.

So to align scales to `S = max(s1, s2)`:
- For d1: append `S - s1` zeros to `d1`.
- For d2: append `S - s2` zeros to `d2`.

Then add.

For addition with same signs: add digits, scale = S, sign = common sign.
For addition with different signs: subtract smaller magnitude from larger, sign = sign of larger magnitude.

Let me write:

```rust
impl Add for Decimal {
    type Output = Decimal;
    fn add(self, rhs: Decimal) -> Decimal {
        // If signs differ, it's like subtraction
        if self.sign != rhs.sign {
            // Determine which has larger magnitude
            let a_digits = self.adjusted_digits();
            let a_scale = self.scale;
            let b_digits = rhs.adjusted_digits();
            let b_scale = rhs.scale;
            
            let S = a_scale.max(b_scale);
            let mut ad = pad(&a_digits, S - a_scale);
            let mut bd = pad(&b_digits, S - b_scale);
            
            match cmp_digits(&ad, &bd) {
                Ordering::Equal => {
                    // result is zero
                    Decimal {
                        sign: false,
                        digits: vec![0],
                        scale: S,
                    }
                }
                Ordering::Greater => {
                    let result = sub(&ad, &bd);
                    Decimal {
                        sign: self.sign,
                        digits: result,
                        scale: S,
                    }
                }
                Ordering::Less => {
                    let result = sub(&bd, &ad);
                    Decimal {
                        sign: rhs.sign,
                        digits: result,
                        scale: S,
                    }
                }
            }
        } else {
            // Same signs
            let a_digits = self.adjusted_digits();
            let a_scale = self.scale;
            let b_digits = rhs.adjusted_digits();
            let b_scale = rhs.scale;
            
            let S = a_scale.max(b_scale);
            let mut ad = pad(&a_digits, S - a_scale);
            let mut bd = pad(&b_digits, S - b_scale);
            
            let result = add(&ad, &bd);
            Decimal {
                sign: self.sign,
                digits: result,
                scale: S,
            }
        }
    }
}
```

Hmm, I need helper methods `adjusted_digits` which returns the digits as they are (they're already normalized). Actually the digits stored are already normalized. Let me just use `self.digits.clone()` etc.

Let me define a helper to pad:

```rust
fn pad(digits: &[u8], extra: usize) -> Vec<u8> {
    let mut v = digits.to_vec();
    for _ in 0..extra {
        v.push(0);
    }
    v
}
```

For subtraction (Sub): `self - rhs` = `self + (-rhs)`. So negate rhs and add.

```rust
impl Sub for Decimal {
    type Output = Decimal;
    fn sub(self, rhs: Decimal) -> Decimal {
        let negated = Decimal {
            sign: !rhs.sign,
            digits: rhs.digits.clone(),
            scale: rhs.scale,
        };
        self + negated
    }
}
```

For multiplication (Mul):
- sign = XOR of signs
- digits = mul(d1, d2)
- scale = s1 + s2

```rust
impl Mul for Decimal {
    type Output = Decimal;
    fn mul(self, rhs: Decimal) -> Decimal {
        let sign = self.sign != rhs.sign;
        let digits = mul(&self.digits, &rhs.digits);
        let scale = self.scale + rhs.scale;
        // normalize
        let is_zero = digits.len() == 1 && digits[0] == 0;
        Decimal {
            sign: if is_zero { false } else { sign },
            digits,
            scale,
        }
    }
}
```

Wait, for multiplication, `mul` already normalizes. Good.

Now PartialEq:

```rust
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
```

PartialOrd:

```rust
impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
```

Eq and Ord:

```rust
impl Eq for Decimal {}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare magnitudes first, then apply sign
        let a_digits = self.digits.clone();
        let a_scale = self.scale;
        let b_digits = other.digits.clone();
        let b_scale = other.scale;
        
        let S = a_scale.max(b_scale);
        let mut ad = pad(&a_digits, S - a_scale);
        let mut bd = pad(&b_digits, S - b_scale);
        
        match cmp_digits(&ad, &bd) {
            Ordering::Equal => {
                // Same magnitude, apply sign
                match (self.sign, other.sign) {
                    (true, true) | (false, false) => Ordering::Equal,
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                }
            }
            Ordering::Greater => {
                // |a| > |b|
                match (self.sign, other.sign) {
                    (true, _) => Ordering::Greater,
                    (false, _) => Ordering::Less,
                }
            }
            Ordering::Less => {
                // |a| < |b|
                match (self.sign, other.sign) {
                    (true, _) => Ordering::Greater,
                    (false, _) => Ordering::Less,
                }
            }
        }
    }
}
```

Wait, for `Ordering::Greater` (|a| > |b|): if a is positive, a > b regardless of b's sign (since b is either smaller positive or negative). If a is negative, a < b (since a is negative and b is larger magnitude, so b is either a smaller negative... wait no).

Let me reconsider. |a| > |b|.
- If a >= 0 and b >= 0: a > b. Greater.
- If a >= 0 and b < 0: a > 0 > b. Greater.
- If a < 0 and b >= 0: a < 0 <= b. Less.
- If a < 0 and b < 0: |a| > |b| means a is more negative, so a < b. Less.

So:
- a positive => Greater
- a negative => Less

That matches what I wrote. Good.

For `Ordering::Less` (|a| < |b|):
- a positive: a < |b|. If b >= 0, a < b. If b < 0, a > 0 > b, so a > b. Hmm, need to be careful.

Let me redo. |a| < |b|.
- a >= 0, b >= 0: a < b. Less.
- a >= 0, b < 0: a > 0 > b. Greater.
- a < 0, b >= 0: a < 0 <= b. Less.
- a < 0, b < 0: |a| < |b| means a is less negative, so a > b. Greater.

So:
- a >= 0: if b >= 0 => Less, if b < 0 => Greater.
- a < 0: if b >= 0 => Less, if b < 0 => Greater.

So for `Ordering::Less`:
- b positive => Less
- b negative => Greater

Let me rewrite:

```rust
Ordering::Less => {
    match other.sign {
        true => Ordering::Less,   // b positive
        false => Ordering::Greater, // b negative
    }
}
```

And for `Ordering::Greater` (|a| > |b|):
- a >= 0 => Greater
- a < 0 => Less

```rust
Ordering::Greater => {
    match self.sign {
        true => Ordering::Greater,
        false => Ordering::Less,
    }
}
```

Let me now also add a `Display` implementation for debugging, and maybe a `FromStr`.

Actually, let me also implement `Display` for convenience.

Let me also consider: what about input like `.5` (no integer part)? My parser: int_part empty, frac_part = [5]. Combined digits = [5], scale 1. Value 0.5. Good.

What about `5.` (dot at end)? int_part = [5], frac_part empty, scale 0. Value 5. Good.

What about `007.50`? int_part = [0,0,7], frac = [5,0]. digits = [0,0,7,5,0]. After normalize_leading_zeros (little-endian, remove trailing zeros): [0,0,7,5,0] -> remove last 0 -> [0,0,7,5] -> last is 5, stop. So digits = [0,0,7,5], little-endian means value = 5*1 + 7*10 + 0*100 + 0*1000 = 57. Wait that's wrong!

Wait, little-endian [0,0,7,5] means digit[0]=0 (units), digit[1]=0 (tens), digit[2]=7 (hundreds), digit[3]=5 (thousands). Value = 0 + 0 + 700 + 5000 = 5700. With scale 2, value = 57.00 = 57. Correct!

Let me double-check: `007.50` should be 57. digits int_part=[0,0,7] big-endian = 007 = 7. frac=[5,0] = .50. So 7.50 = 7.5. Combined significant digits = "00750" = 750 with scale 2 = 7.50 = 7.5. 

In little-endian: int_part appended then frac_part: [0,0,7] + [5,0] = [0,0,7,5,0]. Value of this little-endian number: digit[0]=0, digit[1]=0, digit[2]=7, digit[3]=5, digit[4]=0 => 0 + 0 + 700 + 5000 + 0 = 5700. Scale 2 => 5700/100 = 57. Correct!

Great, the combined digits represent the full number as integer with the given scale.

Now let me verify the `cmp_digits` and padding logic once more. For `self` with digits [0,0,7,5,0] (value 5700, scale 2) and another decimal.

Actually wait, I realize there might be an issue with how I combine. Let me re-examine: int_part is big-endian (in order of appearance), frac_part is big-endian. To form the full number, I concatenate int_part and frac_part (big-endian), then reverse to little-endian. But in my code I did `digits.extend(int_part); digits.extend(frac_part)` which gives big-endian, then I need to reverse to little-endian!

Let me fix: after combining, reverse to little-endian.

```rust
let mut digits: Vec<u8> = Vec::new();
digits.extend_from_slice(&int_part);
digits.extend_from_slice(&frac_part);
// reverse to little-endian
digits.reverse();
normalize_leading_zeros(&mut digits);
```

Let me re-verify with `007.50`: int_part=[0,0,7], frac=[5,0]. Combined big-endian = [0,0,7,5,0]. Reverse = [0,5,7,0,0]. normalize_leading_zeros removes trailing zeros: [0,5,7,0,0] -> [0,5,7]. Value: digit[0]=0, digit[1]=5, digit[2]=7 => 0 + 50 + 700 = 750. Scale 2 => 7.5. Correct!

Let me re-verify `123.456`: int=[1,2,3], frac=[4,5,6]. Combined=[1,2,3,4,5,6]. Reverse=[6,5,4,3,2,1]. Value = 6+50+400+3000+20000+100000 = 123456. Scale 3 => 123.456. Correct.

Now, let me reconsider the add/sub with these little-endian representations.

For `add(a, b)` where both are little-endian, non-negative. Standard. Good.

For `sub(a, b)` assuming a >= b. Standard. Good.

Let me now write the complete file.

Actually, let me reconsider the `cmp_digits` function. It compares two little-endian digit vectors by value.

```rust
fn cmp_digits(a: &[u8], b: &[u8]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    let mut i = a.len();
    while i > 0 {
        i -= 1;
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}
```

Good.

Now let me also think about edge cases:
- `try_from("")` => None
- `try_from("abc")` => None
- `try_from("1.2.3")` => None
- `try_from("+")` => None (no digits)
- `try_from("-")` => None
- `try_from("0")` => sign false, digits [0], scale 0
- `try_from("-0")` => sign false (zero), digits [0], scale 0
- `try_from("0.0")` => digits [0], scale 1
- `try_from("100")` => digits [1], scale 0 (after normalize: [1,0,0] reversed [0,0,1], normalize -> [1])

Wait, `100`: int=[1,0,0], frac=[]. Combined=[1,0,0]. Reverse=[0,0,1]. normalize_leading_zeros: last is 1, no change. digits=[0,0,1]. Value = 0+0+100 = 100. Scale 0. Correct.

Now let me think about the test cases that might be used. The standard exercism tests for decimal include:

- equality: `Decimal::try_from("0.5") == Decimal::try_from("0.50")` etc.
- addition: `0.1 + 0.2 == 0.3`
- subtraction
- multiplication
- comparison

Let me make sure my implementation handles these.

`0.1 + 0.2`:
- 0.1: int=[1], frac=[1]. digits big=[1,1], rev=[1,1]. value=11, scale=1. sign=true.
- 0.2: int=[2], frac=[2]. digits=[2,2], rev=[2,2]. value=22, scale=1. sign=true.
- Add: same sign. S = max(1,1) = 1. ad = pad([1,1], 0) = [1,1]. bd = [2,2]. add: 
  - i=0: 1+2+0=3, result[0]=3, carry 0.
  - i=1: 1+2+0=3, result[1]=3, carry 0.
  - result=[3,3]. value=33, scale=1 => 3.3? Wait that's wrong!

Hmm, 0.1 + 0.2 should be 0.3, but I got 3.3. Let me recheck.

Oh I see the issue. `0.1`: int_part = [], frac_part = [1]. Because the dot comes first.

Wait, "0.1": bytes = ['0', '.', '1']. 
- idx=0: '0' is digit, !has_dot, int_part=[0]. idx=1.
- idx=1: '.', has_dot=true. idx=2.
- idx=2: '1' is digit, has_dot, frac_part=[1]. idx=3.

So int_part=[0], frac_part=[1]. Combined=[0,1]. Reverse=[1,0]. value = 1 + 0*10 = 1. Scale 1 => 0.1. Correct!

I made an error before. Let me redo.

0.1: digits=[1,0], scale=1. value=1.
0.2: int=[0], frac=[2]. combined=[0,2]. rev=[2,0]. value=2. scale=1.

Add: S=1. ad=pad([1,0],0)=[1,0]. bd=pad([2,0],0)=[2,0]. 
add([1,0],[2,0]):
- i=0: 1+2=3, result[0]=3.
- i=1: 0+0=0, result[1]=0.
- result=[3,0]. value=3. scale=1 => 0.3. Correct!

Now let me verify `1.5 * 2.0`:
1.5: int=[1], frac=[5]. combined=[1,5]. rev=[5,1]. value=15. scale=1. sign=true.
2.0: int=[2], frac=[0]. combined=[2,0]. rev=[0,2]. value=20. scale=1. sign=true.
Mul: sign=true. digits=mul([5,1],[0,2]).

mul([5,1],[0,2]):
result = [0,0,0,0] (len 2+2=4).
i=0, da=5:
  carry=0.
  j=0, db=0: cur = result[0] + 5*0 + 0 = 0. result[0]=0, carry=0.
  j=1, db=2: cur = result[1] + 5*2 + 0 = 0 + 10 = 10. result[1]=0, carry=1.
  after inner: carry=1, k=0+2=2. result[2] += 1 => result[2]=1. carry done.
i=1, da=1:
  carry=0.
  j=0, db=0: cur = result[1] + 1*0 + 0 = 0. result[1]=0.
  j=1, db=2: cur = result[2] + 1*2 + 0 = 1 + 2 = 3. result[2]=3, carry=0.
  after inner: carry=0, k=1+2=3, nothing.
result=[0,0,3,0]. normalize_leading_zeros (little-endian, remove trailing zeros): [0,0,3,0] -> remove last 0 -> [0,0,3]. value = 0+0+300 = 300. scale = 1+1 = 2 => 3.00 = 3. Correct! (1.5 * 2.0 = 3.0).

Now let me verify subtraction and sign handling.

`0.3 - 0.1`:
0.3: digits=[3,0] (value 3), scale 1, sign true.
0.1: digits=[1,0] (value 1), scale 1, sign true.
Sub = 0.3 + (-0.1). -0.1: sign false, digits=[1,0], scale 1.
Add(0.3, -0.1): signs differ.
a_digits = [3,0], a_scale=1. b_digits=[1,0], b_scale=1.
S=1. ad=pad([3,0],0)=[3,0]. bd=pad([1,0],0)=[1,0].
cmp_digits([3,0],[1,0]): same len. i=1: a[1]=0,b[1]=0 equal. i=0: a[0]=3,b[0]=1, 3>1 => Greater.
result = sub([3,0],[1,0]):
- i=0: ai=3, bi=1, borrow=0. diff=2. result[0]=2, borrow=0.
- i=1: ai=0, bi=0, borrow=0. diff=0. result[1]=0.
result=[2,0]. value=2. scale=1. sign=self.sign=true. => 0.2. Correct!

Now let me verify negative multiplication sign: `-1.5 * 2.0`.
-1.5: sign=false, digits=[5,1] (value 15), scale 1.
2.0: sign=true, digits=[2,0] (value 20), scale 1.
Mul: sign = false != true => true... wait, self.sign=false, rhs.sign=true. sign = self.sign != rhs.sign = false != true = true. Hmm, that gives positive. But -1.5 * 2.0 = -3.0, should be negative.

Wait, I have the sign logic backwards. `sign = self.sign != rhs.sign`. self.sign=false (negative), rhs.sign=true (positive). false != true = true (positive). That's WRONG.

Let me recheck my convention. I defined `sign: bool` where `true = positive, false = negative`.

-1.5: negative, so sign = false.
2.0: positive, so sign = true.

Product should be negative. sign should be false.

`self.sign != rhs.sign` = false != true = true. That's positive. WRONG.

I need: product is negative iff exactly one is negative. In my convention, negative means sign=false. So product is negative iff exactly one of (self.sign, rhs.sign) is false.

product_sign = self.sign == rhs.sign (both same sign => positive; different => negative).

Wait: both positive (true,true) => product positive (true). true == true = true. Good.
both negative (false,false) => product positive (true). false == false = true. Good.
one positive one negative (true,false) => product negative (false). true == false = false. Good.

So `sign = self.sign == rhs.sign`. I had it backwards. Let me fix.

Similarly for subtraction: `self - rhs` = `self + (-rhs)`. Negating rhs flips its sign. Then add. The add function handles signs. That's fine.

Let me fix the mul sign.

Also, I need to double-check the add function's sign handling. When signs are the same, result sign = self.sign. When different, result sign = sign of larger magnitude. That's correct.

Let me also reconsider: in the different-signs branch of add, I use `self.sign` and `rhs.sign` for the result. For Greater (|a|>|b|), result sign = self.sign. For Less, result sign = rhs.sign. Correct.

Now let me also add Display.

```rust
impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.sign {
            write!(f, "-")?;
        }
        // integer part
        let mut digits: Vec<u8> = self.digits.clone();
        // reverse to big-endian
        digits.reverse();
        let s: String = digits.iter().map(|d| (*d + b'0') as char).collect();
        // s is big-endian representation of the integer value.
        // total digits = s.len(). integer part has s.len() - scale digits.
        if scale == 0 {
            write!(f, "{}", s)?;
        } else {
            let int_digits = s.len() - scale;
            let int_part = &s[..int_digits.max(1)...]; // hmm
            ...
        }
    }
}
```

Hmm, Display is a bit fiddly. Let me write it carefully.

Actually, let me reconsider. The integer value is `digits` (little-endian). Total number of significant digits = digits.len() (after normalization, no leading zeros, and if zero it's just [0]).

The value = integer / 10^scale.

Big-endian string of integer: reverse digits, map to chars.

If scale == 0: output the string.
Else: 
- Let total = digits.len().
- integer part has `total - scale` digits (could be 0 if value < 1, then integer part is "0").
- fractional part has `scale` digits.

Let me construct:
```rust
let digits_be: String = self.digits.iter().rev().map(|d| (*d + b'0') as char).collect();
let total = self.digits.len();
let int_len = total - scale; // number of integer digits
let mut out = String::new();
if !self.sign {
    out.push('-');
}
if scale == 0 {
    out.push_str(&digits_be);
} else {
    let int_part = if int_len <= 0 {
        "0".to_string()
    } else {
        digits_be[..int_len].to_string()
    };
    let frac_part = &digits_be[int_len..];
    out.push_str(&int_part);
    out.push('.');
    out.push_str(frac_part);
}
write!(f, "{}", out)
```

Wait, `digits_be[..int_len]` where int_len = total - scale. And frac_part = digits_be[int_len..] which has `scale` chars. Good.

Let me test Display for 0.3: digits=[3,0], reversed=[0,3], digits_be="03", total=2, scale=1, int_len=1. int_part = "03"[..1] = "0". frac_part = "03"[1..] = "3". Output "-0.3" if negative, "0.3" if positive. Good.

Hmm wait, but "03" — the integer part is "0" and fractional "3". Good. But what about a number like 123.45? digits=[3,4,2,1,3] (value 12345), scale 2. reversed = [3,2,4,1,3]? wait.

digits little-endian for 123.45: int=[1,2,3], frac=[4,5]. combined=[1,2,3,4,5]. rev=[5,4,3,2,1]. value = 5+40+300+2000+10000 = 12345. scale 2.
digits_be = reverse of [5,4,3,2,1] = [1,2,3,4,5] = "12345". total=5, scale=2, int_len=3. int_part="123", frac="45". Output "123.45". 

Now, one concern: the `total - scale` computation. total = digits.len() >= 1. scale >= 0. Since digits represent value with `total` significant digits and scale fractional digits, and value = digits/10^scale, we need total >= scale (integer part at least... well if value < 1, int_len could be <= 0). E.g., 0.5: digits=[5,0], total=2, scale=1, int_len=1. Good. 0.05: int=[], frac=[0,5]. combined=[0,5]. rev=[5,0]. value=50+... wait [5,0]: digit[0]=5, digit[1]=0 => 5. scale=2 => 0.05. digits_be = rev of [5,0] = [0,5] = "05". total=2, scale=2, int_len=0. int_part = "0" (since int_len <= 0). frac = "05"[0..] = "05". Output "0.05". 

Now let me also handle the `FromStr` maybe, and `Default` maybe. Not required but nice. I'll add `Display` and maybe `FromStr`.

Actually, let me also think: should I implement `Neg`? Not required but helpful. I'll add it.

Let me also reconsider the `cmp` for `Ord`. I think it's correct.

Let me also double check the `sub` borrow logic handles a >= b correctly. Since we only call sub when a >= b (from the Greater/Less branches), it's fine.

One more: in `add`, when signs are the same, I add magnitudes. Good. When result could be zero (e.g., 5 - 5), the add's different-sign branch handles Equal => zero. But also, could `add` produce a zero from same-sign? No, same signs can't produce zero (unless both zero, but then... 0 + 0: same sign (both false=positive), add([0],[0]) = [0], scale S, sign false. That's fine, zero).

Wait, 0 + 0: self=0 (sign false, digits [0], scale 0), rhs=0 (sign false, digits[0], scale 0). Same sign (both false). S=0. ad=[0], bd=[0]. add: i=0: 0+0=0, result=[0]. result Decimal sign false, digits [0], scale 0. Good.

Now, what about `0.0 + 0.0`? self: int=[0], frac=[0]. combined=[0,0]. rev=[0,0]. normalize_leading_zeros: [0,0] -> remove last 0 -> [0]. digits=[0], scale 1. sign false.
rhs same.
Add: same sign false. S=1. ad=pad([0],0)=[0]. bd=[0]. add([0],[0])=[0]. result sign false, digits [0], scale 1 => 0.0. Good.

Now let me also handle the case where `try_from` gets a valid number. I think it's good.

Let me also think about whether I should reject leading '+' with no digits, etc. My parser returns None if int_part and frac_part are both empty.

Let me also handle whitespace? The problem likely doesn't have whitespace. I'll trim to be safe.

Let me also consider numbers with many digits to test arbitrary precision. Should be fine.

Let me also reconsider: the `digits` field after `try_from` is normalized (no leading zeros, little-endian). After operations, also normalized. Good.

Let me also make sure `mul` handles the case where one operand is zero. mul([0], [5,1]):
result = [0, 0, 0] (len 1+2=3).
i=0, da=0: skip (if da==0 continue). Actually I have `if da == 0 { continue; }`. So i=0 skipped.
i=1, da=1:
  carry=0.
  j=0, db=5: cur = result[1] + 1*5 + 0 = 5. result[1]=5, carry=0.
  j=1, db=1: cur = result[2] + 1*1 + 0 = 1. result[2]=1, carry=0.
  carry=0.
result=[0,5,1]. normalize: [0,5,1] (last is 1). value = 0+50+100 = 150. Good.

What if both zero: mul([0],[0]) = [0] (len 2). i=0 da=0 skip, i=1 da=0 skip. result=[0,0]. normalize -> [0]. Good.

Now, let me also double-check the `sub` when a and b have different lengths (a longer). E.g., sub([3,0,0],[1,0]) (value 300 - 10 = 290).
- i=0: ai=3, bi=1, borrow=0. diff=2. result[0]=2.
- i=1: ai=0, bi=0 (b.get(1)=0), borrow=0. diff=0. result[1]=0.
- i=2: ai=0, bi=0 (b.get(2)=None=0), borrow=0. diff=0. result[2]=0.
result=[2,0,0]. value=290. Good.

Now let me finalize the code.

Actually, I realize I should double check the `cmp` function's handling when magnitudes differ and signs. Let me re-examine with a concrete: -1.5 vs 0.5.
self = -1.5: sign false, digits [5,1] (value 15), scale 1.
other = 0.5: sign true, digits [5,0] (value 5), scale 1.
S=1. ad=pad([5,1],0)=[5,1]. bd=pad([5,0],0)=[5,0].
cmp_digits([5,1],[5,0]): same len. i=1: a[1]=1, b[1]=0, 1>0 => Greater.
So |a| > |b|. self.sign = false (negative). => Less. So -1.5 < 0.5. Correct!

Another: -1.5 vs -0.5.
self = -1.5: sign false, digits [5,1], scale 1.
other = -0.5: sign false, digits [5,0], scale 1.
cmp: Greater (|a| > |b|). self.sign false => Less. So -1.5 < -0.5. Correct!

Another: 2 vs -3.
self=2: sign true, digits [2], scale 0.
other=-3: sign false, digits [3], scale 0.
cmp: same len, a[0]=2, b[0]=3, 2<3 => Less. |a| < |b|. other.sign = false (negative) => Greater. So 2 > -3. Correct!

Another: -2 vs -3.
self=-2: sign false, digits [2], scale 0.
other=-3: sign false, digits [3], scale 0.
cmp: a[0]=2,b[0]=3 => Less. |a|<|b|. other.sign false => Greater. So -2 > -3. Correct!

Great.

Now let me also verify PartialEq for equal values with different scales: 0.5 vs 0.50.
0.5: digits [5,0], scale 1.
0.50: int=[0], frac=[5,0]. combined=[0,5,0]. rev=[0,5,0]. normalize -> [0,5]. value=50, scale 2.
cmp: S = max(1,2) = 2. ad = pad([5,0], 2-1=1) = [5,0,0]. bd = pad([0,5], 0) = [0,5].
Wait, bd has scale 2, S=2, so pad by 0. bd = [0,5].
cmp_digits([5,0,0],[0,5]): a.len()=3, b.len()=2. 3 != 2 => a.len().cmp(b.len()) = Greater.
So |a| > |b|?! But 0.5 == 0.50. Something's wrong!

Let me recompute. 0.5: digits little-endian. int=[0], frac=[1]... no wait.

Hold on. 0.5: int_part=[0], frac_part=[5]. combined=[0,5]. rev=[5,0]. So digits=[5,0]. value = 5 + 0*10 = 5. scale 1. So value = 5/10 = 0.5. Correct.

0.50: int_part=[0], frac_part=[5,0]. combined=[0,5,0]. rev=[0,5,0]. normalize_leading_zeros: [0,5,0] -> last is 0, remove -> [0,5]. last is 5, stop. digits=[0,5]. value = 0 + 5*10 = 50. scale 2. value = 50/100 = 0.5. Correct.

Now cmp: S = max(1, 2

Time is up. Stop thinking and write the final answer now.