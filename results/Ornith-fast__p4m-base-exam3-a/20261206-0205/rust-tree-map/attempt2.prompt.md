The tests failed:
```
error[E0308]: mismatched types
   --> src/lib.rs:192:25
    |
192 |             stack: vec![&self.root],
    |                         ^^^^^^^^^^ expected `&Node<_, _>`, found `&Option<Box<Node<K, V>>>`
    |
    = note: expected reference `&Node<_, _>`
               found reference `&Option<Box<Node<K, V>>>`

error[E0308]: mismatched types
   --> src/lib.rs:143:39
    |
143 | ...                   left: left,
    |                             ^^^^ expected `Option<Box<Node<K, V>>>`, found `Box<Node<K, V>>`
    |
    = note: expected enum `Option<Box<_>>`
             found struct `Box<_>`
help: try wrapping the expression in `Some`
    |
143 |                                 left: Some(left),
    |                                       +++++    +

error[E0277]: the trait bound `K: Default` is not satisfied
   --> src/lib.rs:158:42
    |
158 |                 let key = std::mem::take(&mut node.key);
    |                           -------------- ^^^^^^^^^^^^^ the trait `Default` is not implemented for `K`
    |                           |
    |                           required by a bound introduced by this call
    |
note: required by a bound in `std::mem::take`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/mem/mod.rs:896:0
help: consider further restricting type parameter `K` with trait `Default`
    |
 15 | impl<K: Ord + std::default::Default, V> TreeMap<K, V> {
    |             +++++++++++++++++++++++

error[E0277]: the trait bound `V: Default` is not satisfied
   --> src/lib.rs:159:44
    |
159 |                 let value = std::mem::take(&mut node.value);
    |                             -------------- ^^^^^^^^^^^^^^^ the trait `Default` is not implemented for `V`
    |                             |
    |                             required by a bound introduced by this call
    |
note: required by a bound in `std::mem::take`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/mem/mod.rs:896:0
help: consider restricting type parameter `V` with trait `Default`
    |
 15 | impl<K: Ord, V: std::default::Default> TreeMap<K, V> {
    |               +++++++++++++++++++++++

error[E0308]: mismatched types
   --> src/lib.rs:253:47
    |
253 |                 Some(left) => self.stack.push(left.clone()),
    |                                          ---- ^^^^^^^^^^^^ expected `Option<Box<Node<K, V>>>`, found `&Box<Node<K, V>>`
    |                                          |
    |                                          arguments to this method are incorrect
    |
    = note:   expected enum `Option<Box<_>>`
            found reference `&Box<_>`
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:962:11

Some errors have detailed explanations: E0277, E0308.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `tree-map` (lib) due to 5 previous errors
error: could not compile `tree-map` (lib test) due to 5 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.