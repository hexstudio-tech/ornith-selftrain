# Atbash Cipher Implementation

The Atbash cipher is self-inverse (encoding and decoding use the same transformation). The core transformation maps a lowercase letter `c` to `'z' - (c - 'a')`. I'll process characters, keeping alphanumerics, excluding punctuation, and grouping encoded output into chunks of 5.

src/lib.rs
```rust
/// "Encipher" with the Atbash cipher.
pub fn encode(plain: &str) -> String {
    let mut result = String::new();
    let mut count = 0;

    for ch in plain.chars() {
        if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            let encoded = if c.is_ascii_digit() {
                c
            } else {
                (b'z' - (c - b'a')) as char
            };

            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(encoded);
            count += 1;
        }
    }

    result
}

/// "Decipher" with the Atbash cipher.
pub fn decode(cipher: &str) -> String {
    let mut result = String::new();

    for ch in cipher.chars() {
        if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            let decoded = if c.is_ascii_digit() {
                c
            } else {
                (b'z' - (c - b'a')) as char
            };
            result.push(decoded);
        }
    }

    result
}
```

**How it works:**

- **`encode`**: Iterates over each character, keeping only ASCII alphanumerics (after lowercasing). Digits pass through unchanged; letters are transformed with `b'z' - (c - b'a')`. Output is grouped into chunks of 5 by inserting a space every 5 characters.
- **`decode`**: Applies the identical Atbash transformation (since it's its own inverse) but does **not** insert grouping spaces, and strips any spaces/punctuation present in the input.

**Verification against examples:**
- `encode("test")` → `gvhg` ✓
- `encode("x123 yes")` → `c123b vh` ✓
- `decode("gvhg")` → `test` ✓
- `decode("gsvjf rxpyi ldmul cqfnk hlevi gsvoz abwlt")` → `thequickbrownfoxjumpsoverthelazydog` ✓