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

error[E0308]: mismatched types
   --> src/lib.rs:175:49
    |
175 |         if self.peek().map(|t| &t.kind) == Some(TokenKind::Minus) {
    |                                            ---- ^^^^^^^^^^^^^^^^ expected `&TokenKind`, found `TokenKind`
    |                                            |
    |                                            arguments to this enum variant are incorrect
    |
help: the type constructed contains `TokenKind` due to the type of the argument passed
   --> src/lib.rs:175:44
    |
175 |         if self.peek().map(|t| &t.kind) == Some(TokenKind::Minus) {
    |                                            ^^^^^----------------^
    |                                                 |
    |                                                 this argument influences the type of `Some`
note: tuple variant defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:606:4
help: consider borrowing here
    |
175 |         if self.peek().map(|t| &t.kind) == Some(&TokenKind::Minus) {
    |                                                 +

error[E0308]: mismatched types
   --> src/lib.rs:186:49
    |
186 |         if self.peek().map(|t| &t.kind) == Some(TokenKind::Caret) {
    |                                            ---- ^^^^^^^^^^^^^^^^ expected `&TokenKind`, found `TokenKind`
    |                                            |
    |                                            arguments to this enum variant are incorrect
    |
help: the type constructed contains `TokenKind` due to the type of the argument passed
   --> src/lib.rs:186:44
    |
186 |         if self.peek().map(|t| &t.kind) == Some(TokenKind::Caret) {
    |                                            ^^^^^----------------^
    |                                                 |
    |                                                 this argument influences the type of `Some`
note: tuple variant defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:606:4
help: consider borrowing here
    |
186 |         if self.peek().map(|t| &t.kind) == Some(&TokenKind::Caret) {
    |                                                 +

error[E0506]: cannot assign to `self.pos` because it is borrowed
   --> src/lib.rs:201:17
    |
196 |         match self.peek() {
    |               ---- `self.pos` is borrowed here
...
201 |                 self.pos += 1;
    |                 ^^^^^^^^^^^^^ `self.pos` is assigned to here but it was already borrowed
202 |                 let n: i64 = s
    |                              - borrow later used here

error[E0506]: cannot assign to `self.pos` because it is borrowed
   --> src/lib.rs:211:17
    |
196 |         match self.peek() {
    |               ---- `self.pos` is borrowed here
...
211 |                 self.pos += 1;
    |                 ^^^^^^^^^^^^^ `self.pos` is assigned to here but it was already borrowed
212 |                 Ok(Expr::Var(s.clone()))
    |                              - borrow later used here

Some errors have detailed explanations: E0277, E0308, E0506.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `expr-eval` (lib test) due to 5 previous errors
error: could not compile `expr-eval` (lib) due to 5 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.