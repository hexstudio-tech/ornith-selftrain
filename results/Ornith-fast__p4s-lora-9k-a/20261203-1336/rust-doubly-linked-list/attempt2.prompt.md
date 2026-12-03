The tests failed:
```
error[E0503]: cannot use `self.head` because it was mutably borrowed
  --> src/lib.rs:90:19
   |
87 |       pub fn cursor_front(&mut self) -> Cursor<'_, T> {
   |                           - let's call the lifetime of this reference `'1`
88 | /         Cursor {
89 | |             list: self,
   | |                   ---- `*self` is borrowed here
90 | |             curr: self.head,
   | |                   ^^^^^^^^^ use of borrowed `*self`
91 | |         }
   | |_________- returning this value requires that `*self` is borrowed for `'1`

error[E0503]: cannot use `self.tail` because it was mutably borrowed
  --> src/lib.rs:98:19
   |
95 |       pub fn cursor_back(&mut self) -> Cursor<'_, T> {
   |                          - let's call the lifetime of this reference `'1`
96 | /         Cursor {
97 | |             list: self,
   | |                   ---- `*self` is borrowed here
98 | |             curr: self.tail,
   | |                   ^^^^^^^^^ use of borrowed `*self`
99 | |         }
   | |_________- returning this value requires that `*self` is borrowed for `'1`

For more information about this error, try `rustc --explain E0503`.
error: could not compile `doubly-linked-list` (lib) due to 2 previous errors
error: could not compile `doubly-linked-list` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.