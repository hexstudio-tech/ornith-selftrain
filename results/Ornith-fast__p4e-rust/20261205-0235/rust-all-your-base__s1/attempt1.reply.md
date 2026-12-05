# Solution

I'll implement the base conversion algorithm. The approach:
1. Validate both bases are ≥ 2
2. Convert the input digits to an intermediate decimal value (using `u128` to avoid overflow)
3. Validate each digit is valid for the input base
4. Repeatedly divide by the output base to extract digits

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

    // Convert the input digits into a decimal (base 10) value.
    let mut value: u128 = 0;
    for &digit in number {
        if digit >= from_base {
            return Err(Error::InvalidDigit(digit));
        }
        value = value * from_base as u128 + digit as u128;
    }

    // The number 0 (empty slice, all zeros, etc.) is represented as [0].
    if value == 0 {
        return Ok(vec![0]);
    }

    // Extract digits in the output base by repeated division.
    let mut result: Vec<u32> = Vec::new();
    while value > 0 {
        result.push((value % to_base as u128) as u32);
        value /= to_base as u128;
    }

    // Digits were collected least-significant first, so reverse them.
    result.reverse();
    Ok(result)
}
```

**Key design decisions:**

- **Validation order**: Input base is checked first (`InvalidInputBase`), then output base (`InvalidOutputBase`), then each digit (`InvalidDigit(digit)`).
- **`u128` intermediate**: Using `u128` for the accumulated value minimizes overflow risk for large inputs while keeping the math simple.
- **Leading zeros**: They're naturally handled — `[0, 0, 4, 2]` computes the same `value` as `[4, 2]`.
- **Zero handling**: Both the empty slice and all-zero inputs produce `value == 0`, which returns `[0]` as required.
- **No leading zeros in output**: The repeated-division approach never produces leading zeros, and the special-case for `0` returns exactly `[0]`.