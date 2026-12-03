The tests failed:
```
error[E0599]: no method named `to_ascii_digit` found for reference `&char` in the current scope
  --> src/lib.rs:21:29
   |
21 |             let d = match c.to_ascii_digit() {
   |                             ^^^^^^^^^^^^^^
   |
help: there is a method `to_digit` with a similar name, but with different arguments
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/char/methods.rs:409:4

For more information about this error, try `rustc --explain E0599`.
error: could not compile `luhn_trait` (lib) due to 1 previous error
error: could not compile `luhn_trait` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.