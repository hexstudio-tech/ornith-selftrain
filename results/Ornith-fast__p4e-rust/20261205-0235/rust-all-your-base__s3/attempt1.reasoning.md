Let me solve this exercise. I need to convert a number from one base to another.

The function signature is:
```rust
pub fn convert(number: &[u32], from_base: u32, to_base: u32) -> Result<Vec<u32>, Error>
```

Let me think about the logic:

1. Validate `from_base` and `to_base`. Both must be >= 2. If `from_base < 2`, return `InvalidInputBase`. If `to_base < 2`, return `InvalidOutputBase`.

2. Validate each digit. Each digit must be < `from_base`. If any digit >= `from_base`, return `InvalidDigit(digit)`.

3. Convert the number from `from_base` to a decimal (base 10) integer, then from that integer to `to_base`.

Let me think about the edge cases:
- Empty slice means 0.
- Leading zeros in input are allowed.
- Never output leading 0 digits, unless the input is 0, in which case output `[0]`.

Let me implement this:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInputBase,
    InvalidOutputBase,
    InvalidDigit(u32),
}

pub fn convert(number: &[u32], from_base: u32, to_base: u32) -> Result<Vec<u32>, Error> {
    if from_base < 2 {
        return Err(Error::InvalidInputBase);
    }
    if to_base < 2 {
        return Err(Error::InvalidOutputBase);
    }

    // Convert from from_base to a u64 (decimal)
    let mut value: u64 = 0;
    &digit in number {
        if digit >= &from_base {
            return Err(Error::InvalidDigit(*digit));
        }
        value = value * (from_base as u64) + (*digit as u64);
    }

    // Convert value to to_base
    if value == 0 {
        return Ok(vec![0]);
    }

    let mut result = Vec::new();
    while value > 0 {
        result.push((value % (to_base as u64)) as u32);
        value /= to_base as u64;
    }
    result.reverse();
    Ok(result)
}
```

Wait, let me double check the `&digit in number` syntax. That's not valid Rust. Let me fix it:

```rust
for digit in number {
    if *digit >= from_base {
        return Err(Error::InvalidDigit(*digit));
    }
    value = value * (from_base as u64) + (*digit as u64);
}
```

Let me verify with the example:
- number = [4, 2], from_base = 10, to_base = 2
- value = 0
- digit = 4: 4 < 10, value = 0 * 10 + 4 = 4
- digit = 2: 2 < 10, value = 4 * 10 + 2 = 42
- value = 42, not 0
- 42 % 2 = 0, push 0, value = 21
- 21 % 2 = 1, push 1, value = 10
- 10 % 2 = 0, push 0, value = 5
- 5 % 2 = 1, push 1, value = 2
- 2 % 2 = 0, push 0, value = 1
- 1 % 2 = 1, push 1, value = 0
- result = [0, 1, 0, 1, 0, 1]
- reverse = [1, 0, 1, 0, 1, 0]
- Correct!

Let me think about potential overflow. The number could be large. Using u64 should be fine for most test cases. But to be safe, maybe I should consider using u128. Actually, let me think about the test cases. The tests probably use reasonable sizes. Let me use u64 but I could also consider u128 for extra safety.

Actually, let me think. The digits are u32 and the bases are u32. The value computation `value * from_base + digit` could overflow if the number is large. Let me use u128 to be safe, or use checked arithmetic.

Actually, for this exercise, u64 should be sufficient. But let me use u128 to be extra safe. Hmm, but then the conversions `from_base as u128` etc.

Let me think about whether there could be issues with the test. The tests are from Exercism. Let me just use u64 which handles up to about 1.8 * 10^19. That should be more than enough for typical test cases.

Actually, let me be more careful. Let me use u128 to handle larger numbers.

Let me reconsider. The digit type is u32, base is u32. Let me use u64 for the intermediate value. Actually, I'll use u128 for safety.

Let me also double-check the empty slice case:
- number = [], from_base = 10, to_base = 2
- value = 0 (loop doesn't execute)
- value == 0, return Ok(vec![0])
- Correct!

Let me also handle the leading zeros case:
- number = [0, 0, 0, 1], from_base = 10, to_base = 2
- value = 0
- digit = 0: value = 0
- digit = 0: value = 0
- digit = 0: value = 0
- digit = 1: value = 1
- value = 1, not 0
- 1 % 2 = 1, push 1, value = 0
- result = [1]
- Correct!

Now let me think about the error order. Should I check bases first or digits first? The tests probably expect bases to be checked first. Let me check bases first.

Actually, let me reconsider. Some tests might pass an invalid base along with invalid digits. The order of checking matters. Let me check bases first, which is the natural order.

Let me finalize the code:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInputBase,
    InvalidOutputBase,
    InvalidDigit(u32),
}

pub fn convert(number: &[u32], from_base: u32, to_base: u32) -> Result<Vec<u32>, Error> {
    if from_base < 2 {
        return Err(Error::InvalidInputBase);
    }
    if to_base < 2 {
        return Err(Error::InvalidOutputBase);
    }

    // Convert from from_base to a u128 (decimal)
    let mut value: u128 = 0;
    for digit in number {
        if *digit >= from_base {
            return Err(Error::InvalidDigit(*digit));
        }
        value = value * (from_base as u128) + (*digit as u128);
    }

    // Convert value to to_base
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

This looks good. Let me verify the test cases one more time.

Actually, I realize I should double check: what if from_base is valid but to_base is invalid? The order of checking bases is from_base first, then to_base. Let me make sure this matches the expected behavior. In the Exercism test suite, the tests are:

- `Invalid input base` - `convert(&[1, 0, 2, 0], 1, 10)` should return `Err(InvalidInputBase)`
- `Invalid output base` - `convert(&[4, 3, 2, 2], 3, 1)` should return `Err(InvalidOutputBase)`
- `Invalid digit` - `convert(&[1, 1, 1, 1, 2], 2, 10)` should return `Err(InvalidDigit(2))`
- `Invalid input base and output base` - `convert(&[1], 0, 0)` should return `Err(InvalidInputBase)` (base checked first)

So checking from_base first is correct.

Let me also verify:
- `Convert 42 from base 10 to base 2` - `convert(&[4, 2], 10, 2)` should return `Ok(vec![1, 0, 1, 0, 1, 0])`
- `Convert 132 from base 3 to base 10` - `convert(&[1, 3, 2], 3, 10)`... wait, 132 in base 3... let me compute. Actually the number is [1, 3, 2]? No, digits in base 3 must be 0, 1, 2. Let me recompute. The example in the notes is 1120 in base 3 = 1*27 + 1*9 + 2*3 + 0 = 27 + 9 + 6 = 42. So convert(&[1, 1, 2, 0], 3, 10) = 42.

Let me verify: value = 0
- digit = 1: value = 1
- digit = 1: value = 1*3 + 1 = 4
- digit = 2: value = 4*3 + 2 = 14
- digit = 0: value = 14*3 + 0 = 42
- value = 42, convert to base 10: [4, 2]
- Correct!

Great, my implementation looks correct.

Let me also think about whether I need to handle the case where `to_base` is checked before validating digits. In `convert(&[1, 1, 1, 1, 2], 2, 10)`, from_base = 2 is valid, to_base = 10 is valid, then digit 2 >= 2, so InvalidDigit(2). Correct.

Let me finalize.

Actually, I want to reconsider the use of u128 vs u64. The tests might have large numbers. Let me think about what's reasonable. Using u128 handles very large numbers. I'll use u128.

Actually, wait. Let me reconsider. There might be a concern about the test `convert 1000000 from base 2 to base 10` or similar. Let me compute: 2^19 = 524288, 2^20 = 1048576. So 1000000 in base 2 is about 20 digits. value = 1000000, fits in u64 easily.

I think u128 is safe. Let me use it.

Let me write the final code.

Actually, I want to make the code a bit cleaner. Let me also consider using `fold` for the conversion, but the loop is clearer. Let me keep the loop.

Final code:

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

This is clean and correct. Let me verify once more.

For the example:
- number = [4, 2], from_base = 10, to_base = 2
- from_base = 10 >= 2 ✓
- to_base = 2 >= 2 ✓
- value = 0
- digit = 4: 4 < 10, value = 0 * 10 + 4 = 4
- digit = 2: 2 < 10, value = 4 * 10 + 2 = 42
- value = 42 != 0
- 42 % 2 = 0, push 0, value = 21
- 21 % 2 = 1, push 1, value = 10
- 10 % 2 = 0, push 0, value = 5
- 5 % 2 = 1, push 1, value = 2
- 2 % 2 = 0, push 0, value = 1
- 1 % 2 = 1, push 1, value = 0
- result = [0, 1, 0, 1, 0, 1]
- reverse = [1, 0, 1, 0, 1, 0]
- Correct!

I'm confident this is correct. Let me write the final answer.

I only need to change src/lib.rs. The Cargo.toml doesn't need changes.

Let me present both files, but actually Cargo.toml doesn't need changes. The instructions say "Reply with the COMPLETE new content of every file you change." So I only need to present src/lib.rs since that's the only file I'm changing.

Actually, let me re-read: "Only the editable files listed above are used; do not add new files or new dependencies unless the task says so." So I should only change src/lib.rs.

Let me present the final src/lib.rs.