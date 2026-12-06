The tests failed:
```
error[E0277]: the trait bound `TokenInfo: Clone` is not satisfied
   --> src/lib.rs:166:43
    |
166 |         let t = self.tokens.get(self.pos).cloned();
    |                                           ^^^^^^ the trait `Clone` is not implemented for `TokenInfo`
    |
note: required by a bound in `Option::<&T>::cloned`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:2162:4
help: consider annotating `TokenInfo` with `#[derive(Clone)]`
    |
 43 + #[derive(Clone)]
 44 | struct TokenInfo {
    |

error[E0609]: no field `offset` on type `Tok`
   --> src/lib.rs:263:63
    |
263 |             Some(info) => Err(EvalError::UnexpectedToken(info.offset)),
    |                                                               ^^^^^^ unknown field

error[E0599]: no variant, associated function, or constant named `Empty` found for enum `Node` in the current scope
   --> src/lib.rs:269:30
    |
148 | enum Node {
    | --------- variant, associated function, or constant `Empty` not found for this enum
...
269 |             None => Ok(Node::Empty),
    |                              ^^^^^ variant, associated function, or constant not found in `Node`

error[E0599]: no variant, associated function, or constant named `Empty` found for enum `Node` in the current scope
   --> src/lib.rs:277:15
    |
148 | enum Node {
    | --------- variant, associated function, or constant `Empty` not found for this enum
...
277 |         Node::Empty => Ok(0),
    |               ^^^^^ variant, associated function, or constant not found in `Node`

warning: unused variable: `node`
   --> src/lib.rs:348:9
    |
348 |     let node = parser.parse_expr()?;
    |         ^^^^ help: if this is intentional, prefix it with an underscore: `_node`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

Some errors have detailed explanations: E0277, E0599, E0609.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `expr-eval` (lib) due to 4 previous errors; 1 warning emitted
error: could not compile `expr-eval` (lib test) due to 4 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.