Let me implement the Caesar cipher (rotational cipher) in Rust.

The function should take a string and a key (u8), and shift each letter by the key value. Non-letter characters should remain unchanged.

Let me write the implementation:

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

Wait, there's a subtlety with `c as u8`. If `c` is not ASCII, `c as u8` could panic. Let me use a safer approach.

Actually, `c as u8` will panic if the char doesn't fit in a u8. For non-ASCII characters, we want to keep them unchanged anyway. Let me handle this more carefully.

Let me use `match` on the char:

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

This is cleaner. The range match ensures that only ASCII letters are processed, so `c as u8` is safe.

Let me verify with the examples:
- ROT5 `omg`: o(14) + 5 = 19 = t, m(12) + 5 = 17 = r, g(6) + 5 = 11 = l → `trl` ✓
- ROT0 `c`: c + 0 = c ✓
- ROT26 `Cool`: C + 26 = C, o + 26 = o, o + 26 = o, l + 26 = l → `Cool` ✓
- ROT13 works correctly.

The implementation looks good. Let me finalize.