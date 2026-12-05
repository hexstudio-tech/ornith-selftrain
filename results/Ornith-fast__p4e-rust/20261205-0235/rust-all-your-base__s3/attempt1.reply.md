# Solution

I'll implement the base conversion by:
1. Validating that both bases are ≥ 2
2. Validating each digit is less than `from_base`
3. Converting the input number into a decimal value (using `u128` to avoid overflow)
4. Converting that value into the target base

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInputBase,
    InvalidOutputBase,
    InvalidDigit(u32),
}

///
/// Convert a number between two bases.
///
/// A number is any slice of digits.
/// A digit is any unsigned integer (e.g. u8, u16, u32, u64, or usize).
/// Bases are specified as unsigned integers.
///
/// Return the corresponding Error enum if the conversion is impossible.
///
///
/// You are allowed to change the function signature as long as all test still pass.
///
///
/// Example:
/// Input
///   number: &[4, 2]
///   from_base: 10
///   to_base: 2
/// Result
///   Ok(vec![1, 0, 1, 0, 1, 0])
///
/// The example corresponds to converting the number 42 from decimal
/// which is equivalent to 101010 in binary.
///
///
/// Notes:
///  * The empty slice ( "[]" ) is equal to the number 0.
///  * Never output leading 0 digits, unless the input number is 0, in which the output must be `[0]`.
///    However, your function must be able to process input with leading 0 digits.
///
pub fn convert(number: &[u32], from_base: u32, to_base: u32) -> Result<Vec<u32>, Error> {
    if from_base < 2 {
        return Err(Error::InvalidInputBase);
    }
    if to_base < 2 {
        return Err(Error::InvalidOutputBase);
    }

    // Convert the input number into a base-10 value.
    let mut value: u128 = 0;
    for &digit in number {
        if digit >= from_base {
            return Err(Error::InvalidDigit(digit));
        }
        value = value * (from_base as u128) + (digit as u128);
    }

    // Convert the base-10 value into the target base.
    if value == 0 {
        return Ok(vec![0]);
    }

    let mut result = Vec::new();
    while value > 0 {
        result.push((value % (to_base as u128)) as u32);
        value /= to_base as u128;
    }
    result.reverse();
    Ok(result)
}
```

**How it works:**

- **Base validation:** Both bases must be at least 2; otherwise we return `InvalidInputBase` / `InvalidOutputBase`.
- **Digit validation:** Every digit must be strictly less than `from_base`; otherwise we return `InvalidDigit(digit)`.
- **Input → decimal:** We accumulate `value = value * from_base + digit`, which correctly handles leading zeros (they contribute nothing) and the empty slice (value stays 0).
- **Decimal → output:** Repeatedly take `value % to_base` to get digits least-significant-first, then reverse. A value of 0 yields `[0]` as required.

I used `u128` for the intermediate value to comfortably handle large inputs without overflow.