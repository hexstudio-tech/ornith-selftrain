The tests failed:
```
error: lifetime may not live long enough
   --> src/lib.rs:106:13
    |
102 |     let flush = |paragraph: &mut Vec<&str>| -> Option<Vec<&str>> {
    |                                      -                    - let's call the lifetime of this reference `'2`
    |                                      |
    |                                      let's call the lifetime of this reference `'1`
...
106 |             Some(std::mem::take(paragraph))
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ returning this value requires that `'1` must outlive `'2`

error: could not compile `text-wrap` (lib) due to 1 previous error
error: could not compile `text-wrap` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.