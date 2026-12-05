I'll implement the Caesar cipher by shifting each ASCII letter by the key value while preserving case and leaving non-letters unchanged.

The key insight is to handle lowercase and uppercase letters separately, using modular arithmetic to wrap around the alphabet. I use range matching (`'a'..='z'`) which guarantees the char is ASCII before casting to `u8`, avoiding panics on non-ASCII characters.

src/lib.rs
```rust
pub fn rotate(input: &str, key: u8) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + key) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + key) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}
```