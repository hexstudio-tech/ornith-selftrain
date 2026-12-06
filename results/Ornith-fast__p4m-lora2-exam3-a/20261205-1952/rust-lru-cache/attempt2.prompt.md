The tests failed:
```
error[E0782]: expected a type, found a trait
   --> src/lib.rs:210:9
    |
210 |         std::iter::Iterator::from_fn(move || {
    |         ^^^^^^^^^^^^^^^^^^^  ------- not an associated item of trait `Iterator`, so `Iterator` is interpreted as a type
    |
help: you can add the `dyn` keyword if you want a trait object
    |
210 |         <dyn std::iter::Iterator>::from_fn(move || {
    |         ++++                    +

error[E0599]: the method `insert` exists for struct `HashMap<K, usize>`, but its trait bounds were not satisfied
  --> src/lib.rs:83:31
   |
83 |             self.key_to_index.insert(key.clone(), lru_index);
   |                               ^^^^^^
   |
   = note: the following trait bounds were not satisfied:
           `K: Eq`
           `K: Hash`

error[E0599]: the method `remove` exists for struct `HashMap<K, usize>`, but its trait bounds were not satisfied
  --> src/lib.rs:92:27
   |
92 |         self.key_to_index.remove(&removed.key);
   |                           ^^^^^^ method cannot be called on `HashMap<K, usize>` due to unsatisfied trait bounds
   |
   = note: the following trait bounds were not satisfied:
           `K: Eq`
           `K: Hash`

error[E0614]: type `usize` cannot be dereferenced
   --> src/lib.rs:178:21
    |
178 |         let index = *self.key_to_index.remove(key)?;
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can't be dereferenced

error[E0308]: mismatched types
   --> src/lib.rs:181:21
    |
101 | impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    |      - expected this type parameter
...
181 |         if index != last_index {
    |                     ^^^^^^^^^^ expected type parameter `K`, found `usize`
    |
    = note: expected type parameter `K`
                         found type `usize`

error[E0308]: mismatched types
   --> src/lib.rs:194:40
    |
101 | impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    |      - expected this type parameter
...
194 |         let remove_index = if index == last_index {
    |                                        ^^^^^^^^^^ expected type parameter `K`, found `usize`
    |
    = note: expected type parameter `K`
                         found type `usize`
    = note: `usize` implements `PartialEq<{type error}>`
help: consider swapping the equality
    |
194 -         let remove_index = if index == last_index {
194 +         let remove_index = if last_index == index {
    |

Some errors have detailed explanations: E0308, E0599, E0614, E0782.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `lru-cache` (lib test) due to 6 previous errors
error: could not compile `lru-cache` (lib) due to 6 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.