The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:19:30
   |
 8 | pub fn find<T, U>(array: &[T], key: U) -> Option<usize>
   |             -  - found type parameter
   |             |
   |             expected type parameter
...
19 |         match array[mid].cmp(&key) {
   |                          --- ^^^^ expected `&T`, found `&U`
   |                          |
   |                          arguments to this method are incorrect
   |
   = note: expected reference `&T`
              found reference `&U`
   = note: a type parameter was expected, but a different one was found; you might be missing a type parameter or trait bound
   = note: for more information, visit https://doc.rust-lang.org/book/ch10-02-traits.html#traits-as-parameters
note: method defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/cmp.rs:1063:7
note: the `cmp` call is resolved to the method in `std::cmp::Ord`, shadowing the method of the same name on trait `std::iter::Iterator`
  --> src/lib.rs:19:26
   |
19 |         match array[mid].cmp(&key) {
   |                          ^^^ refers to `std::cmp::Ord::cmp`
help: you might have meant to call the other method; you can use the fully-qualified path to call it explicitly
   |
19 -         match array[mid].cmp(&key) {
19 +         match <_ as std::iter::Iterator>::cmp::<_>(array[mid], &key) {
   |

For more information about this error, try `rustc --explain E0308`.
error: could not compile `binary_search` (lib) due to 1 previous error
error: could not compile `binary_search` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.