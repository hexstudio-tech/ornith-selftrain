The tests failed:
```
error[E0432]: unresolved imports `std::ops::Xor`, `std::ops::XorAssign`
 --> src/lib.rs:2:74
  |
2 | use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Sub, SubAssign, Xor, XorAssign};
  |                                                                          ^^^  ^^^^^^^^^ no `XorAssign` in `ops`
  |                                                                          |
  |                                                                          no `Xor` in `ops`
  |
help: a similar name exists in the module
  |
2 - use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Sub, SubAssign, Xor, XorAssign};
2 + use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Sub, SubAssign, Xor, ShrAssign};
  |

For more information about this error, try `rustc --explain E0432`.
error: could not compile `bit-set` (lib) due to 1 previous error
error: could not compile `bit-set` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.