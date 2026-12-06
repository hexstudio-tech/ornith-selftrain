The tests failed:
```
error[E0277]: `ParseError` doesn't implement `Debug`
  --> src/lib.rs:50:28
   |
50 | impl std::error::Error for ParseError {}
   |                            ^^^^^^^^^^ the trait `Debug` is not implemented for `ParseError`
   |
note: required by a bound in `std::error::Error`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/error.rs:59:0
help: consider annotating `ParseError` with `#[derive(Debug)]`
   |
13 + #[derive(Debug)]
14 | pub enum ParseError {
   |

error[E0599]: no variant, associated function, or constant named `Tilde` found for enum `Op` in the current scope
   --> src/lib.rs:196:22
    |
 19 | enum Op {
    | ------- variant, associated function, or constant `Tilde` not found for this enum
...
196 |                 (Op::Tilde, r)
    |                      ^^^^^ variant, associated function, or constant not found in `Op`

error[E0599]: no variant, associated function, or constant named `Caret` found for enum `Op` in the current scope
   --> src/lib.rs:198:22
    |
 19 | enum Op {
    | ------- variant, associated function, or constant `Caret` not found for this enum
...
198 |                 (Op::Caret, r)
    |                      ^^^^^ variant, associated function, or constant not found in `Op`

error[E0599]: no variant, associated function, or constant named `Caret` found for enum `Op` in the current scope
   --> src/lib.rs:202:22
    |
 19 | enum Op {
    | ------- variant, associated function, or constant `Caret` not found for this enum
...
202 |                 (Op::Caret, part)
    |                      ^^^^^ variant, associated function, or constant not found in `Op`

error[E0599]: no variant, associated function, or constant named `Tilde` found for enum `Op` in the current scope
   --> src/lib.rs:257:13
    |
 19 | enum Op {
    | ------- variant, associated function, or constant `Tilde` not found for this enum
...
257 |         Op::Tilde => vec![
    |             ^^^^^ variant, associated function, or constant not found in `Op`

error[E0599]: no variant, associated function, or constant named `Caret` found for enum `Op` in the current scope
   --> src/lib.rs:269:13
    |
 19 | enum Op {
    | ------- variant, associated function, or constant `Caret` not found for this enum
...
269 |         Op::Caret => {
    |             ^^^^^ variant, associated function, or constant not found in `Op`

warning: unreachable pattern
   --> src/lib.rs:251:9
    |
251 |         _ => false,
    |         ^ no value can reach this
    |
note: multiple earlier patterns match some of the same values
   --> src/lib.rs:251:9
    |
246 |         Op::Eq => version == v,
    |         ------ matches some of the same values
247 |         Op::Gt => version > v,
    |         ------ matches some of the same values
248 |         Op::Gte => version >= v,
    |         ------- matches some of the same values
249 |         Op::Lt => version < v,
    |         ------ matches some of the same values
250 |         Op::Lte => version <= v,
251 |         _ => false,
    |         ^ ...and 1 other patterns collectively make this unreachable
    = note: `#[warn(unreachable_patterns)]` (part of `#[warn(unused)]`) on by default

Some errors have detailed explanations: E0277, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `semver` (lib test) due to 6 previous errors; 1 warning emitted
error: could not compile `semver` (lib) due to 6 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.