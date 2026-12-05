The error is because `to_digit(10)` returns a `u32`, not `u64`. I need to convert the `u32` to `u64`. Let me fix the type annotation.

I'll change the closure to map to `u64` by converting the `u32` to `u64`.