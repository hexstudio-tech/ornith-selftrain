#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    SpanTooLong,
    InvalidDigit(char),
}

pub fn lsp(string_digits: &str, span: usize) -> Result<u64, Error> {
    // Convert each character to a digit, failing on invalid input.
    let digits: Vec<u64> = string_digits
        .chars()
        .map(|c| c.to_digit(10).map(u64::from).ok_or_else(|| Error::InvalidDigit(c)))
        .collect::<Result<_, _>>()?;

    // A span longer than the string is invalid.
    if span > digits.len() {
        return Err(Error::SpanTooLong);
    }

    // The product of an empty series is defined as 1.
    if span == 0 {
        return Ok(1);
    }

    // Slide a window of `span` digits across the input and keep the largest product.
    let largest = digits
        .windows(span)
        .map(|window| window.iter().product::<u64>())
        .max()
        .unwrap_or(0);

    Ok(largest)
}
