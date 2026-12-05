Looking at this task, I need to implement the Atbash cipher where:
- Letters are substituted (a↔z, b↔y, etc.)
- Numbers stay unchanged
- Punctuation is removed
- Encoding groups output into chunks of 5 letters
- Decoding just reverses (Atbash is its own inverse)

The transformation for a letter `c` is: `b'z' - (c - b'a')`.

Let me verify with examples: `t` → `z - (t-a) = 122 - 19 = 103 = 'g'` ✓, `x` → `122 - 23 = 99 = 'c'` ✓

src/lib.rs
```rust
/// "Encipher" with the Atbash cipher.
pub fn encode(plain: &str) -> String {
    let mut result = String::new();
    let mut count = 0;
    for ch in plain.chars() {
        if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            let transformed = if c.is_ascii_digit() {
                c
            } else {
                (b'z' - (c as u8 - b'a')) as char
            };
            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(transformed);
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
            let transformed = if c.is_ascii_digit() {
                c
            } else {
                (b'z' - (c as u8 - b'a')) as char
            };
            result.push(transformed);
        }
    }
    result
}
```