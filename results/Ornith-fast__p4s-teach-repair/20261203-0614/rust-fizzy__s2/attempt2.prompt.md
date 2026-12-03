The tests failed:
```


error[E0308]: mismatched types
  --> src/lib.rs:87:82
   |
82 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - expected this type parameter
...
87 |         .add_matcher(Matcher::new(|n: &T| *n % T::from(3u32).unwrap() == T::from(0u32).unwrap(), "fizz"))
   |                                                                          ------- ^^^^ expected type parameter `T`, found `u32`
   |                                                                          |
   |                                                                          arguments to this function are incorrect
   |
   = note: expected type parameter `T`
                        found type `u32`
note: associated function defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:594:7

error[E0599]: no method named `unwrap` found for type parameter `T` in the current scope
  --> src/lib.rs:87:88
   |
82 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - method `unwrap` not found for this type parameter
...
87 |         .add_matcher(Matcher::new(|n: &T| *n % T::from(3u32).unwrap() == T::from(0u32).unwrap(), "fizz"))
   |                                                                                        ^^^^^^ method not found in `T`

error[E0308]: mismatched types
  --> src/lib.rs:88:56
   |
82 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - expected this type parameter
...
88 |         .add_matcher(Matcher::new(|n: &T| *n % T::from(5u32).unwrap() == T::from(0u32).unwrap(), "buzz"))
   |                                                ------- ^^^^ expected type parameter `T`, found `u32`
   |                                                |
   |                                                arguments to this function are incorrect
   |
   = note: expected type parameter `T`
                        found type `u32`
note: associated function defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:594:7

error[E0599]: no method named `unwrap` found for type parameter `T` in the current scope
  --> src/lib.rs:88:62
   |
82 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - method `unwrap` not found for this type parameter
...
88 |         .add_matcher(Matcher::new(|n: &T| *n % T::from(5u32).unwrap() == T::from(0u32).unwrap(), "buzz"))
   |                                                              ^^^^^^ method not found in `T`

error[E0308]: mismatched types
  --> src/lib.rs:88:82
   |
82 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - expected this type parameter
...
88 |         .add_matcher(Matcher::new(|n: &T| *n % T::from(5u32).unwrap() == T::from(0u32).unwrap(), "buzz"))
   |                                                                          ------- ^^^^ expected type parameter `T`, found `u32`
   |                                                                          |
   |                                                                          arguments to this function are incorrect
   |
   = note: expected type parameter `T`
                        found type `u32`
note: associated function defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/mod.rs:594:7

error[E0599]: no method named `unwrap` found for type parameter `T` in the current scope
  --> src/lib.rs:88:88
   |
82 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - method `unwrap` not found for this type parameter
...
88 |         .add_matcher(Matcher::new(|n: &T| *n % T::from(5u32).unwrap() == T::from(0u32).unwrap(), "buzz"))
   |                                                                                        ^^^^^^ method not found in `T`

Some errors have detailed explanations: E0308, E0599.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `fizzy` (lib) due to 8 previous errors
error: could not compile `fizzy` (lib test) due to 8 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.