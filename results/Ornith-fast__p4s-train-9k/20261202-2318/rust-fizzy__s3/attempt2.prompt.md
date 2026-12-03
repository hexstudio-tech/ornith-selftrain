The tests failed:
```
error[E0310]: the parameter type `F` may not live long enough
  --> src/lib.rs:21:22
   |
21 |             matcher: Box::new(matcher),
   |                      ^^^^^^^^^^^^^^^^^
   |                      |
   |                      the parameter type `F` must be valid for the static lifetime...
   |                      ...so that the type `F` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
17 |         F: Fn(&T) -> bool + 'static,
   |                           +++++++++

error[E0507]: cannot move out of `*n` which is behind a shared reference
  --> src/lib.rs:82:17
   |
82 |         |n: &T| *n % T::from(3) == T::default(),
   |                 ^^ move occurs because `*n` has type `T`, which does not implement the `Copy` trait
   |
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:76:18
   |
76 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  ^ consider constraining this type parameter with `Clone`
...
82 |         |n: &T| *n % T::from(3) == T::default(),
   |                 -- you could clone this value

error[E0507]: cannot move out of `*n` which is behind a shared reference
  --> src/lib.rs:86:17
   |
86 |         |n: &T| *n % T::from(5) == T::default(),
   |                 ^^ move occurs because `*n` has type `T`, which does not implement the `Copy` trait
   |
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:76:18
   |
76 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  ^ consider constraining this type parameter with `Clone`
...
86 |         |n: &T| *n % T::from(5) == T::default(),
   |                 -- you could clone this value

Some errors have detailed explanations: E0310, E0507.
For more information about an error, try `rustc --explain E0310`.
error: could not compile `fizzy` (lib) due to 3 previous errors
error: could not compile `fizzy` (lib test) due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.