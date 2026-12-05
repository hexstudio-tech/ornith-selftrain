Looking at this task, I need to:

1. Extract only digits while rejecting letters and invalid punctuation
2. Handle the optional country code (`1` prefix)
3. Validate the 10-digit NANP format (area code and exchange code must start with 2-9)

Let me trace through the logic:
- Collect digits, return `None` on letters or invalid punctuation
- If 11 digits, they must start with `1` (else invalid); strip it
- Must be exactly 10 digits
- Area code (index 0) and exchange code (index 3) must be 2-9

src/lib.rs
```rust
pub fn number(user_number: &str) -> Option<String> {
    let mut digits = String::new();

    for c in user_number.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else if c.is_ascii_alphabetic() {
            // Letters make the number invalid.
            return None;
        } else {
            match c {
                // Allowed separators / formatting characters.
                ' ' | '-' | '.' | '(' | ')' | '+' => {}
                // Any other punctuation is invalid.
                _ => return None,
            }
        }
    }

    // An 11-digit number may only carry the NANP country code `1`.
    if digits.len() == 11 {
        if digits.chars().next().unwrap() == '1' {
            digits.remove(0);
        } else {
            return None;
        }
    }

    // A valid NANP number has exactly ten digits.
    if digits.len() != 10 {
        return None;
    }

    let bytes = digits.as_bytes();
    // The area code (first digit) and exchange code (fourth digit)
    // must both be in the range 2-9.
    if bytes[0] < b'2' || bytes[3] < b'2' {
        return None;
    }

    Some(digits)
}
```

No changes are needed to `Cargo.toml` — the implementation uses only the standard library.