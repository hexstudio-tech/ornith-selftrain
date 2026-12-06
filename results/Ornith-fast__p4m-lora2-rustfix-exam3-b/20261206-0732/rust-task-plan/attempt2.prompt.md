The tests failed:
```
error[E0277]: the trait bound `String: Borrow<&String>` is not satisfied
   --> src/lib.rs:116:21
    |
116 |         .filter(|t| remaining[t] == 0)
    |                     ^^^^^^^^^^^^ the trait `Borrow<&String>` is not implemented for `String`
    |
help: the trait `Borrow<&String>` is not implemented for `String`
      but trait `Borrow<str>` is implemented for it
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/str.rs:231:0
    = help: for that trait implementation, expected `str`, found `&String`
    = note: required for `BTreeMap<String, usize>` to implement `Index<&&String>`

error[E0277]: the trait bound `String: Borrow<&String>` is not satisfied
   --> src/lib.rs:143:44
    |
143 |             .filter(|t| !done_set.contains(t))
    |                                   -------- ^ the trait `Borrow<&String>` is not implemented for `String`
    |                                   |
    |                                   required by a bound introduced by this call
    |
note: required by a bound in `BTreeSet::<T, A>::contains`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/collections/btree/set.rs:605:4
help: consider borrowing here
    |
143 |             .filter(|t| !done_set.contains(&t))
    |                                            +

For more information about this error, try `rustc --explain E0277`.
error: could not compile `task-plan` (lib test) due to 2 previous errors
error: could not compile `task-plan` (lib) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.