The tests failed:
```
error[E0432]: unresolved import `std::ops::Zero`
 --> src/lib.rs:2:36
  |
2 | use std::ops::{Add, Mul, Neg, Sub, Zero};
  |                                    ^^^^ no `Zero` in `ops`
  |
  = help: consider importing one of these variants instead:
          std::num::FpCategory::Zero
          std::num::IntErrorKind::Zero

For more information about this error, try `rustc --explain E0432`.
error: could not compile `polynomial` (lib) due to 1 previous error
error: could not compile `polynomial` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.