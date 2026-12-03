The tests failed:
```
error: this file contains an unclosed delimiter
   --> src/lib.rs:158:9
    |
 79 | impl<T> Cursor<'_, T> {
    |                       - unclosed delimiter
...
158 |     ...
    |        ^

error: could not compile `doubly-linked-list` (lib) due to 1 previous error
error: could not compile `doubly-linked-list` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.