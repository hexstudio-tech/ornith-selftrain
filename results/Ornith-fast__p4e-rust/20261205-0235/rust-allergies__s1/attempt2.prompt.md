The tests failed:
```
error[E0605]: non-primitive cast: `i32` as `Allergen`
  --> src/lib.rs:30:22
   |
30 |             .map(|i| i as Allergen)
   |                      ^^^^^^^^^^^^^ an `as` expression can only be used to convert between primitive types or to coerce to a specific trait object

error[E0507]: cannot move out of `*allergen` which is behind a shared reference
  --> src/lib.rs:23:21
   |
23 |         let index = *allergen as u32;
   |                     ^^^^^^^^^ move occurs because `*allergen` has type `Allergen`, which does not implement the `Copy` trait
   |
note: if `Allergen` implemented `Clone`, you could clone the value
  --> src/lib.rs:6:1
   |
 6 | pub enum Allergen {
   | ^^^^^^^^^^^^^^^^^ consider implementing `Clone` for this type
...
23 |         let index = *allergen as u32;
   |                     --------- you could clone this value

Some errors have detailed explanations: E0507, E0605.
For more information about an error, try `rustc --explain E0507`.
error: could not compile `allergies` (lib test) due to 2 previous errors
error: could not compile `allergies` (lib) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.