The tests failed:
```
error[E0277]: the trait bound `T: Clone` is not satisfied
  --> src/lib.rs:35:18
   |
35 |             data.extend_from_slice(row);
   |                  ^^^^^^^^^^^^^^^^^ the trait `Clone` is not implemented for `T`
   |
note: required by a bound in `Vec::<T, A>::extend_from_slice`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3562:4
help: consider restricting type parameter `T` with trait `Clone`
   |
19 | impl<T: std::clone::Clone> Matrix<T> {
   |       +++++++++++++++++++

error[E0277]: the trait bound `T: Clone` is not satisfied
  --> src/lib.rs:96:29
   |
96 |         let mut data = vec![T::from(0); n * n];
   |                        -----^^^^^^^^^^--------
   |                        |    |
   |                        |    the trait `Clone` is not implemented for `T`
   |                        required by a bound introduced by this call
   |
note: required by a bound in `std::vec::from_elem`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3734:0
help: consider further restricting type parameter `T` with trait `Clone`
   |
94 | impl<T: From<u8> + std::clone::Clone> Matrix<T> {
   |                  +++++++++++++++++++

error[E0507]: cannot move out of index of `Vec<T>`
  --> src/lib.rs:76:50
   |
76 |                 result.data[c * self.rows + r] = self.data[r * self.cols + c];
   |                                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ move occurs because value has type `T`, which does not implement the `Copy` trait
   |
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:19:6
   |
19 | impl<T> Matrix<T> {
   |      ^ consider constraining this type parameter with `Clone`
...
76 |                 result.data[c * self.rows + r] = self.data[r * self.cols + c];
   |                                                  ---------------------------- you could clone this value

Some errors have detailed explanations: E0277, E0507.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `generic-matrix` (lib) due to 3 previous errors
error: could not compile `generic-matrix` (lib test) due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.