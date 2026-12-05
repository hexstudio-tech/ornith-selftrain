The tests failed:
```
error[E0599]: no method named `to_string` found for type parameter `T` in the current scope
  --> src/lib.rs:79:23
   |
49 | impl<T> Fizzy<T> {
   |      - method `to_string` not found for this type parameter
...
79 |                 value.to_string()
   |                       ^^^^^^^^^ method cannot be called on `T` due to unsatisfied trait bounds
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `to_string`, perhaps you need to restrict type parameter `T` with it:
   |
49 | impl<T: ToString> Fizzy<T> {
   |       ++++++++++

For more information about this error, try `rustc --explain E0599`.
error: could not compile `fizzy` (lib) due to 1 previous error
error: could not compile `fizzy` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.