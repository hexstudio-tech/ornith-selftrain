The tests failed:
```
error[E0277]: the trait bound `i32: From<u32>` is not satisfied
  --> tests/fizzy.rs:5:30
   |
 5 |     let actual = fizz_buzz::<i32>().apply(1..=16).collect::<Vec<_>>();
   |                              ^^^ the trait `From<u32>` is not implemented for `i32`
   |
   = help: `i32` implements trait `From<T>`:
             From<bool>
             From<i16>
             From<i8>
             From<u16>
             From<u8>
note: required by a bound in `fizzy::fizz_buzz`
  --> src/lib.rs:85:53
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
84 | where
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Copy + 'static,
   |                                                     ^^^^^^^^^ required by this bound in `fizz_buzz`

error[E0277]: the trait bound `u8: From<u32>` is not satisfied
  --> tests/fizzy.rs:16:30
   |
16 |     let actual = fizz_buzz::<u8>().apply(1_u8..=16).collect::<Vec<_>>();
   |                              ^^ the trait `From<u32>` is not implemented for `u8`
   |
help: `u8` implements trait `From<T>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/num.rs:119:8
   |
   = note: `From<bool>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/num.rs:140:0
   |
   = note: in this macro invocation
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ascii/ascii_char.rs:1168:12
   |
   = note: `From<std::ascii::Char>`
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ascii/ascii_char.rs:1178:0
   |
   = note: in this macro invocation
note: required by a bound in `fizzy::fizz_buzz`
  --> src/lib.rs:85:53
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
84 | where
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Copy + 'static,
   |                                                     ^^^^^^^^^ required by this bound in `fizz_buzz`
   = note: this error originates in the macro `impl_from_bool` which comes from the expansion of the macro `into_int_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the trait bound `i32: From<u32>` is not satisfied
  --> tests/fizzy.rs:39:30
   |
39 |     let actual = fizz_buzz::<i32>()
   |                              ^^^ the trait `From<u32>` is not implemented for `i32`
   |
   = help: `i32` implements trait `From<T>`:
             From<bool>
             From<i16>
             From<i8>
             From<u16>
             From<u8>
note: required by a bound in `fizzy::fizz_buzz`
  --> src/lib.rs:85:53
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
84 | where
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Copy + 'static,
   |                                                     ^^^^^^^^^ required by this bound in `fizz_buzz`

error[E0277]: the trait bound `Fizzable: From<u32>` is not satisfied
   --> tests/fizzy.rs:118:30
    |
118 |     let actual = fizz_buzz::<Fizzable>()
    |                              ^^^^^^^^ unsatisfied trait bound
    |
help: the trait `From<u32>` is not implemented for `Fizzable`
      but trait `From<u8>` is implemented for it
   --> tests/fizzy.rs:87:5
    |
 87 |     impl From<u8> for Fizzable {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: for that trait implementation, expected `u8`, found `u32`
    = note: there are multiple different versions of crate `fizzy` in the dependency graph
    = help: you can use `cargo tree` to explore your dependency tree
note: required by a bound in `fizzy::fizz_buzz`
   --> src/lib.rs:85:53
    |
 83 | pub fn fizz_buzz<T>() -> Fizzy<T>
 84 | where
 85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Copy + 'static,
    |                                                     ^^^^^^^^^ required by this bound in `fizz_buzz`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `fizzy` (test "fizzy") due to 4 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.