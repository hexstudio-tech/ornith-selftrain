The tests failed:
```
error[E0432]: unresolved import `std::index`
 --> src/lib.rs:2:10
  |
2 | use std::index::{Index, IndexMut};
  |          ^^^^^ could not find `index` in `std`

error[E0223]: ambiguous associated type
   --> src/lib.rs:162:48
    |
162 |     fn index(&self, index: (usize, usize)) -> &Self::Output {
    |                                                ^^^^^^^^^^^^
    |
help: use fully-qualified syntax
    |
162 -     fn index(&self, index: (usize, usize)) -> &Self::Output {
162 +     fn index(&self, index: (usize, usize)) -> &<Matrix<T> as BitOr>::Output {
    |
162 -     fn index(&self, index: (usize, usize)) -> &Self::Output {
162 +     fn index(&self, index: (usize, usize)) -> &<Matrix<T> as IntoFuture>::Output {
    |

error[E0223]: ambiguous associated type
   --> src/lib.rs:169:60
    |
169 |     fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
    |                                                            ^^^^^^^^^^^^
    |
help: use fully-qualified syntax
    |
169 -     fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
169 +     fn index_mut(&mut self, index: (usize, usize)) -> &mut <Matrix<T> as BitOr>::Output {
    |
169 -     fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
169 +     fn index_mut(&mut self, index: (usize, usize)) -> &mut <Matrix<T> as IntoFuture>::Output {
    |

Some errors have detailed explanations: E0223, E0432.
For more information about an error, try `rustc --explain E0223`.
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