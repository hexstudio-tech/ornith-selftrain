Let me implement the Caesar cipher (rotational cipher) in Rust.

The function needs to:
1. Take a string and a key (u8)
2. Shift each letter by the key amount
3. Preserve case
4. Leave non-letters unchanged
5. Return the result as a String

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

This should work. Let me verify with the examples:
- ROT5 `omg`: o=14, +5=19=t; m=12, +5=17=r; g=6, +5=11=l → `trl` ✓
- ROT0 `c`: c=2, +0=2=c → `c` ✓
- ROT26 `Cool`: shift by 26 mod 26 = 0, so unchanged → `Cool` ✓

The implementation looks correct. Let me write out the file.

Note: the key is u8, and `c as u8 - b'a'` gives a value 0-25, adding key (0-25) gives 0-50, mod 26 gives 0-25. This is fine. But wait, key could be up to 25 (since it says between 0 and 26). Actually key is u8 so it could be larger, but the problem says between 0 and 26. Even so, `(c as u8 - b'a' + key)` where key is u8... if key is 255, then 25 + 255 = 280 which overflows u8. But the problem says key is between 0 and 26, so max is 255? No, between 0 and 26 means max 26. 25 + 26 = 51, which fits in u8. So no overflow issues for the specified range.

But to be safe, I could cast to a larger type. Let me use u32 to be safe:

```rust
pub fn rotate(input: &str, key: u8) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                let shifted = (c as u32 - b'a' as u32 + key as u32) % 26;
                (b'a' as u32 + shifted) as char
            } else if c.is_ascii_uppercase() {
                let shifted = (c as u32 - b'A' as u32 + key as u32) % 26;
                (b'A' as u32 + shifted) as char
            } else {
                c
            }
        })
        .collect()
}
```

This is safer. Let me go with this.