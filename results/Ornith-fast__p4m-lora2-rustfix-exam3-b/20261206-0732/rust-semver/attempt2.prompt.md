The tests failed:
```
error[E0308]: mismatched types
   --> src/lib.rs:237:44
    |
237 |             version >= target && version < upper
    |                                            ^^^^^ expected `&Version`, found `Version`
    |
help: consider dereferencing the borrow
    |
237 |             version >= target && *version < upper
    |                                  +

error[E0308]: mismatched types
   --> src/lib.rs:260:44
    |
260 |             version >= target && version < upper
    |                                            ^^^^^ expected `&Version`, found `Version`
    |
help: consider dereferencing the borrow
    |
260 |             version >= target && *version < upper
    |                                  +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `semver` (lib) due to 2 previous errors
error: could not compile `semver` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.