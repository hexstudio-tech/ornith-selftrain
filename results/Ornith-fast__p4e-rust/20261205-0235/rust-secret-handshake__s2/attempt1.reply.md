# Solution

I'll analyze the problem and implement the secret handshake logic.

For each bit in the number (from right to left):
- Bit 0 (value 1) → "wink"
- Bit 1 (value 2) → "double blink"
- Bit 2 (value 4) → "close your eyes"
- Bit 3 (value 8) → "jump"
- Bit 4 (value 16) → reverse the sequence

I use bitwise AND (`&`) to check if each bit is set, pushing actions in order, then reversing at the end if bit 4 is set.

**Verification:**
- `9` = `1001`: bit 0 set → "wink", bit 3 set → "jump" → `["wink", "jump"]` ✓
- `26` = `11010`: bit 1 set → "double blink", bit 3 set → "jump", bit 4 set → reverse → `["jump", "double blink"]` ✓

src/lib.rs
```rust
pub fn actions(n: u8) -> Vec<&'static str> {
    let mut result = Vec::new();

    if n & 1 != 0 {
        result.push("wink");
    }
    if n & 2 != 0 {
        result.push("double blink");
    }
    if n & 4 != 0 {
        result.push("close your eyes");
    }
    if n & 8 != 0 {
        result.push("jump");
    }
    if n & 16 != 0 {
        result.reverse();
    }

    result
}
```