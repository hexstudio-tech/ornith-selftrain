The tests failed:
```
error[E0432]: unresolved import `pre_implemented`
   --> src/lib.rs:320:9
    |
320 | pub use pre_implemented::*;
    |         ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `pre_implemented`
    |
help: to make use of source file src/pre_implemented.rs, use `mod pre_implemented` in this file to declare the module
    |
 20 + mod pre_implemented;
    |

For more information about this error, try `rustc --explain E0432`.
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