The tests failed:
```
error[E0599]: no method named `to_string` found for type parameter `T` in the current scope
  --> src/lib.rs:78:23
   |
49 | impl<T> Fizzy<T> {
   |      - method `to_string` not found for this type parameter
...
78 |                 value.to_string()
   |                       ^^^^^^^^^ method cannot be called on `T` due to unsatisfied trait bounds
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `to_string`, perhaps you need to restrict type parameter `T` with it:
   |
49 | impl<T: ToString> Fizzy<T> {
   |       ++++++++++

error[E0310]: the parameter type `F` may not live long enough
  --> src/lib.rs:23:24
   |
23 |             predicate: Box::new(matcher),
   |                        ^^^^^^^^^^^^^^^^^
   |                        |
   |                        the parameter type `F` must be valid for the static lifetime...
   |                        ...so that the type `F` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
19 |         F: Fn(&T) -> bool + 'static,
   |                           +++++++++

error[E0596]: cannot borrow `self.matchers` as mutable, as `self` is not declared as mutable
  --> src/lib.rs:60:9
   |
60 |         self.matchers.push(matcher);
   |         ^^^^^^^^^^^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
59 |     pub fn add_matcher(mut self, matcher: Matcher<T>) -> Self {
   |                        +++

Some errors have detailed explanations: E0310, E0596, E0599.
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