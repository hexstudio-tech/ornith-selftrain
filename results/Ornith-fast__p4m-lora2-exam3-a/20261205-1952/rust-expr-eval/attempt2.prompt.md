The tests failed:
```
error[E0277]: `EvalError` doesn't implement `Debug`
  --> src/lib.rs:28:28
   |
28 | impl std::error::Error for EvalError {}
   |                            ^^^^^^^^^ the trait `Debug` is not implemented for `EvalError`
   |
note: required by a bound in `std::error::Error`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/error.rs:59:0
help: consider annotating `EvalError` with `#[derive(Debug)]`
   |
 4 + #[derive(Debug)]
 5 | pub enum EvalError {
   |

error[E0277]: the trait bound `Tok: Copy` is not satisfied in `(Tok, usize)`
   --> src/lib.rs:110:43
    |
110 |         let t = self.tokens.get(self.pos).copied();
    |                                           ^^^^^^ unsatisfied trait bound
    |
help: within `(Tok, usize)`, the trait `Copy` is not implemented for `Tok`
   --> src/lib.rs:31:1
    |
 31 | enum Tok {
    | ^^^^^^^^
    = note: required because it appears within the type `(Tok, usize)`
note: required by a bound in `Option::<&T>::copied`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:2135:4

error[E0308]: mismatched types
   --> src/lib.rs:209:62
    |
209 |             Some((_, pos)) => Err(EvalError::UnexpectedToken(pos)),
    |                                   -------------------------- ^^^ expected `usize`, found `&usize`
    |                                   |
    |                                   arguments to this enum variant are incorrect
    |
note: tuple variant defined here
   --> src/lib.rs:7:5
    |
  7 |     UnexpectedToken(usize),
    |     ^^^^^^^^^^^^^^^
help: consider dereferencing the borrow
    |
209 |             Some((_, pos)) => Err(EvalError::UnexpectedToken(*pos)),
    |                                                              +

Some errors have detailed explanations: E0277, E0308.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `expr-eval` (lib) due to 3 previous errors
error: could not compile `expr-eval` (lib test) due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.