The tests failed:
```
error[E0277]: the trait bound `Option<T>: Clone` is not satisfied
  --> src/lib.rs:21:26
   |
21 |             buffer: vec![None; capacity],
   |                     -----^^^^-----------
   |                     |    |
   |                     |    the trait `Clone` is not implemented for `Option<T>`
   |                     required by a bound introduced by this call
   |
   = note: required for `Option<T>` to implement `Clone`
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider borrowing here
   |
21 |             buffer: vec![&None; capacity],
   |                          +

For more information about this error, try `rustc --explain E0277`.
error: could not compile `circular_buffer` (lib) due to 1 previous error
error: could not compile `circular_buffer` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.