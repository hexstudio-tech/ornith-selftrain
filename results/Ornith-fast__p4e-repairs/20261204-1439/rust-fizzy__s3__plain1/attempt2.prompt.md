The tests failed:
```
error[E0369]: cannot calculate the remainder of `&T` divided by `&T`
  --> src/lib.rs:82:19
   |
82 |         |n: &T| n % &T::from(3) == T::default(),
   |                 - ^ ----------- &T
   |                 |
   |                 &T
   |
help: consider extending the `where` clause, but there might be an alternative better way to express this requirement
   |
78 |     T: Rem<Output = T> + PartialEq + Display + Default + From<i32>, &T: Rem<&T>
   |                                                                     +++++++++++

error[E0369]: cannot calculate the remainder of `&T` divided by `&T`
  --> src/lib.rs:86:19
   |
86 |         |n: &T| n % &T::from(5) == T::default(),
   |                 - ^ ----------- &T
   |                 |
   |                 &T
   |
help: consider extending the `where` clause, but there might be an alternative better way to express this requirement
   |
78 |     T: Rem<Output = T> + PartialEq + Display + Default + From<i32>, &T: Rem<&T>
   |                                                                     +++++++++++

For more information about this error, try `rustc --explain E0369`.
error: could not compile `fizzy` (lib) due to 2 previous errors
error: could not compile `fizzy` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.