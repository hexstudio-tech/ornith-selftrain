The tests failed:
```
error[E0308]: mismatched types
   --> src/lib.rs:115:21
    |
115 |         if let Some(&idx) = self.map.remove(key) {
    |                     ^^^^    -------------------- this expression has type `Option<usize>`
    |                     |
    |                     expected `usize`, found `&_`
    |
    = note:   expected type `usize`
            found reference `&_`
help: consider removing `&` from the pattern
    |
115 -         if let Some(&idx) = self.map.remove(key) {
115 +         if let Some(idx) = self.map.remove(key) {
    |

error[E0382]: use of moved value: `key`
   --> src/lib.rs:68:25
    |
 55 |     pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    |                           --- move occurs because `key` has type `K`, which does not implement the `Copy` trait
...
 67 |         let idx = self.alloc_node(key, value);
    |                                   --- value moved here
 68 |         self.map.insert(key, idx);
    |                         ^^^ value used here after move
    |
note: consider changing this parameter type in method `alloc_node` to borrow instead if owning the value isn't necessary
   --> src/lib.rs:140:35
    |
140 |     fn alloc_node(&mut self, key: K, value: V) -> usize {
    |        ---------- in this method  ^ this parameter takes ownership of the value
help: consider cloning the value if the performance cost is acceptable
    |
 67 |         let idx = self.alloc_node(key.clone(), value);
    |                                      ++++++++

Some errors have detailed explanations: E0308, E0382.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `lru-cache` (lib) due to 2 previous errors
error: could not compile `lru-cache` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.