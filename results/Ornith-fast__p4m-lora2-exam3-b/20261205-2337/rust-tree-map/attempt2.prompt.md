The tests failed:
```
std::mem::replace(&mut node.value, value)
    |                                            ^^^^^
    = note:        expected enum `Option<V>`
            found type parameter `V`
help: the return type of this call is `V` due to the type of the argument passed
   --> src/lib.rs:147:9
    |
147 |         std::mem::replace(&mut node.value, value)
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-----^
    |                                            |
    |                                            this argument influences the return type of `replace`
note: function defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/mem/mod.rs:963:13
help: try wrapping the expression in `Some`
    |
147 |         std::mem::replace(&mut node.value, Some(value))
    |                                            +++++     +

error[E0308]: mismatched types
   --> src/lib.rs:172:61
    |
172 |                         let (min_key, min_value) = find_min(&mut right);
    |                                                    -------- ^^^^^^^^^^ expected `&mut Option<Box<Node<_, _>>>`, found `&mut Box<Node<K, V>>`
    |                                                    |
    |                                                    arguments to this function are incorrect
    |
    = note: expected mutable reference `&mut Option<Box<Node<_, _>>>`
               found mutable reference `&mut Box<Node<K, V>>`
note: function defined here
   --> src/lib.rs:188:4
    |
188 | fn find_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> (K, V) {
    |    ^^^^^^^^            ----------------------------------

error[E0308]: mismatched types
   --> src/lib.rs:192:13
    |
192 |         let Node { key, value, .. } = n;
    |             ^^^^^^^^^^^^^^^^^^^^^^^   - this expression has type `Box<Node<K, V>>`
    |             |
    |             expected `Box<Node<K, V>>`, found `Node<_, _>`
    |
    = note: expected struct `Box<Node<K, V>>`
               found struct `Node<_, _>`
help: consider dereferencing to access the inner value using the `Deref` trait
    |
192 |         let Node { key, value, .. } = *n;
    |                                       +

error[E0277]: `K` doesn't implement `Debug`
   --> src/lib.rs:271:37
    |
271 |             write!(f, "{:?}: {:?}", k, v)?;
    |                        ----         ^ `K` cannot be formatted using `{:?}` because it doesn't implement `Debug`
    |                        |
    |                        required by this formatting parameter
    |
    = note: required for `&K` to implement `Debug`
help: consider further restricting type parameter `K` with trait `Debug`
    |
264 | impl<K: Ord + std::fmt::Debug, V: fmt::Debug> fmt::Debug for TreeMap<K, V> {
    |             +++++++++++++++++

error[E0596]: cannot borrow data in a `&` reference as mutable
   --> src/lib.rs:222:20
    |
222 |             node = self.stack.last().unwrap().left.take();
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot borrow as mutable

error[E0596]: cannot borrow `n.right` as mutable, as `n` is not declared as mutable
   --> src/lib.rs:225:24
    |
225 |         self.current = n.right.take();
    |                        ^^^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
224 |         let mut n = self.stack.pop()?;
    |             +++

error[E0596]: cannot borrow `self.root` as mutable, as `self` is not declared as mutable
   --> src/lib.rs:237:22
    |
237 |             current: self.root.take(),
    |                      ^^^^^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
234 |     fn into_iter(mut self) -> Self::IntoIter {
    |                  +++

Some errors have detailed explanations: E0277, E0308, E0596.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `tree-map` (lib) due to 9 previous errors
error: could not compile `tree-map` (lib test) due to 9 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.