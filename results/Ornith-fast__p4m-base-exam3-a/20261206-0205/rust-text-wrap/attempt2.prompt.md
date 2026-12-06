The tests failed:
```
error[E0596]: cannot borrow `*cur` as mutable, as it is behind a `&` reference
   --> src/lib.rs:105:25
    |
105 |                         cur.push(' ');
    |                         ^^^ `cur` is a `&` reference, so it cannot be borrowed as mutable

error[E0596]: cannot borrow `*cur` as mutable, as it is behind a `&` reference
   --> src/lib.rs:106:25
    |
106 |                         cur.push_str(word);
    |                         ^^^ `cur` is a `&` reference, so it cannot be borrowed as mutable

For more information about this error, try `rustc --explain E0596`.
error: could not compile `text-wrap` (lib) due to 2 previous errors
error: could not compile `text-wrap` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.