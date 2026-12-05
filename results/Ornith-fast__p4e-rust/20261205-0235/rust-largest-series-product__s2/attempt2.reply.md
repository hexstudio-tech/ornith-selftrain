The error is because `to_digit(10)` returns a `u32`, but I annotated the collection as `Vec<u64>`. I need to convert the `u32` to `u64`.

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
        .map(|&c| c.to_digit(10).map(u64::from).ok_or(Error::InvalidDigit(c)))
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

I changed the closure to use `.map(u64::from)` which converts the `u32` returned by `to_digit(10)` into a `u64`, matching the target type of the `collect`.