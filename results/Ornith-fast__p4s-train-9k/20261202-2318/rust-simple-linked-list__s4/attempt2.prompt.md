The tests failed:
```
error[E0596]: cannot borrow `self` as mutable, as it is not declared as mutable
  --> src/lib.rs:56:35
   |
56 |         while let Some(element) = self.pop() {
   |                                   ^^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
54 |     pub fn rev(mut self) -> SimpleLinkedList<T> {
   |                +++

For more information about this error, try `rustc --explain E0596`.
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