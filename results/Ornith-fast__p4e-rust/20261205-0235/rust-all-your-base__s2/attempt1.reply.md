# Solution

I'll implement the base conversion in two steps: first convert the input digits to a base-10 integer, then convert that integer to the target base.

Key considerations:
- Validate both bases are ≥ 2 (returning the appropriate error).
- Validate each digit is valid for the input base.
- Handle the empty slice / zero case → output `[0]`.
- Avoid leading zeros in output naturally by building digits from least-significant to most-significant and reversing.

src/lib.rs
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

    // Step 1: evaluate the input digits into a base-10 integer.
    let mut value: u64 = 0;
    for &digit in number {
        if digit >= from_base {
            return Err(Error::InvalidDigit(digit));
        }
        value = value * (from_base as u64) + (digit as u64);
    }

    // Step 2: handle the zero case explicitly (empty input or all zeros).
    if value == 0 {
        return Ok(vec![0]);
    }

    // Step 3: repeatedly extract the least-significant digit in the target base.
    let mut result: Vec<u32> = Vec::new();
    while value > 0 {
        result.push((value % (to_base as u64)) as u32);
        value /= to_base as u64;
    }

    // Digits were produced least-significant-first, so reverse them.
    result.reverse();
    Ok(result)
}
```

Cargo.toml stays unchanged (no new dependencies needed).

**How it works:**
- `from_base`/`to_base` less than 2 are rejected up front.
- Each digit is checked to be `< from_base`; otherwise `InvalidDigit` is returned.
- Input digits are folded into a single integer using positional notation.
- The zero case (including empty slice and leading-zero inputs) yields `[0]`.
- Target digits are extracted via successive division and reversed to most-significant-first, which naturally avoids leading zeros.