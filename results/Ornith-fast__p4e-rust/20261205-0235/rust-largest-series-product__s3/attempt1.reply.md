Looking at this task, I need to implement the largest series product function. Let me analyze the requirements:

1. Reject `SpanTooLong` if span exceeds the number of digits
2. Reject `InvalidDigit(char)` for non-digit characters
3. Return `1` for span 0 (empty product)
4. Otherwise, compute the maximum product across all windows of the given span

Let me trace through the example: `"63915"` with span 3 gives windows `[6,3,9]→162`, `[3,9,1]→27`, `[9,1,5]→45`, so max is `162` ✓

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

    if span == 0 {
        return Ok(1);
    }

    let digits: Vec<u64> = chars
        .iter()
        .map(|c| c.to_digit(10).ok_or(Error::InvalidDigit(*c)))
        .collect::<Result<Vec<u64>, Error>>()?;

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

The key design decisions:
- **SpanTooLong check first**: uses the character count, so a span longer than the input is rejected regardless of content
- **Span 0 returns `Ok(1)`**: the empty product is the multiplicative identity, and no windows exist to inspect
- **Digit validation via `to_digit`**: cleanly converts each char, surfacing the offending character through `InvalidDigit(char)`
- **`windows(span)`**: elegantly produces all adjacent series of the requested length, and `.product()` computes each series product

Cargo.toml remains unchanged (no new dependencies needed).