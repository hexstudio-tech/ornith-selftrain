The tests failed:
```
error[E0405]: cannot find trait `Sum` in this scope
   --> src/lib.rs:162:6
    |
162 | impl Sum for Poly {
    |      ^^^ not found in this scope
    |
note: similarly named trait `Sub` defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:188:0
help: a trait with a similar name exists
    |
162 - impl Sum for Poly {
162 + impl Sub for Poly {
    |
help: consider importing this trait
    |
  1 + use std::iter::Sum;
    |

For more information about this error, try `rustc --explain E0405`.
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