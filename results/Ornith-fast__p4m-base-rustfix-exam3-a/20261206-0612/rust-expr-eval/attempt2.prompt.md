The tests failed:
```
error[E0425]: cannot find value `vars` in this scope
   --> src/lib.rs:189:44
    |
189 |             Some(Tok::Name(name)) => match vars.get(name.as_str()) {
    |                                            ^^^^ not found in this scope
    |
help: consider importing this function
    |
  1 + use std::env::vars;
    |

error[E0506]: cannot assign to `self.pos` because it is borrowed
   --> src/lib.rs:107:13
    |
104 |     fn eat(&mut self) -> Option<&Tok> {
    |            - let's call the lifetime of this reference `'1`
105 |         let r = self.peek();
    |                 ---- `self.pos` is borrowed here
106 |         if r.is_some() {
107 |             self.pos += 1;
    |             ^^^^^^^^^^^^^ `self.pos` is assigned to here but it was already borrowed
108 |         }
109 |         r
    |         - returning this value requires that `*self` is borrowed for `'1`

warning: unused variable: `vars`
   --> src/lib.rs:239:25
    |
239 | pub fn eval(text: &str, vars: &HashMap<&str, i64>) -> Result<i64, EvalError> {
    |                         ^^^^ help: if this is intentional, prefix it with an underscore: `_vars`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

Some errors have detailed explanations: E0425, E0506.
For more information about an error, try `rustc --explain E0425`.
error: could not compile `expr-eval` (lib) due to 2 previous errors; 1 warning emitted
error: could not compile `expr-eval` (lib test) due to 2 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.