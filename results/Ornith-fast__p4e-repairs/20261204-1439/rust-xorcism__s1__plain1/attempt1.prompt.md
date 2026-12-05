The tests failed:
```
error[E0369]: cannot calculate the remainder of `&mut usize` divided by `usize`
  --> src/lib.rs:76:32
   |
76 |         let current = self.pos % self.key.len();
   |                       -------- ^ -------------- usize
   |                       |
   |                       &mut usize
   |
help: `%` can be used on `usize` if you dereference the left-hand side
   |
76 |         let current = *self.pos % self.key.len();
   |                       +

error[E0369]: cannot add `{integer}` to `&mut usize`
  --> src/lib.rs:78:30
   |
78 |         self.pos = (self.pos + 1) % self.key.len();
   |                     -------- ^ - {integer}
   |                     |
   |                     &mut usize
   |
help: `+` can be used on `usize` if you dereference the left-hand side
   |
78 |         self.pos = (*self.pos + 1) % self.key.len();
   |                     +

For more information about this error, try `rustc --explain E0369`.
error: could not compile `xorcism` (lib) due to 2 previous errors
error: could not compile `xorcism` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.