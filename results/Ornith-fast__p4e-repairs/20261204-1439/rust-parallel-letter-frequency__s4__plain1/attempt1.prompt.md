The tests failed:
```
error[E0277]: a value of type `Vec<JoinHandle<HashMap<char, usize>>>` cannot be built from an iterator over elements of type `ScopedJoinHandle<'_, HashMap<char, {integer}>>`
  --> src/lib.rs:38:14
   |
38 |             .collect();
   |              ^^^^^^^ value of type `Vec<JoinHandle<HashMap<char, usize>>>` cannot be built from `std::iter::Iterator<Item=ScopedJoinHandle<'_, HashMap<char, {integer}>>>`
   |
help: the trait `FromIterator<ScopedJoinHandle<'_, HashMap<char, {integer}>>>` is not implemented for `Vec<JoinHandle<HashMap<char, usize>>>`
      but trait `FromIterator<JoinHandle<HashMap<char, usize>>>` is implemented for it
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3955:0
   = help: for that trait implementation, expected `JoinHandle<HashMap<char, usize>>`, found `ScopedJoinHandle<'_, HashMap<char, {integer}>>`
note: the method call chain might not have had the expected associated types
  --> src/lib.rs:25:14
   |
15 |       let chunks: Vec<&[&str]> = input.chunks(chunk_size).collect();
   |                                  ----- ------------------ `Iterator::Item` is `&[&str]` here
   |                                  |
   |                                  this expression has type `&[&str]`
...
24 |               .into_iter()
   |                ----------- `Iterator::Item` is `&[&str]` here
25 |               .map(|chunk| {
   |  ______________^
26 | |                 scope.spawn(move || {
27 | |                     let mut counts = HashMap::new();
28 | |                     for &text in chunk {
...  |
36 | |                 })
37 | |             })
   | |______________^ `Iterator::Item` changed to `ScopedJoinHandle<'_, HashMap<char, {integer}>>` here
note: required by a bound in `collect`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

For more information about this error, try `rustc --explain E0277`.
error: could not compile `parallel_letter_frequency` (lib) due to 1 previous error
error: could not compile `parallel_letter_frequency` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.