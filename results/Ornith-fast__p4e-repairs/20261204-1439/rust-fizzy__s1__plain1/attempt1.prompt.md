The tests failed:
```

  --> src/lib.rs:16:12
   |
16 |         F: Fn(T) -> bool + 'static,
   |            ^^^^^^^^^^^^^
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:83:18
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  ^ consider constraining this type parameter with `Clone`
...
91 |         .add_matcher(Matcher::new(move |n: T| n % three == zero, "fizz"))
   |                                                   ----- you could clone this value

error[E0310]: the parameter type `T` may not live long enough
  --> src/lib.rs:92:22
   |
92 |         .add_matcher(Matcher::new(move |n: T| n % five == zero, "buzz"))
   |                      ^^^^^^^^^^^^
   |                      |
   |                      the parameter type `T` must be valid for the static lifetime...
   |                      ...so that the type `T` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + 'static,
   |                                                               +++++++++

error[E0382]: use of moved value: `zero`
  --> src/lib.rs:92:35
   |
89 |     let zero = T::from(0u32);
   |         ---- move occurs because `zero` has type `T`, which does not implement the `Copy` trait
90 |     Fizzy::new()
91 |         .add_matcher(Matcher::new(move |n: T| n % three == zero, "fizz"))
   |                                   -----------              ---- variable moved due to use in closure
   |                                   |
   |                                   value moved into closure here
92 |         .add_matcher(Matcher::new(move |n: T| n % five == zero, "buzz"))
   |                                   ^^^^^^^^^^^             ---- use occurs due to use in closure
   |                                   |
   |                                   value used here after move
   |
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:83:18
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  ^ consider constraining this type parameter with `Clone`
...
91 |         .add_matcher(Matcher::new(move |n: T| n % three == zero, "fizz"))
   |                                                            ---- you could clone this value
help: consider further restricting type parameter `T` with trait `Copy`
   |
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Copy,
   |                                                               ++++++

error[E0507]: cannot move out of `five`, a captured variable in an `Fn` closure
  --> src/lib.rs:92:51
   |
88 |     let five = 5u32.into();
   |         ----   ----------- move occurs because `five` has type `T`, which does not implement the `Copy` trait
   |         |
   |         captured outer variable
...
92 |         .add_matcher(Matcher::new(move |n: T| n % five == zero, "buzz"))
   |                                   -----------     ^^^^ `five` is moved here
   |                                   |
   |                                   captured by this `Fn` closure
   |
help: `Fn` and `FnMut` closures require captured values to be able to be consumed multiple times, but `FnOnce` closures may consume them only once
  --> src/lib.rs:16:12
   |
16 |         F: Fn(T) -> bool + 'static,
   |            ^^^^^^^^^^^^^
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:83:18
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  ^ consider constraining this type parameter with `Clone`
...
92 |         .add_matcher(Matcher::new(move |n: T| n % five == zero, "buzz"))
   |                                                   ---- you could clone this value

Some errors have detailed explanations: E0310, E0382, E0507.
For more information about an error, try `rustc --explain E0310`.
error: could not compile `fizzy` (lib) due to 5 previous errors
error: could not compile `fizzy` (lib test) due to 5 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.