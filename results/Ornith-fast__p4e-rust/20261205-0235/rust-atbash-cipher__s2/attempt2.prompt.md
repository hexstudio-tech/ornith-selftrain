The tests failed:
```
error[E0369]: cannot subtract `u8` from `char`
  --> src/lib.rs:12:28
   |
12 |                 (b'z' - (c - b'a')) as char
   |                          - ^ ---- u8
   |                          |
   |                          char

error[E0369]: cannot subtract `u8` from `char`
  --> src/lib.rs:37:28
   |
37 |                 (b'z' - (c - b'a')) as char
   |                          - ^ ---- u8
   |                          |
   |                          char

For more information about this error, try `rustc --explain E0369`.
error: could not compile `atbash_cipher` (lib) due to 2 previous errors
error: could not compile `atbash_cipher` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.