The error is because Rust only allows casting `u8` directly to `char`, not `u32`. Since all my intermediate values fit within the `u8` range, I'll switch to `u8` arithmetic.

Let me verify the arithmetic stays in range:
- `c as u8 - b'a'` produces 0-25 (safe, since lowercase chars are ≥ 97)
- Adding `key` (0-25) gives 0-50, `% 26` gives 0-25
- Adding `b'a'` (97) gives 97-122, which fits in `u8`

src/lib.rs
```rust
pub fn rotate(input: &str, key: u8) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                let shifted = (c as u8 - b'a' + key) % 26;
                (b'a' + shifted) as char
            } else if c.is_ascii_uppercase() {
                let shifted = (c as u8 - b'A' + key) % 26;
                (b'A' + shifted) as char
            } else {
                c
            }
        })
        .collect()
}
```