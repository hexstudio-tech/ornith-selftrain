Looking at this task, I need to:
1. Reject inputs with letters
2. Strip out punctuation/whitespace, keeping only digits
3. Remove a leading country code `1` if present (only when total is 11 digits)
4. Validate: exactly 10 digits, area code (digit 0) and exchange code (digit 3) must start with 2-9

Let me trace through the examples to verify my logic, then write the solution.

src/lib.rs
```rust
pub fn number(user_number: &str) -> Option<String> {
    // Reject any input containing alphabetic characters.
    if user_number.chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }

    // Keep only the digits.
    let digits: Vec<char> = user_number
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    // Strip a leading country code (`1`) if present (11 digits total).
    let cleaned: Vec<char> = match (digits.len(), digits.first()) {
        (11, Some('1')) => digits[1..].to_vec(),
        _ => digits,
    };

    // A valid NANP number has exactly 10 digits.
    if cleaned.len() != 10 {
        return None;
    }

    // The area code and exchange code must not start with 0 or 1.
    if cleaned[0] < '2' || cleaned[3] < '2' {
        return None;
    }

    Some(cleaned.into_iter().collect())
}
```

Cargo.toml
```toml
[package]
name = "phone_number"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**How it works:**

- **Letter check** — `is_ascii_alphabetic()` catches cases like `"123-abc-4567"` and returns `None`.
- **Digit extraction** — filtering to digits handles all the punctuation variations (`+1 (613)-995-0253`, `613.995.0253`, `1 613 995 0253`, etc.), leaving just the numeric sequence.
- **Country code stripping** — only removes a leading `1` when there are exactly 11 digits, so `21234567890` (11 digits without a valid country code) correctly fails.
- **Length check** — enforces exactly 10 digits after stripping.
- **Code validation** — `cleaned[0]` (area code) and `cleaned[3]` (exchange code) must both be ≥ `'2'`, rejecting area/exchange codes starting with 0 or 1.