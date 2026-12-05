The error is that `c` is a `char` and I'm trying to subtract `b'a'` (a `u8`) from it. I need to convert the char to `u8` first using `.as_u8()` or `as u8`.

Let me fix this. I'll convert `c` to `u8` before doing the arithmetic.