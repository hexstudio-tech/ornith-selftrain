The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:17:48
   |
17 |             dp[w] = dp[w].max(dp[w - weight] + value);
   |                                                ^^^^^ expected `u32`, found `usize`

error[E0277]: cannot add `usize` to `u32`
  --> src/lib.rs:17:46
   |
17 |             dp[w] = dp[w].max(dp[w - weight] + value);
   |                                              ^ no implementation for `u32 + usize`
   |
   = help: the trait `Add<usize>` is not implemented for `u32`
help: the following other types implement trait `Add<Rhs>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:22:8
   |
   = note: `&u32` implements `Add<u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:33:8
   |
   = note: `u32` implements `Add<&u32>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/internal_macros.rs:44:8
   |
   = note: `&u32` implements `Add`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:98:8
   |
   = note: `u32` implements `Add`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:113:0
   |
   = note: in this macro invocation
   = note: this error originates in the macro `forward_ref_binop` which comes from the expansion of the macro `add_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

Some errors have detailed explanations: E0277, E0308.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `knapsack` (lib) due to 2 previous errors
error: could not compile `knapsack` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.