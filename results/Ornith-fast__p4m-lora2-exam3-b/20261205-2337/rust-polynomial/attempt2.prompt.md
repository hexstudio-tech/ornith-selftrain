The tests failed:
```
error[E0308]: mismatched types
   --> src/lib.rs:183:37
    |
183 |         (0..len).all(|i| self.coeff(i) == other.coeff(i))
    |                               ----- ^ expected `u32`, found `usize`
    |                               |
    |                               arguments to this method are incorrect
    |
note: method defined here
   --> src/lib.rs:35:12
    |
 35 |     pub fn coeff(&self, exponent: u32) -> i64 {
    |            ^^^^^        -------------
help: you can convert a `usize` to a `u32` and panic if the converted value doesn't fit
    |
183 |         (0..len).all(|i| self.coeff(i.try_into().unwrap()) == other.coeff(i))
    |                                      ++++++++++++++++++++

error[E0308]: mismatched types
   --> src/lib.rs:183:55
    |
183 |         (0..len).all(|i| self.coeff(i) == other.coeff(i))
    |                                                 ----- ^ expected `u32`, found `usize`
    |                                                 |
    |                                                 arguments to this method are incorrect
    |
note: method defined here
   --> src/lib.rs:35:12
    |
 35 |     pub fn coeff(&self, exponent: u32) -> i64 {
    |            ^^^^^        -------------
help: you can convert a `usize` to a `u32` and panic if the converted value doesn't fit
    |
183 |         (0..len).all(|i| self.coeff(i) == other.coeff(i.try_into().unwrap()))
    |                                                        ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `polynomial` (lib) due to 2 previous errors
error: could not compile `polynomial` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.