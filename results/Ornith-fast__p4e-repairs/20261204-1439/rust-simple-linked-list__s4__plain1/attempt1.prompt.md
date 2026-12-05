The tests failed:
```
error[E0446]: private type `Iter<'a, T>` in public interface
   --> src/lib.rs:114:5
    |
 97 | struct Iter<'a, T> {
    | ------------------ `Iter<'a, T>` declared as private
...
114 |     type IntoIter = Iter<'a, T>;
    |     ^^^^^^^^^^^^^ can't leak private type

For more information about this error, try `rustc --explain E0446`.
error: could not compile `simple_linked_list` (lib) due to 1 previous error
error: could not compile `simple_linked_list` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.