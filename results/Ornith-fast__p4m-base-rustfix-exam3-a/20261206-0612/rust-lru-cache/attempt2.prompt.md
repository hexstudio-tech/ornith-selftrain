The tests failed:
```
error[E0422]: cannot find struct, variant or union type `Iterate` in module `std::iter`
   --> src/lib.rs:181:20
    |
181 |         std::iter::Iterate {
    |                    ^^^^^^^ not found in `std::iter`

error[E0367]: `Drop` impl requires `K: Eq` but the struct it is implemented for does not
   --> src/lib.rs:205:9
    |
205 | impl<K: Eq + Hash + Clone, V> Drop for LruCache<K, V> {
    |         ^^
    |
note: the implementor must specify the same requirement
   --> src/lib.rs:41:1
    |
 41 | pub struct LruCache<K, V> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^

error[E0367]: `Drop` impl requires `K: Hash` but the struct it is implemented for does not
   --> src/lib.rs:205:14
    |
205 | impl<K: Eq + Hash + Clone, V> Drop for LruCache<K, V> {
    |              ^^^^
    |
note: the implementor must specify the same requirement
   --> src/lib.rs:41:1
    |
 41 | pub struct LruCache<K, V> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^

error[E0367]: `Drop` impl requires `K: Clone` but the struct it is implemented for does not
   --> src/lib.rs:205:21
    |
205 | impl<K: Eq + Hash + Clone, V> Drop for LruCache<K, V> {
    |                     ^^^^^
    |
note: the implementor must specify the same requirement
   --> src/lib.rs:41:1
    |
 41 | pub struct LruCache<K, V> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^

error[E0599]: no method named `as_ptr` found for struct `Box<Node<K, V>>` in the current scope
   --> src/lib.rs:169:26
    |
169 |                     node.as_ptr() as *mut u8,
    |                          ^^^^^^ this is an associated function, not a method
    |
    = note: found the following associated functions; to be used as methods, functions must have a `self` parameter
    = note: the candidate is defined in an impl for the type `Box<T, A>`
help: use associated function syntax instead
    |
169 -                     node.as_ptr() as *mut u8,
169 +                     Box::<Node<K, V>>::as_ptr(&node) as *mut u8,
    |

error[E0133]: dereference of raw pointer is unsafe and requires unsafe function or block
   --> src/lib.rs:113:23
    |
113 |             let lru = (*self.tail).prev.unwrap();
    |                       ^^^^^^^^^^^^ dereference of raw pointer
    |
    = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior

Some errors have detailed explanations: E0133, E0367, E0422, E0599.
For more information about an error, try `rustc --explain E0133`.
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