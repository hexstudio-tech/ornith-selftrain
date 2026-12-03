The tests failed:
```
error[E0609]: no field `scale` on type `Vec<u8>`
   --> src/lib.rs:129:42
    |
129 |                 for _ in 0..(b.scale - a.scale) {
    |                                          ^^^^^ unknown field

error[E0609]: no field `scale` on type `Vec<u8>`
   --> src/lib.rs:136:42
    |
136 |                 for _ in 0..(a.scale - b.scale) {
    |                                          ^^^^^ unknown field

For more information about this error, try `rustc --explain E0609`.
error: could not compile `decimal` (lib) due to 2 previous errors
error: could not compile `decimal` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.