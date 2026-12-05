src/lib.rs
```rust
pub fn rotate(input: &str, key: u8) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                let base = b'a';
                char::from_u32(((c as u8 - base + key) % 26 + base) as u32).unwrap()
            } else if c.is_ascii_uppercase() {
                let base = b'A';
                char::from_u32(((c as u8 - base + key) % 26 + base) as u32).unwrap()
            } else {
                c
            }
        })
        .collect()
}
```