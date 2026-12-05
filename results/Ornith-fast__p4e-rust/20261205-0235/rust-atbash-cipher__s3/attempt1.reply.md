# Atbash Cipher Implementation

Let me verify my logic against the examples before finalizing:
- `t` → `g`: `'z' - ('t' - 'a')` = `'z' - 19` = `g` ✓
- `x123 yes` → `c123b vh`: groups of 5 with spaces ✓
- Atbash is self-inverse, so decode uses the same transformation ✓

src/lib.rs
```rust
/// "Encipher" with the Atbash cipher.
pub fn encode(plain: &str) -> String {
    let mut result = String::new();
    let mut count = 0;

    for c in plain.chars() {
        if c.is_ascii_digit() {
            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(c);
            count += 1;
        } else if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let transformed = b'z' - (lower as u8 - b'a');
            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(transformed as char);
            count += 1;
        }
    }

    result
}

/// "Decipher" with the Atbash cipher.
pub fn decode(cipher: &str) -> String {
    let mut result = String::new();

    for c in cipher.chars() {
        if c.is_ascii_digit() {
            result.push(c);
        } else if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let transformed = b'z' - (lower as u8 - b'a');
            result.push(transformed as char);
        }
    }

    result
}
```