The tests failed:
```
h (n.left.take(), n.right.take()) {
161 | |                         (None, None) => (None, Some(n.value)),
    | |                                         --------------------- this is found to be of type `(Option<Box<Node<K, V>>>, Option<V>)`
162 | |                         (None, Some(right)) => (Some(right), Some(n.value)),
    | |                                                ---------------------------- this is found to be of type `(Option<Box<Node<K, V>>>, Option<V>)`
163 | |                         (Some(left), None) => (Some(left), Some(n.value)),
    | |                                               --------------------------- this is found to be of type `(Option<Box<Node<K, V>>>, Option<V>)`
...   |
173 | |                             (Some(new_node), Some(old))
    | |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `(Option<Box<Node<K, V>>>, Option<V>)`, found `(Option<Node<K, V>>, Option<V>)`
174 | |                         }
175 | |                     }
    | |_____________________- `match` arms have incompatible types
    |
    = note: expected tuple `(Option<Box<Node<_, _>>>, Option<_>)`
               found tuple `(Option<Node<_, _>>, Option<_>)`

error[E0599]: the method `iter` exists for reference `&'a TreeMap<K, V>`, but its trait bounds were not satisfied
   --> src/lib.rs:216:14
    |
216 |         self.iter()
    |              ^^^^ method cannot be called on `&'a TreeMap<K, V>` due to unsatisfied trait bounds
    |
note: trait bound `K: Ord` was not satisfied
   --> src/lib.rs:15:9
    |
 15 | impl<K: Ord, V> TreeMap<K, V> {
    |         ^^^     -------------
    |         |
    |         unsatisfied trait bound introduced here

error[E0599]: the method `iter` exists for reference `&TreeMap<K, V>`, but its trait bounds were not satisfied
   --> src/lib.rs:270:28
    |
270 |         for (k, v) in self.iter() {
    |                            ^^^^ method cannot be called on `&TreeMap<K, V>` due to unsatisfied trait bounds
    |
note: trait bound `K: Ord` was not satisfied
   --> src/lib.rs:15:9
    |
 15 | impl<K: Ord, V> TreeMap<K, V> {
    |         ^^^     -------------
    |         |
    |         unsatisfied trait bound introduced here

error[E0382]: borrow of moved value: `node`
   --> src/lib.rs:230:19
    |
228 |         while let Some(mut node) = cur {
    |                        -------- move occurs because `node` has type `Box<Node<K, V>>`, which does not implement the `Copy` trait
229 |             iter.stack.push(node);
    |                             ---- value moved here
230 |             cur = node.left.take();
    |                   ^^^^^^^^^ value borrowed here after move
    |
note: if `Node<K, V>` implemented `Clone`, you could clone the value
   --> src/lib.rs:3:1
    |
  3 | struct Node<K, V> {
    | ^^^^^^^^^^^^^^^^^ consider implementing `Clone` for this type
...
229 |             iter.stack.push(node);
    |                             ---- you could clone this value

error[E0382]: borrow of moved value: `n`
   --> src/lib.rs:243:19
    |
241 |         while let Some(mut n) = cur {
    |                        ----- move occurs because `n` has type `Box<Node<K, V>>`, which does not implement the `Copy` trait
242 |             self.stack.push(n);
    |                             - value moved here
243 |             cur = n.left.take();
    |                   ^^^^^^ value borrowed here after move
    |
note: if `Node<K, V>` implemented `Clone`, you could clone the value
   --> src/lib.rs:3:1
    |
  3 | struct Node<K, V> {
    | ^^^^^^^^^^^^^^^^^ consider implementing `Clone` for this type
...
242 |             self.stack.push(n);
    |                             - you could clone this value

Some errors have detailed explanations: E0308, E0382, E0599.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `tree-map` (lib test) due to 9 previous errors
error: could not compile `tree-map` (lib) due to 9 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.