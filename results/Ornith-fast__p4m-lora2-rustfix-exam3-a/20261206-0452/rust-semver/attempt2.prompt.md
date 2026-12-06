The tests failed:
```
error[E0119]: conflicting implementations of trait `PartialEq` for type `Version`
   --> src/lib.rs:4:24
    |
  4 | #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    |                        ^^^^^^^^^ conflicting implementation for `Version`
...
114 | impl PartialEq for Version {
    | -------------------------- first implementation here

error[E0119]: conflicting implementations of trait `Eq` for type `Version`
   --> src/lib.rs:4:35
    |
  4 | #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    |                                   ^^ conflicting implementation for `Version`
...
120 | impl Eq for Version {}
    | ------------------- first implementation here

error[E0425]: cannot find function `parse_comparator` in this scope
   --> src/lib.rs:182:30
    |
182 |             comparators.push(parse_comparator(part, s)?);
    |                              ^^^^^^^^^^^^^^^^ not found in this scope

error[E0599]: no variant, associated function, or constant named `Tilde` found for enum `Op` in the current scope
   --> src/lib.rs:223:17
    |
 24 | enum Op {
    | ------- variant, associated function, or constant `Tilde` not found for this enum
...
223 |             Op::Tilde => vec![
    |                 ^^^^^ variant, associated function, or constant not found in `Op`

error[E0599]: no variant, associated function, or constant named `Caret` found for enum `Op` in the current scope
   --> src/lib.rs:235:17
    |
 24 | enum Op {
    | ------- variant, associated function, or constant `Caret` not found for this enum
...
235 |             Op::Caret => {
    |                 ^^^^^ variant, associated function, or constant not found in `Op`

Some errors have detailed explanations: E0119, E0425, E0599.
For more information about an error, try `rustc --explain E0119`.
error: could not compile `semver` (lib) due to 5 previous errors
error: could not compile `semver` (lib test) due to 5 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.