The tests failed:
```
error[E0382]: borrow of moved value: `n`
  --> src/lib.rs:75:34
   |
67 |         iter.into_iter().map(move |n| {
   |                                    - move occurs because `n` has type `T`, which does not implement the `Copy` trait
68 |             let mut result = String::new();
69 |             for matcher in &matchers {
   |             ------------------------ inside of this loop
70 |                 if (matcher.matches)(n) {
   |                                      - value moved here, in previous iteration of loop
...
75 |                 result.push_str(&n.to_string());
   |                                  ^ value borrowed here after move
   |
help: if `T` implemented `Clone`, you could clone the value
  --> src/lib.rs:41:6
   |
41 | impl<T> Fizzy<T> {
   |      ^ consider constraining this type parameter with `Clone`
...
70 |                 if (matcher.matches)(n) {
   |                                      - you could clone this value

error[E0599]: no associated function or constant named `default` found for type parameter `T` in the current scope
  --> src/lib.rs:90:63
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - associated function or constant `default` not found for this type parameter
...
90 |         .add_matcher(Matcher::new(move |n: T| n % three == T::default(), "fizz"))
   |                                                               ^^^^^^^ associated function or constant not found in `T`
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `default`, perhaps you need to restrict type parameter `T` with it:
   |
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Default,
   |                                                               +++++++++

error[E0599]: no associated function or constant named `default` found for type parameter `T` in the current scope
  --> src/lib.rs:91:62
   |
83 | pub fn fizz_buzz<T>() -> Fizzy<T>
   |                  - associated function or constant `default` not found for this type parameter
...
91 |         .add_matcher(Matcher::new(move |n: T| n % five == T::default(), "buzz"))
   |                                                              ^^^^^^^ associated function or constant not found in `T`
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `default`, perhaps you need to restrict type parameter `T` with it:
   |
85 |     T: Rem<Output = T> + PartialEq + fmt::Display + From<u32> + Default,
   |                                                               +++++++++

error[E0310]: the parameter type `F` may not live long enough
  --> src/lib.rs:20:22
   |
20 |             matches: Box::new(matcher),
   |                      ^^^^^^^^^^^^^^^^^
   |                      |
   |                      the parameter type `F` must be valid for the static lifetime...
   |                      ...so that the type `F` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
16 |         F: Fn(T) -> bool + 'static,
   |                          +++++++++

Some errors have detailed explanations: E0310, E0382, E0599.
For more information about an error, try `rustc --explain E0310`.
error: could not compile `fizzy` (lib test) due to 4 previous errors
error: could not compile `fizzy` (lib) due to 4 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.