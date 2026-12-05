Looking at this task, I need to implement a Caesar cipher that shifts each letter by the key while preserving case and leaving non-letters unchanged.

My approach:
- For each character, check if it's lowercase or uppercase ASCII
- Shift it within its respective alphabet (a-z or A-Z) using modular arithmetic
- Leave all other characters (spaces, punctuation, digits) unchanged
- Use `u32` arithmetic to avoid any potential overflow

Let me verify with examples:
- `ROT5 "omg"`: o(14)+5=19=t, m(12)+5=17=r, g(6)+5=11=l → `trl` ✓
- `ROT0 "c"`: c+0=c → `c` ✓
- `ROT26 "Cool"`: shift 26%26=0 → `Cool` ✓

src/lib.rs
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