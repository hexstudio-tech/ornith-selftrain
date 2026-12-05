The task is to implement the rotational cipher (Caesar cipher) in Rust. Let me write the implementation.

The function signature is:
```rust
pub fn rotate(input: &str, key: u8) -> String {
```

I need to shift each letter by the key value, keeping case. Non-letters should remain unchanged.

Let me write the implementation:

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

This should work. Let me verify with the examples:
- ROT5 `omg` gives `trl`: o(111) - a(97) = 14, 14+5 = 19, 19%26 = 19, 19+97 = 116 = 't'. Correct. m(109) - 97 = 12, 12+5 = 17, 17+97 = 114 = 'r'. Correct. g(103) - 97 = 6, 6+5 = 11, 11+97 = 108 = 'l'. Correct.
- ROT0 `c` gives `c`: c - a = 2, 2+0 = 2, 2%26 = 2, 2+97 = 99 = 'c'. Correct.
- ROT26 `Cool` gives `Cool`: C - A = 2, 2+26 = 28, 28%26 = 2, 2+65 = 67 = 'C'. Correct.

The implementation looks good. Let me write it out.