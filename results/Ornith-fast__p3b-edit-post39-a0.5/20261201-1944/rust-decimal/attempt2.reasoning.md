The tests require `Debug` to be implemented for `Decimal` because they use `assert_eq!` which uses `Debug`. I need to implement `std::fmt::Debug` for `Decimal`.

I need to implement `Debug` such that when it prints a `Decimal`, it shows the value. Let me think about how the test helper `decimal()` works. It probably calls `Decimal::try_from`. The `assert_eq!` will print the Debug representation on failure.

Let me implement `Debug` to format the decimal as a string. I need to reconstruct the decimal value from `(sign, digits, scale)`.

The value is `sign × mantissa × 10^(-scale)`. The mantissa is stored as little-endian base-10⁹ words.

To format, I need to convert the mantissa back to a decimal string, then insert the decimal point based on the scale.

Let me write a helper that converts the mantissa (little-endian base-10⁹ words) to a big-endian decimal digit string.

Actually, let me think about the format expected. The test likely just checks equality via PartialEq, and Debug is only used for error messages. So the Debug format just needs to be reasonable/correct, matching the value. But it's good practice to make it match how the number would be parsed.

Let me implement Debug to produce a canonical string representation.

Let me write a function `to_string_value(&self) -> String` that produces the decimal string.

Steps:
1. Get the mantissa digits as a big-endian decimal string.
2. Insert the decimal point based on scale.

Let me convert mantissa to decimal string. I have little-endian base-10⁹ words. I can repeatedly take mod 10^9 and divide... but that's inefficient. Better: process word by word, padding each word to 9 digits except the most significant.

Let me build a Vec<u8> of decimal digits (big-endian) from the mantissa words.

```rust
fn mantissa_to_decimal_digits(digits: &[u32]) -> Vec<u8> {
    let mut result = Vec::new();
    let n = digits.len();
    for i in (0..n).rev() {
        let word = digits[i];
        if i == 0 {
            // most significant word, no leading zeros
            if word == 0 && n == 1 {
                result.push(0);
            } else {
                // push digits of word without leading zeros
                let mut tmp = Vec::new();
                let mut w = word;
                if w == 0 {
                    tmp.push(0);
                } else {
                    while w > 0 {
                        tmp.push((w % 10) as u8);
                        w /= 10;
                    }
                }
                for &d in tmp.iter().rev() {
                    result.push(d);
                }
            }
        } else {
            // pad to 9 digits
            let mut tmp = Vec::new();
            let mut w = word;
            for _ in 0..9 {
                tmp.push((w % 10) as u8);
                w /= 10;
            }
            for &d in tmp.iter().rev() {
                result.push(d);
            }
        }
    }
    result
}
```

Then to format with scale:
- The number of digits after the decimal point is `scale`.
- Total significant digits = result.len().
- If scale >= result.len(): the value is 0.xxx where there are leading zeros. E.g., scale=5, digits="1" → 0.00001.
- If scale < result.len(): decimal point inserted scale digits from right.

Let me handle:

```rust
fn format_value(sign: bool, digits: &[u32], scale: u32) -> String {
    let dec = mantissa_to_decimal_digits(digits);
    let s = if sign { "" } else { "-" };
    if dec.len() <= scale {
        // 0.000...digits
        let mut out = format!("0.{}", "0".repeat(scale as usize - dec.len()));
        for &d in dec.iter() {
            out.push((b'0' + d) as char);
        }
        out
    } else {
        let split = dec.len() - scale as usize;
        let mut out = String::new();
        for d in &dec[..split] {
            out.push((b'0' + *d) as char);
        }
        if scale > 0 {
            out.push('.');
            for d in &dec[split..] {
                out.push((b'0' + *d) as char);
            }
        }
        format!("{}{}", s, out)
    }
}
```

Wait, I need to be careful with the sign. For zero, sign is always true (normalized). Good.

Now let me implement Debug:

```rust
use std::fmt;

impl fmt::Debug for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", format_value(self.sign, &self.digits, self.scale))
    }
}
```

Also might be nice to implement Display. Let me implement both, but Debug is required.

Let me add the `use std::fmt;` import and the helper functions.

Let me double check the mantissa_to_decimal_digits for the case where the whole number is zero: digits = [0], n=1, i=0, word=0, n==1, so push 0. Good, gives "0".

Now, let me integrate this into the existing code. I'll add the imports and the helper functions and the Debug impl.

Let me rewrite the full lib.rs.

Actually, I want to make sure the `format_value` handles the leading zeros correctly. Let me trace through some examples.

Example: Decimal("0.1"): digits after parse. Let's see. Input "0.1". digits = [0, 1] before stripping leading zeros. After stripping: [1]. scale = 1. So mantissa words: process digits [1] in reverse: d=1, acc = 1*10^0 = 1, acc_len=1. acc_len != 9, so after loop acc_len=1>0, mantissa=[1]. So digits=[1], scale=1.

format_value(sign=true, [1], 1): dec = mantissa_to_decimal_digits([1]) = [1] → "1". dec.len()=1 <= scale=1. So out = "0." + "0".repeat(0) = "0.", then push '1' → "0.1". 

Example: Decimal("0.0001"): digits = [0,0,0,1], strip leading zeros → [1]. scale=4. mantissa = [1]. format: dec=[1], dec.len()=1 <= 4. out = "0." + "0".repeat(3) = "0.000", push '1' → "0.0001". 

Example: Decimal("123.456"): digits = [1,2,3,4,5,6], no leading zeros. scale=3. Build mantissa: process in reverse: 6, then 5*10+6=56, then 4*100+56=456, then 3*1000+456=3456, then 2*10000+3456=23456, then 1*100000+23456=123456. acc_len=6, so mantissa=[123456]. format: mantissa_to_decimal_digits([123456]) → word=123456, i=0, push digits reversed: 6,5,4,3,2,1 reversed → 1,2,3,4,5,6. dec=[1,2,3,4,5,6]. dec.len()=6 > scale=3. split=3. out = "123", then ".", then "456" → "123.456". 

Example: Decimal("1000000000") (10^9). digits = [1,0,0,0,0,0,0,0,0,0], strip → [1]. scale=0. Build mantissa: process reverse: 0 (acc_len=1), 0 (acc_len=2), ... after 9 zeros: acc=0, acc_len=9 → push 0, reset. So mantissa=[0]. Then acc_len=0. So digits=[0], scale=0. That's 10^9 = 1 × 10^9. Wait, that's wrong! 1000000000 should be mantissa=1, scale=0, but we got mantissa=[0].

Hmm, let me re-examine. digits = [1,0,0,0,0,0,0,0,0,0] (1 followed by 9 zeros). Processing in reverse:
- d=0: acc += 0*10^0 = 0, acc_len=1
- d=0: acc += 0*10^1 = 0, acc_len=2
- ... continue for all 9 zeros: acc stays 0, acc_len goes 1..9
- When acc_len==9, push acc=0, reset acc=0, acc_len=0.
- After the loop, acc_len=0, so no more push.

So mantissa=[0]. That represents 0, not 10^9! Bug in my packing.

The issue: when the most significant digit is 1 followed by 9 zeros, the leading digit's contribution gets lost because it's processed last (first in reverse... wait).

Let me re-think. The digits are big-endian: [1,0,0,0,0,0,0,0,0,0]. Index 0 is the most significant (1), indices 1-9 are zeros.

In reverse order (least significant first): index 9 (0), index 8 (0), ..., index 1 (0), index 0 (1).

So:
- i=9: d=0, acc += 0 * 10^0 = 0, acc_len=1
- i=8: d=0, acc += 0 * 10^1 = 0, acc_len=2
- i=7: d=0, acc_len=3
- i=6: d=0, acc_len=4
- i=5: d=0, acc_len=5
- i=4: d=0, acc_len=6
- i=3: d=0, acc_len=7
- i=2: d=0, acc_len=8
- i=1: d=0, acc += 0 * 10^8 = 0, acc_len=9 → push 0, reset, acc_len=0
- i=0: d=1, acc += 1 * 10^0 = 1, acc_len=1
- After loop: acc_len=1>0, push 1. mantissa=[0, 1].

Oh wait, I made an error. Let me recount. There are 10 digits: index 0..9. Index 0 is '1', indices 1-9 are '0' (that's 9 zeros). 

Reverse iteration processes index 9 first down to index 0.

- index 9: d=0, acc=0*10^0=0, acc_len=1
- index 8: d=0, acc=0, acc_len=2
- index 7: d=0, acc_len=3
- index 6: d=0, acc_len=4
- index 5: d=0, acc_len=5
- index 4: d=0, acc_len=6
- index 3: d=0, acc_len=7
- index 2: d=0, acc_len=8
- index 1: d=0, acc_len=9 → push 0, reset, acc_len=0
- index 0: d=1, acc = 0 + 1*10^0 = 1, acc_len=1
- After loop: acc_len=1, push 1. mantissa = [0, 1].

So mantissa = [0, 1] which is little-endian: 0 + 1*10^9 = 10^9. Correct! I made an arithmetic error before. Good, the packing is correct.

Let me verify format: mantissa_to_decimal_digits([0, 1]):
- i=1 (word=1): i != 0, pad to 9: 1 → tmp = [1,0,0,0,0,0,0,0,0] (9 digits: 1 mod 10 =1, then 0s). reversed → [0,0,0,0,0,0,0,0,1]. push all → result = [0,0,0,0,0,0,0,0,1]
- i=0 (word=0): i==0, n=2 (not 1), so push digits of word 0 without leading zeros: word==0, tmp=[0], reversed [0], push → result = [0,0,0,0,0,0,0,0,1,0]

So dec = "0000000010"? That's 10 digits: 0,0,0,0,0,0,0,0,1,0. Hmm, that gives "0000000010". With scale=0, split = 10 - 0 = 10, so out = "0000000010". That has leading zeros!

That's a formatting issue but not a correctness issue for tests (since tests use PartialEq, not string comparison for Debug). But it's ugly. Let me strip leading zeros from the decimal representation.

Actually, the leading zeros come from the most significant word being padded to 9 digits. I should strip leading zeros in the final string. Let me add zero-stripping after building the full digit string.

Let me refine: after building `dec`, strip leading zeros but keep at least one digit.

```rust
fn mantissa_to_decimal_digits(digits: &[u32]) -> Vec<u8> {
    let mut result = Vec::new();
    let n = digits.len();
    for i in (0..n).rev() {
        let word = digits[i];
        if i == 0 {
            let mut tmp = Vec::new();
            let mut w = word;
            if w == 0 {
                tmp.push(0);
            } else {
                while w > 0 {
                    tmp.push((w % 10) as u8);
                    w /= 10;
                }
            }
            for &d in tmp.iter().rev() {
                result.push(d);
            }
        } else {
            let mut tmp = Vec::new();
            let mut w = word;
            for _ in 0..9 {
                tmp.push((w % 10) as u8);
                w /= 10;
            }
            for &d in tmp.iter().rev() {
                result.push(d);
            }
        }
    }
    result
}
```

Then in format_value, strip leading zeros:

```rust
fn format_value(sign: bool, digits: &[u32], scale: u32) -> String {
    let mut dec = mantissa_to_decimal_digits(digits);
    // strip leading zeros
    while dec.len() > 1 && dec[0] == 0 {
        dec.remove(0);
    }
    ...
}
```

For 10^9 example: dec = [0,0,0,0,0,0,0,0,1,0]. Strip leading zeros → [1,0]. dec.len()=2, scale=0. split=2. out="10". format "10". 

Now, this is only used for Debug formatting which isn't directly tested for exact string, but it's good to be correct.

Let me also consider: what does the test's `decimal()` helper do? It probably is:
```rust
fn decimal(input: &str) -> Decimal {
    Decimal::try_from(input).unwrap()
}
```

So Debug is only needed for error messages. But let me make it correct anyway.

Now let me also double-check: the tests might have a test that checks `Debug` output equals something? Unlikely, but let me make it clean.

Let me now write the complete updated lib.rs with the Debug implementation and helper.

I'll add `use std::fmt;` to imports.

Let me finalize the code.

One more consideration: I should make sure Display is also implemented maybe, but not required. I'll just do Debug.

Let me write the final file.