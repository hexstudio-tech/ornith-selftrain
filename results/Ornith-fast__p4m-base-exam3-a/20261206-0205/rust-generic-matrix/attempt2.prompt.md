The tests failed:
```
error[E0308]: `?` operator has incompatible types
   --> src/lib.rs:184:24
    |
184 |                 base = base.try_mul(&base)?;
    |                        ^^^^^^^^^^^^^^^^^^^^ expected `&Matrix<T>`, found `Matrix<T>`
    |
    = note: `?` operator cannot convert from `Matrix<_>` to `&Matrix<_>`
    = note: expected reference `&Matrix<_>`
                  found struct `Matrix<_>`
help: consider borrowing here
    |
184 |                 base = &base.try_mul(&base)?;
    |                        +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `generic-matrix` (lib test) due to 1 previous error
error: could not compile `generic-matrix` (lib) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.