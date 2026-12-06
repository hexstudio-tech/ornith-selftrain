The tests failed:
```
error[E0382]: borrow of moved value: `piece`
  --> src/lib.rs:78:36
   |
75 |                 let piece: String = chars[i..end].iter().collect();
   |                     ----- move occurs because `piece` has type `String`, which does not implement the `Copy` trait
76 |                 if i + width >= chars.len() {
77 |                     current.push(piece);
   |                                  ----- value moved here
78 |                     current_len += piece.chars().count();
   |                                    ^^^^^ value borrowed here after move
   |
   = note: borrow occurs due to deref coercion to `str`
help: consider cloning the value if the performance cost is acceptable
   |
77 |                     current.push(piece.clone());
   |                                       ++++++++

warning: value assigned to `current_len` is never read
  --> src/lib.rs:95:17
   |
95 |                 current_len = 0;
   |                 ^^^^^^^^^^^^^^^ this value is reassigned later and never used
96 |                 current.push(word.to_string());
97 |                 current_len = word_len;
   |                 ---------------------- `current_len` is overwritten here before the previous value is read
   |
   = note: `#[warn(unused_assignments)]` (part of `#[warn(unused)]`) on by default

For more information about this error, try `rustc --explain E0382`.
error: could not compile `text-wrap` (lib) due to 1 previous error; 1 warning emitted
error: could not compile `text-wrap` (lib test) due to 1 previous error; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.