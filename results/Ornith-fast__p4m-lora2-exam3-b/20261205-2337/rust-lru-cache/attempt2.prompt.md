The tests failed:
```
error[E0308]: `if` and `else` have incompatible types
   --> src/lib.rs:121:13
    |
 19 |   impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    |        - expected this type parameter
...
117 |           let idx = if self.map.len() >= self.capacity {
    |  ___________________-
118 | |             let evicted = self.pop_lru().unwrap();
119 | |             evicted.key // reuse the freed arena slot
    | |             ----------- expected because of this
120 | |         } else {
121 | |             self.nodes.len()
    | |             ^^^^^^^^^^^^^^^^ expected type parameter `K`, found `usize`
122 | |         };
    | |_________- `if` and `else` have incompatible types
    |
    = note: expected type parameter `K`
                         found type `usize`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `lru-cache` (lib) due to 1 previous error
error: could not compile `lru-cache` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.