The tests failed:
```
error[E0119]: conflicting implementations of trait `DefaultPlaceholder`
   --> src/lib.rs:208:1
    |
202 | impl<K: Eq + Hash + Clone> DefaultPlaceholder for K {
    | --------------------------------------------------- first implementation here
...
208 | impl<V> DefaultPlaceholder for V {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ conflicting implementation

error[E0382]: use of moved value: `key`
   --> src/lib.rs:146:25
    |
106 |     pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    |                           --- move occurs because `key` has type `K`, which does not implement the `Copy` trait
...
136 |                     key,
    |                     --- value moved here
...
146 |         self.map.insert(key, index);
    |                         ^^^ value used here after move
    |
help: consider cloning the value if the performance cost is acceptable
    |
136 |                     key: key.clone(),
    |                        +++++++++++++

warning: unused variable: `old`
   --> src/lib.rs:113:17
    |
113 |             let old = std::mem::replace(&mut self.nodes[index].value, value);
    |                 ^^^ help: if this is intentional, prefix it with an underscore: `_old`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

Some errors have detailed explanations: E0119, E0382.
For more information about an error, try `rustc --explain E0119`.
error: could not compile `lru-cache` (lib test) due to 2 previous errors; 1 warning emitted
error: could not compile `lru-cache` (lib) due to 2 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.