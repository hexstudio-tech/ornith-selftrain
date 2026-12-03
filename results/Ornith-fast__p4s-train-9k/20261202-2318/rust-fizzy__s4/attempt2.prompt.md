The tests failed:
```
             required by a bound introduced by this call
    |
note: required by a bound in `is_divisible_by`
   --> src/lib.rs:106:63
    |
106 | fn is_divisible_by<T: std::ops::Rem<Output = T> + PartialEq + From<u8>>(
    |                                                               ^^^^^^^^ required by this bound in `is_divisible_by`
help: consider restricting type parameter `T` with trait `From`
    |
 96 | pub fn fizz_buzz<T: std::convert::From<u8>>() -> Fizzy<T> {
    |                   ++++++++++++++++++++++++

error[E0277]: cannot calculate the remainder of `T` divided by `T`
   --> src/lib.rs:99:59
    |
 99 |         .add_matcher(Matcher::new(|x: &T| is_divisible_by(x, 5), "buzz"))
    |                                           --------------- ^ no implementation for `T % T`
    |                                           |
    |                                           required by a bound introduced by this call
    |
note: required by a bound in `is_divisible_by`
   --> src/lib.rs:106:23
    |
106 | fn is_divisible_by<T: std::ops::Rem<Output = T> + PartialEq + From<u8>>(
    |                       ^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `is_divisible_by`
help: consider restricting type parameter `T` with trait `Rem`
    |
 96 | pub fn fizz_buzz<T: std::ops::Rem>() -> Fizzy<T> {
    |                   +++++++++++++++

error[E0277]: can't compare `T` with `T`
   --> src/lib.rs:99:59
    |
 99 |         .add_matcher(Matcher::new(|x: &T| is_divisible_by(x, 5), "buzz"))
    |                                           --------------- ^ no implementation for `T == T`
    |                                           |
    |                                           required by a bound introduced by this call
    |
note: required by a bound in `is_divisible_by`
   --> src/lib.rs:106:51
    |
106 | fn is_divisible_by<T: std::ops::Rem<Output = T> + PartialEq + From<u8>>(
    |                                                   ^^^^^^^^^ required by this bound in `is_divisible_by`
help: consider restricting type parameter `T` with trait `PartialEq`
    |
 96 | pub fn fizz_buzz<T: std::cmp::PartialEq>() -> Fizzy<T> {
    |                   +++++++++++++++++++++

error[E0277]: the trait bound `T: From<u8>` is not satisfied
   --> src/lib.rs:99:59
    |
 99 |         .add_matcher(Matcher::new(|x: &T| is_divisible_by(x, 5), "buzz"))
    |                                           --------------- ^ the trait `From<u8>` is not implemented for `T`
    |                                           |
    |                                           required by a bound introduced by this call
    |
note: required by a bound in `is_divisible_by`
   --> src/lib.rs:106:63
    |
106 | fn is_divisible_by<T: std::ops::Rem<Output = T> + PartialEq + From<u8>>(
    |                                                               ^^^^^^^^ required by this bound in `is_divisible_by`
help: consider restricting type parameter `T` with trait `From`
    |
 96 | pub fn fizz_buzz<T: std::convert::From<u8>>() -> Fizzy<T> {
    |                   ++++++++++++++++++++++++

error[E0507]: cannot move out of `*value` which is behind a shared reference
   --> src/lib.rs:110:5
    |
110 |     *value % T::from(divisor) == T::from(0)
    |     ^^^^^^ move occurs because `*value` has type `T`, which does not implement the `Copy` trait
    |
help: if `T` implemented `Clone`, you could clone the value
   --> src/lib.rs:106:20
    |
106 | fn is_divisible_by<T: std::ops::Rem<Output = T> + PartialEq + From<u8>>(
    |                    ^ consider constraining this type parameter with `Clone`
...
110 |     *value % T::from(divisor) == T::from(0)
    |     ------ you could clone this value

Some errors have detailed explanations: E0107, E0277, E0507, E0599.
For more information about an error, try `rustc --explain E0107`.
error: could not compile `fizzy` (lib) due to 17 previous errors
error: could not compile `fizzy` (lib test) due to 17 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.