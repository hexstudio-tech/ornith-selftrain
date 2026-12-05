The error is clear: `to_digit(10)` returns `u32`, and I'm collecting into `Vec<u64>`. I need to convert `u32` to `u64`. Let me fix by mapping to `u64` explicitly.

I'll change the closure to return `u64`:
```rust
.map(|c| c.to_digit(10).ok_or(Error::InvalidDigit(*c)).map(|d| d as u64))
```

This keeps the error type as `Error` and the item as `u64`.

Let me rewrite the whole file.