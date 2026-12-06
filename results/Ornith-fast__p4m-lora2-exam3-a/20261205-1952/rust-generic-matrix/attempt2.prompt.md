The tests failed:
```
error[E0277]: `MatrixError` doesn't implement `Debug`
  --> src/lib.rs:28:28
   |
28 | impl std::error::Error for MatrixError {}
   |                            ^^^^^^^^^^^ the trait `Debug` is not implemented for `MatrixError`
   |
note: required by a bound in `std::error::Error`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/error.rs:59:0
help: consider annotating `MatrixError` with `#[derive(Debug)]`
   |
10 + #[derive(Debug)]
11 | pub enum MatrixError {
   |

error[E0277]: `T` doesn't implement `std::fmt::Display`
   --> src/lib.rs:199:39
    |
199 |                 let s = format!("{}", self[(r, c)]);
    |                                  --   ^^^^^^^^^^^^ `T` cannot be formatted with the default formatter
    |                                  |
    |                                  required by this formatting parameter
    |
    = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider further restricting type parameter `T` with trait `Display`
    |
194 | impl<T: fmt::Debug + std::fmt::Display> fmt::Display for Matrix<T> {
    |                    +++++++++++++++++++

error[E0277]: `T` doesn't implement `std::fmt::Display`
   --> src/lib.rs:211:39
    |
211 |                 let s = format!("{}", self[(r, c)]);
    |                                  --   ^^^^^^^^^^^^ `T` cannot be formatted with the default formatter
    |                                  |
    |                                  required by this formatting parameter
    |
    = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider further restricting type parameter `T` with trait `Display`
    |
194 | impl<T: fmt::Debug + std::fmt::Display> fmt::Display for Matrix<T> {
    |                    +++++++++++++++++++

For more information about this error, try `rustc --explain E0277`.
error: could not compile `generic-matrix` (lib test) due to 3 previous errors
error: could not compile `generic-matrix` (lib) due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.