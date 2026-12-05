The tests failed:
```
error: cannot explicitly dereference within an implicitly-borrowing pattern
  --> src/lib.rs:30:22
   |
30 |         .filter(|(_, &candidate)| candidate)
   |                      ^ reference pattern not allowed when implicitly borrowing
   |
   = note: for more information, see <https://doc.rust-lang.org/reference/patterns.html#binding-modes>
note: matching on a reference type with a non-reference pattern implicitly borrows the contents
  --> src/lib.rs:30:18
   |
30 |         .filter(|(_, &candidate)| candidate)
   |                  ^^^^^^^^^^^^^^^ this non-reference pattern matches on a reference type `&_`
help: match on the reference with a reference pattern to avoid implicitly borrowing
   |
30 |         .filter(|&(_, &candidate)| candidate)
   |                  +

error: could not compile `sieve` (lib) due to 1 previous error
error: could not compile `sieve` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.