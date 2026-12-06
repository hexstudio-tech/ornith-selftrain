The tests failed:
```
error[E0384]: cannot assign to immutable argument `line`
  --> src/lib.rs:65:21
   |
65 |                     line += 1;
   |                     ^^^^^^^^^ cannot assign to immutable argument
   |
help: consider making this binding mutable
   |
28 |     mut line: usize,
   |     +++

For more information about this error, try `rustc --explain E0384`.
error: could not compile `csv` (lib test) due to 1 previous error
error: could not compile `csv` (lib) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.