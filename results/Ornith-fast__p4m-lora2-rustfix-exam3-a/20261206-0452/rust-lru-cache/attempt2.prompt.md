The tests failed:
```
 on how to avoid undefined behavior

error[E0133]: call to unsafe function `NonNull::<T>::as_ref` is unsafe and requires unsafe function or block
  --> src/lib.rs:81:23
   |
81 |             let key = tail.as_ref().key.clone();
   |                       ^^^^^^^^^^^^^ call to unsafe function
   |
   = note: consult the function's documentation for information on how to avoid undefined behavior

warning: variable does not need to be mutable
  --> src/lib.rs:67:13
   |
67 |         let mut box_node = Box::new(Node {
   |             ----^^^^^^^^
   |             |
   |             help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error[E0382]: use of moved value: `key`
  --> src/lib.rs:77:25
   |
50 |     pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
   |                           --- move occurs because `key` has type `K`, which does not implement the `Copy` trait
...
68 |             key,
   |             --- value moved here
...
77 |         self.map.insert(key, box_node);
   |                         ^^^ value used here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
68 |             key: key.clone(),
   |                +++++++++++++

warning: unused variable: `old`
  --> src/lib.rs:63:17
   |
63 |             let old = std::mem::replace(&mut node.value, value);
   |                 ^^^ help: if this is intentional, prefix it with an underscore: `_old`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

error[E0596]: cannot borrow `node` as mutable, as it is not declared as mutable
   --> src/lib.rs:155:21
    |
155 |             let n = node.as_mut();
    |                     ^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
153 |     unsafe fn detach(&mut self, mut node: NonNull<Node<K, V>>) {
    |                                 +++

error[E0596]: cannot borrow `prev` as mutable, as it is not declared as mutable
   --> src/lib.rs:159:13
    |
159 |             prev.as_mut().next = next;
    |             ^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
158 |         if let Some(mut prev) = prev {
    |                     +++

error[E0596]: cannot borrow `next` as mutable, as it is not declared as mutable
   --> src/lib.rs:164:13
    |
164 |             next.as_mut().prev = prev;
    |             ^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
163 |         if let Some(mut next) = next {
    |                     +++

error[E0596]: cannot borrow `node` as mutable, as it is not declared as mutable
   --> src/lib.rs:171:17
    |
171 |         let n = node.as_mut();
    |                 ^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
170 |     unsafe fn push_front(&mut self, mut node: NonNull<Node<K, V>>) {
    |                                     +++

error[E0596]: cannot borrow `head` as mutable, as it is not declared as mutable
   --> src/lib.rs:175:13
    |
175 |             head.as_mut().prev = Some(node);
    |             ^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
174 |         if let Some(mut head) = self.head {
    |                     +++

error[E0133]: call to unsafe function `NonNull::<T>::as_ref` is unsafe and requires unsafe function or block
   --> src/lib.rs:199:17
    |
199 |         let r = node.as_ref();
    |                 ^^^^^^^^^^^^^ call to unsafe function
    |
    = note: consult the function's documentation for information on how to avoid undefined behavior

Some errors have detailed explanations: E0133, E0382, E0596.
For more information about an error, try `rustc --explain E0133`.
error: could not compile `lru-cache` (lib) due to 9 previous errors; 2 warnings emitted
error: could not compile `lru-cache` (lib test) due to 9 previous errors; 2 warnings emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.