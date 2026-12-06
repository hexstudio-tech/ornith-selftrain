The tests failed:
```
error[E0277]: `Version` doesn't implement `Debug`
   --> src/lib.rs:153:5
    |
150 | #[derive(Debug, Clone)]
    |          ----- in this derive macro expansion
...
153 |     version: Version,
    |     ^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Version`
    |
help: consider annotating `Version` with `#[derive(Debug)]`
    |
  1 + #[derive(Debug)]
  2 | pub struct Version {
    |

error[E0277]: the trait bound `Version: Clone` is not satisfied
   --> src/lib.rs:153:5
    |
150 | #[derive(Debug, Clone)]
    |                 ----- in this derive macro expansion
...
153 |     version: Version,
    |     ^^^^^^^^^^^^^^^^ the trait `Clone` is not implemented for `Version`
    |
help: consider annotating `Version` with `#[derive(Clone)]`
    |
  1 + #[derive(Clone)]
  2 | pub struct Version {
    |

error[E0308]: mismatched types
   --> src/lib.rs:203:52
    |
203 |             Op::Tilde => v >= &self.version && v < self.tilde_upper(),
    |                                                    ^^^^^^^^^^^^^^^^^^ expected `&Version`, found `Version`
    |
help: consider dereferencing the borrow
    |
203 |             Op::Tilde => v >= &self.version && *v < self.tilde_upper(),
    |                                                +

error[E0308]: mismatched types
   --> src/lib.rs:204:52
    |
204 |             Op::Caret => v >= &self.version && v < self.caret_upper(),
    |                                                    ^^^^^^^^^^^^^^^^^^ expected `&Version`, found `Version`
    |
help: consider dereferencing the borrow
    |
204 |             Op::Caret => v >= &self.version && *v < self.caret_upper(),
    |                                                +

Some errors have detailed explanations: E0277, E0308.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `semver` (lib test) due to 4 previous errors
error: could not compile `semver` (lib) due to 4 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.