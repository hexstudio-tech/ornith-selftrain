The tests failed:
```
error[E0308]: mismatched types
 --> src/lib.rs:5:16
  |
5 |         if let Some(lower) = c.to_ascii_lowercase() {
  |                ^^^^^^^^^^^   ---------------------- this expression has type `char`
  |                |
  |                expected `char`, found `Option<_>`
  |
  = note: expected type `char`
             found enum `Option<_>`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `pangram` (lib) due to 1 previous error
error: could not compile `pangram` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.