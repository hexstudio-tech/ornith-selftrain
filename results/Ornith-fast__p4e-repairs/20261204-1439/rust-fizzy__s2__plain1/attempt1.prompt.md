The tests failed:
```
error[E0631]: type mismatch in closure arguments
  --> tests/fizzy.rs:56:22
   |
56 |         .add_matcher(Matcher::new(|n: i32| n % 5 == 0, "Buzz"))
   |                      ^^^^^^^^^^^^^--------^^^^^^^^^^^^^^^^^^^^
   |                      |            |
   |                      |            found signature defined here
   |                      expected due to this
   |
   = note: expected closure signature `for<'a> fn(&'a _) -> _`
              found closure signature `fn(i32) -> _`
note: required by a bound in `fizzy::Matcher::<T>::new`
  --> src/lib.rs:17:12
   |
14 | impl<T> Matcher<T> {
15 |     pub fn new<F, S>(matcher: F, subs: S) -> Matcher<T>
16 |     where
17 |         F: Fn(&T) -> bool + 'static,
   |            ^^^^^^^^^^^^^^ required by this bound in `Matcher::<T>::new`
help: consider adjusting the signature so it borrows its argument
   |
56 |         .add_matcher(Matcher::new(|n: &i32| n % 5 == 0, "Buzz"))
   |                                       +

error[E0631]: type mismatch in closure arguments
  --> tests/fizzy.rs:57:22
   |
57 |         .add_matcher(Matcher::new(|n: i32| n % 3 == 0, "Fizz"))
   |                      ^^^^^^^^^^^^^--------^^^^^^^^^^^^^^^^^^^^
   |                      |            |
   |                      |            found signature defined here
   |                      expected due to this
   |
   = note: expected closure signature `for<'a> fn(&'a _) -> _`
              found closure signature `fn(i32) -> _`
note: required by a bound in `fizzy::Matcher::<T>::new`
  --> src/lib.rs:17:12
   |
14 | impl<T> Matcher<T> {
15 |     pub fn new<F, S>(matcher: F, subs: S) -> Matcher<T>
16 |     where
17 |         F: Fn(&T) -> bool + 'static,
   |            ^^^^^^^^^^^^^^ required by this bound in `Matcher::<T>::new`
help: consider adjusting the signature so it borrows its argument
   |
57 |         .add_matcher(Matcher::new(|n: &i32| n % 3 == 0, "Fizz"))
   |                                       +

error[E0631]: type mismatch in closure arguments
  --> tests/fizzy.rs:58:22
   |
58 |         .add_matcher(Matcher::new(|n: i32| n % 7 == 0, "Bam"));
   |                      ^^^^^^^^^^^^^--------^^^^^^^^^^^^^^^^^^^
   |                      |            |
   |                      |            found signature defined here
   |                      expected due to this
   |
   = note: expected closure signature `for<'a> fn(&'a _) -> _`
              found closure signature `fn(i32) -> _`
note: required by a bound in `fizzy::Matcher::<T>::new`
  --> src/lib.rs:17:12
   |
14 | impl<T> Matcher<T> {
15 |     pub fn new<F, S>(matcher: F, subs: S) -> Matcher<T>
16 |     where
17 |         F: Fn(&T) -> bool + 'static,
   |            ^^^^^^^^^^^^^^ required by this bound in `Matcher::<T>::new`
help: consider adjusting the signature so it borrows its argument
   |
58 |         .add_matcher(Matcher::new(|n: &i32| n % 7 == 0, "Bam"));
   |                                       +

For more information about this error, try `rustc --explain E0631`.
error: could not compile `fizzy` (test "fizzy") due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.