The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:78:20
   |
78 |         self.pos = (*self.pos + 1) % self.key.len();
   |         --------   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&mut usize`, found `usize`
   |         |
   |         expected due to the type of this binding
   |
help: consider dereferencing here to assign to the mutably borrowed value
   |
78 |         *self.pos = (*self.pos + 1) % self.key.len();
   |         +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `xorcism` (lib) due to 1 previous error
error: could not compile `xorcism` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.