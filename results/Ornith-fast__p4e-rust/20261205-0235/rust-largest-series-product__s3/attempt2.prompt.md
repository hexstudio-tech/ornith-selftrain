The tests failed:
```
error[E0277]: a value of type `Vec<u64>` cannot be built from an iterator over elements of type `u32`
  --> src/lib.rs:21:20
   |
21 |         .collect::<Result<Vec<u64>, Error>>()?;
   |          -------   ^^^^^^^^^^^^^^^^^^^^^^^ value of type `Vec<u64>` cannot be built from `std::iter::Iterator<Item=u32>`
   |          |
   |          required by a bound introduced by this call
   |
help: the trait `FromIterator<u32>` is not implemented for `Vec<u64>`
      but trait `FromIterator<u64>` is implemented for it
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3955:0
   = help: for that trait implementation, expected `u64`, found `u32`
   = note: required for `Result<Vec<u64>, Error>` to implement `FromIterator<Result<u32, Error>>`
note: required by a bound in `collect`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

For more information about this error, try `rustc --explain E0277`.
error: could not compile `largest_series_product` (lib) due to 1 previous error
error: could not compile `largest_series_product` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.