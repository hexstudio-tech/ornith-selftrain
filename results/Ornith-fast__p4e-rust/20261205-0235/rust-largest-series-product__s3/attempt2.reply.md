The error is because `to_digit(10)` returns `u32`, but I'm collecting into `Vec<u64>`. I need to convert the `u32` to `u64` within the closure while keeping the error type as `Error`.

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
        .map(|c| c.to_digit(10).ok_or(Error::InvalidDigit(*c)).map(|d| d as u64))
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

The fix: the closure now uses `.map(|d| d as u64)` to convert the `u32` returned by `to_digit(10)` into a `u64`, so the iterator items are `u64` (with error type still `Error`). This makes `collect::<Result<Vec<u64>, Error>>()` type-check correctly.