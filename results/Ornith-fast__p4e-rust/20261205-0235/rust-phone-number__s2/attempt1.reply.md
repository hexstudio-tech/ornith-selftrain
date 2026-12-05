# Solution

I'll implement the phone number cleanup logic by:
1. Rejecting any alphabetic characters or invalid punctuation
2. Extracting only the digits
3. Handling the optional country code (`1`)
4. Validating the NANP format rules (area code and exchange code must not start with `0` or `1`)

```rust
pub fn number(user_number: &str) -> Option<String> {
    let mut digits = String::new();

    for c in user_number.chars() {
        match c {
            d if d.is_ascii_digit() => digits.push(d),
            '+' | '(' | ')' | '-' | '.' => {}
            c if c.is_whitespace() => {}
            _ => return None,
        }
    }

    // Strip the country code if present (must be a leading 1).
    let cleaned = match digits.len() {
        10 => digits,
        11 => {
            if let Some(rest) = digits.strip_prefix('1') {
                rest.to_string()
            } else {
                return None;
            }
        }
        _ => return None,
    };

    let bytes = cleaned.as_bytes();

    // Area code (first three digits) must not start with 0 or 1.
    if bytes[0] == b'0' || bytes[0] == b'1' {
        return None;
    }

    // Exchange code (next three digits) must not start with 0 or 1.
    if bytes[3] == b'0' || bytes[3] == b'1' {
        return None;
    }

    Some(cleaned)
}
```

**How it works:**

- The loop filters characters: digits are collected, common phone formatting punctuation (`+`, `(`, `)`, `-`, `.`) and whitespace are ignored, and anything else (like letters `a`–`z` or punctuation like `@`/`:`) causes an immediate `None` return.
- After collecting digits, a length check handles the country code: exactly 10 digits is valid as-is, 11 digits is valid only if it starts with `1` (which is stripped), and any other length is invalid.
- Finally, the NANP rules are enforced: the area code (`bytes[0]`) and exchange code (`bytes[3]`) must each begin with a digit from `2` through `9`.

`Cargo.toml` requires no changes since no new dependencies are needed.