The tests failed:
```
error[E0596]: cannot borrow `saddle_points` as mutable, as it is not declared as mutable
  --> src/lib.rs:25:17
   |
25 |                 saddle_points.push((i, j));
   |                 ^^^^^^^^^^^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
 2 |     let mut saddle_points = Vec::new();
   |         +++

For more information about this error, try `rustc --explain E0596`.
error: could not compile `saddle_points` (lib) due to 1 previous error
error: could not compile `saddle_points` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.