The tests failed:
```
xed.value;
    |                                 ^^^^^^^^^^^ move occurs because `boxed.value` has type `V`, which does not implement the `Copy` trait
    |
help: if `V` implemented `Clone`, you could clone the value
   --> src/lib.rs:155:23
    |
155 | fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    |                       ^ consider constraining this type parameter with `Clone`
...
171 |                     let value = boxed.value;
    |                                 ----------- you could clone this value
help: consider borrowing here
    |
171 |                     let value = &boxed.value;
    |                                 +

error[E0507]: cannot move out of `boxed.value` which is behind a mutable reference
   --> src/lib.rs:176:42
    |
176 |                     let original_value = boxed.value;
    |                                          ^^^^^^^^^^^ move occurs because `boxed.value` has type `V`, which does not implement the `Copy` trait
    |
help: if `V` implemented `Clone`, you could clone the value
   --> src/lib.rs:155:23
    |
155 | fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    |                       ^ consider constraining this type parameter with `Clone`
...
176 |                     let original_value = boxed.value;
    |                                          ----------- you could clone this value
help: consider borrowing here
    |
176 |                     let original_value = &boxed.value;
    |                                          +

warning: unused variable: `key`
   --> src/lib.rs:164:25
    |
164 |                     let key = boxed.key;
    |                         ^^^ help: if this is intentional, prefix it with an underscore: `_key`
    |
    = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `key`
   --> src/lib.rs:170:25
    |
170 |                     let key = boxed.key;
    |                         ^^^ help: if this is intentional, prefix it with an underscore: `_key`

error[E0507]: cannot move out of `boxed.key` which is behind a mutable reference
   --> src/lib.rs:192:27
    |
192 |                 let key = boxed.key;
    |                           ^^^^^^^^^ move occurs because `boxed.key` has type `K`, which does not implement the `Copy` trait
    |
help: if `K` implemented `Clone`, you could clone the value
   --> src/lib.rs:186:15
    |
186 | fn remove_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
    |               ^ consider constraining this type parameter with `Clone`
...
192 |                 let key = boxed.key;
    |                           --------- you could clone this value
help: consider borrowing here
    |
192 |                 let key = &boxed.key;
    |                           +

error[E0507]: cannot move out of `boxed.value` which is behind a mutable reference
   --> src/lib.rs:193:29
    |
193 |                 let value = boxed.value;
    |                             ^^^^^^^^^^^ move occurs because `boxed.value` has type `V`, which does not implement the `Copy` trait
    |
help: if `V` implemented `Clone`, you could clone the value
   --> src/lib.rs:186:23
    |
186 | fn remove_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
    |                       ^ consider constraining this type parameter with `Clone`
...
193 |                 let value = boxed.value;
    |                             ----------- you could clone this value
help: consider borrowing here
    |
193 |                 let value = &boxed.value;
    |                             +

Some errors have detailed explanations: E0277, E0308, E0425, E0507, E0782.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `tree-map` (lib) due to 20 previous errors; 3 warnings emitted
error: could not compile `tree-map` (lib test) due to 20 previous errors; 3 warnings emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.