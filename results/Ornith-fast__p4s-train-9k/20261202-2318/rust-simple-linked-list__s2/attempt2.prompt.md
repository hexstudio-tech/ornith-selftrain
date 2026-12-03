The tests failed:
```
error[E0599]: no method named `push_front` found for struct `Vec<_>` in the current scope
   --> src/lib.rs:100:20
    |
100 |             result.push_front(element);
    |                    ^^^^^^^^^^
    |
help: there is a method `push_mut` with a similar name
    |
100 -             result.push_front(element);
100 +             result.push_mut(element);
    |

error[E0596]: cannot borrow `self` as mutable, as it is not declared as mutable
  --> src/lib.rs:58:35
   |
58 |         while let Some(element) = self.pop() {
   |                                   ^^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
56 |     pub fn rev(mut self) -> SimpleLinkedList<T> {
   |                +++

Some errors have detailed explanations: E0596, E0599.
For more information about an error, try `rustc --explain E0596`.
error: could not compile `simple_linked_list` (lib) due to 2 previous errors
error: could not compile `simple_linked_list` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.