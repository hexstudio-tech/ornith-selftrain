The error is because `value` is `usize` but `dp` stores `u32`. Let me fix by making the dp array store `usize`, or converting appropriately. The simplest fix is to make `dp` store `usize` and return as `u32`. Since values are u32, converting to usize is fine, then cast back to u32 at the end.

Let me rewrite.