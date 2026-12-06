The tests failed:
```
:896:13

error[E0308]: mismatched types
   --> src/lib.rs:102:40
    |
 16 | impl<K: Ord, V> TreeMap<K, V> {
    |              - expected this type parameter
...
102 |                         std::mem::take(&mut boxed.left)
    |                         -------------- ^^^^^^^^^^^^^^^ expected `&mut Option<V>`, found `&mut Option<Box<Node<K, V>>>`
    |                         |
    |                         arguments to this function are incorrect
    |
    = note: expected mutable reference `&mut Option<V>`
               found mutable reference `&mut Option<Box<Node<K, V>>>`
note: function defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/mem/mod.rs:896:13

error[E0599]: no method named `unwrap` found for mutable reference `&mut Node<K, V>` in the current scope
   --> src/lib.rs:108:50
    |
108 | ...                   cur = l.as_mut().unwrap();
    |                                        ^^^^^^ method not found in `&mut Node<K, V>`

error[E0599]: no method named `clone` found for type parameter `K` in the current scope
   --> src/lib.rs:110:38
    |
 16 | impl<K: Ord, V> TreeMap<K, V> {
    |      - method `clone` not found for this type parameter
...
110 |                             (cur.key.clone(), cur.value.clone())
    |                                      ^^^^^ method not found in `K`
    |
    = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `clone`, perhaps you need to restrict type parameter `K` with it:
    |
 16 | impl<K: Ord + Clone, V> TreeMap<K, V> {
    |             +++++++

error[E0599]: no method named `clone` found for type parameter `V` in the current scope
   --> src/lib.rs:110:57
    |
 16 | impl<K: Ord, V> TreeMap<K, V> {
    |              - method `clone` not found for this type parameter
...
110 |                             (cur.key.clone(), cur.value.clone())
    |                                                         ^^^^^ method not found in `V`
    |
    = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `clone`, perhaps you need to restrict type parameter `V` with it:
    |
 16 | impl<K: Ord, V: Clone> TreeMap<K, V> {
    |               +++++++

error[E0308]: mismatched types
   --> src/lib.rs:126:34
    |
123 |         let mut cur = &self.root;
    |                       ---------- expected due to this value
...
126 |                 Some(l) => cur = l,
    |                                  ^ expected `&Option<Box<Node<K, V>>>`, found `&Box<Node<K, V>>`
    |
    = note: expected reference `&Option<Box<_>>`
               found reference `&Box<_>`

error[E0308]: mismatched types
   --> src/lib.rs:137:34
    |
134 |         let mut cur = &self.root;
    |                       ---------- expected due to this value
...
137 |                 Some(r) => cur = r,
    |                                  ^ expected `&Option<Box<Node<K, V>>>`, found `&Box<Node<K, V>>`
    |
    = note: expected reference `&Option<Box<_>>`
               found reference `&Box<_>`

error[E0277]: the trait bound `K: Ord` is not satisfied
   --> src/lib.rs:212:9
    |
212 |         TreeMap::new()
    |         ^^^^^^^^^^^^^^ the trait `Ord` is not implemented for `K`
    |
note: required by a bound in `TreeMap::<K, V>::new`
   --> src/lib.rs:16:9
    |
 16 | impl<K: Ord, V> TreeMap<K, V> {
    |         ^^^ required by this bound in `TreeMap::<K, V>::new`
 17 |     pub fn new() -> Self {
    |
help: consider restricting type parameter `K` with trait `Ord`
    |
210 | impl<K: std::cmp::Ord, V> Default for TreeMap<K, V> {
    |       +++++++++++++++

Some errors have detailed explanations: E0277, E0308, E0425, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `tree-map` (lib) due to 12 previous errors
error: could not compile `tree-map` (lib test) due to 12 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.