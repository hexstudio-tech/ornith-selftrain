# Solution

Let me analyze the problem. I need to check each of the rightmost 5 bits of the number and add the corresponding action. The 5th bit (16) triggers a reversal of the accumulated actions.

Let me verify with the examples:
- **9** = `1001`: bit 1 (wink) + bit 8 (jump) → `["wink", "jump"]` ✓
- **26** = `11010`: bit 2 (double blink) + bit 8 (jump), then reverse → `["jump", "double blink"]` ✓

The approach: check each bit using bitwise AND, pushing actions in order, then reverse if the 16 bit is set.

src/lib.rs
```rust
pub fn actions(n: u8) -> Vec<&'static str> {
    let mut result: Vec<&'static str> = Vec::new();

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

Cargo.toml
```toml
[package]
name = "secret_handshake"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

The solution iterates through the bits from least significant to most significant, pushing each corresponding action. When the `10000` (16) bit is set, the accumulated vector is reversed. No new dependencies were needed.