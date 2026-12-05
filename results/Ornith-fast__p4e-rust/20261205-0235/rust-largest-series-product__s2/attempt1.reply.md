Looking at this task, I need to implement the largest series product function. Let me analyze the requirements:

- Return `Error::SpanTooLong` when span exceeds the input length
- Return `Error::InvalidDigit(char)` for non-digit characters
- Handle the edge case of `span == 0` (empty product = 1)
- Calculate the product of each sliding window and find the maximum

Here's my implementation:

src/lib.rs
```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    SpanTooLong,
    InvalidDigit(char),
}

pub fn lsp(string_digits: &str, span: usize) -> Result<u64, Error> {
    let chars: Vec<char> = string_digits.chars().collect();

    if span > chars.len() {
        return Err(Error::SpanTooLong);
    }

    let digits: Vec<u64> = chars
        .iter()
        .map(|&c| c.to_digit(10).ok_or(Error::InvalidDigit(c)))
        .collect::<Result<Vec<u64>, Error>>()?;

    if span == 0 {
        return Ok(1);
    }

    let mut max_product = 0;
    for window in digits.windows(span) {
        let product: u64 = window.iter().product();
        if product > max_product {
            max_product = product;
        }
    }

    Ok(max_product)
}
```

**Explanation of the approach:**

1. **Span validation first**: If `span` is greater than the number of characters, return `Error::SpanTooLong`.

2. **Digit parsing**: Convert each character to a digit. If any character isn't a valid digit (0-9), return `Error::InvalidDigit` with the offending character.

3. **Empty span edge case**: When `span == 0`, the product of an empty series is defined as `1` (the empty product). This is handled explicitly because `digits.windows(0)` would panic.

4. **Sliding window**: Use `Vec::windows(span)` to iterate over each contiguous series of `span` digits, compute the product of each, and track the maximum.

For the example `"63915"` with span `3`:
- `"639"` → 162
- `"391"` → 27
- `"915"` → 45
- Maximum is **162** ✓