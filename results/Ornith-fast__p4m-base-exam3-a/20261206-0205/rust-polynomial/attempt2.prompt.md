The tests failed:
```
error[E0637]: `&` without an explicit lifetime name cannot be used here
   --> src/lib.rs:261:31
    |
261 |     fn sum<I: Iterator<Item = &Poly>>(iter: I) -> Poly {
    |                               ^ explicit lifetime name needed here
    |
help: consider introducing a named lifetime parameter
    |
261 |     fn sum<'a, I: Iterator<Item = &'a Poly>>(iter: I) -> Poly {
    |            +++                     ++

For more information about this error, try `rustc --explain E0637`.
error: could not compile `polynomial` (lib) due to 1 previous error
error: could not compile `polynomial` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.