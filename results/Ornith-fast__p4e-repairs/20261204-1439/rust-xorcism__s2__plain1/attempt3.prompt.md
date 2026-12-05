The tests failed:
```
 compilation time
    --> tests/xorcism.rs:1651:44
     |
1651 |             let mut xorcism = Xorcism::new(key);
     |                               ------------ ^^^ doesn't have a size known at compile-time
     |                               |
     |                               required by a bound introduced by this call
     |
     = help: the trait `Sized` is not implemented for `[u8]`
note: required by an implicit `Sized` bound in `xorcism::Xorcism::<'a>::new`
    --> src/lib.rs:16:16
     |
  12 | impl<'a> Xorcism<'a> {
...
  16 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
     |                ^^^ required by the implicit `Sized` requirement on this type parameter in `Xorcism::<'a>::new`

error[E0277]: the size for values of type `[u8]` cannot be known at compilation time
    --> tests/xorcism.rs:1664:45
     |
1664 |             let mut xorcism1 = Xorcism::new(key);
     |                                ------------ ^^^ doesn't have a size known at compile-time
     |                                |
     |                                required by a bound introduced by this call
     |
     = help: the trait `Sized` is not implemented for `[u8]`
note: required by an implicit `Sized` bound in `xorcism::Xorcism::<'a>::new`
    --> src/lib.rs:16:16
     |
  12 | impl<'a> Xorcism<'a> {
...
  16 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
     |                ^^^ required by the implicit `Sized` requirement on this type parameter in `Xorcism::<'a>::new`

error[E0277]: the size for values of type `str` cannot be known at compilation time
    --> tests/xorcism.rs:1684:45
     |
1684 |             let mut xorcism1 = Xorcism::new(KEY);
     |                                ------------ ^^^ doesn't have a size known at compile-time
     |                                |
     |                                required by a bound introduced by this call
     |
     = help: the trait `Sized` is not implemented for `str`
note: required by an implicit `Sized` bound in `xorcism::Xorcism::<'a>::new`
    --> src/lib.rs:16:16
     |
  12 | impl<'a> Xorcism<'a> {
...
  16 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
     |                ^^^ required by the implicit `Sized` requirement on this type parameter in `Xorcism::<'a>::new`

error[E0277]: the size for values of type `str` cannot be known at compilation time
    --> tests/xorcism.rs:1700:44
     |
1700 |             let mut xorcism = Xorcism::new(KEY);
     |                               ------------ ^^^ doesn't have a size known at compile-time
     |                               |
     |                               required by a bound introduced by this call
     |
     = help: the trait `Sized` is not implemented for `str`
note: required by an implicit `Sized` bound in `xorcism::Xorcism::<'a>::new`
    --> src/lib.rs:16:16
     |
  12 | impl<'a> Xorcism<'a> {
...
  16 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
     |                ^^^ required by the implicit `Sized` requirement on this type parameter in `Xorcism::<'a>::new`

error[E0277]: the size for values of type `str` cannot be known at compilation time
    --> tests/xorcism.rs:1712:45
     |
1712 |             let mut xorcism1 = Xorcism::new(KEY);
     |                                ------------ ^^^ doesn't have a size known at compile-time
     |                                |
     |                                required by a bound introduced by this call
     |
     = help: the trait `Sized` is not implemented for `str`
note: required by an implicit `Sized` bound in `xorcism::Xorcism::<'a>::new`
    --> src/lib.rs:16:16
     |
  12 | impl<'a> Xorcism<'a> {
...
  16 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
     |                ^^^ required by the implicit `Sized` requirement on this type parameter in `Xorcism::<'a>::new`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `xorcism` (test "xorcism") due to 72 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.