The tests failed:
```
error[E0507]: cannot move out of index of `Vec<T>`
  --> src/lib.rs:47:27
   |
47 |                 data.push(self.data[r * self.cols + c]);
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ move occurs because value has type `T`, which does not implement the `Copy` trait
   |
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:18:6
   |
18 | impl<T> Matrix<T> {
   |      ^ consider constraining this type parameter with `Clone`
...
47 |                 data.push(self.data[r * self.cols + c]);
   |                           ---------------------------- you could clone this value

For more information about this error, try `rustc --explain E0507`.
error: could not compile `generic-matrix` (lib) due to 1 previous error
error: could not compile `generic-matrix` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.