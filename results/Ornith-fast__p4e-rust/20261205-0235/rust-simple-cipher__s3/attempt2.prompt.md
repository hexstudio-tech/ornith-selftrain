The tests failed:
```
error[E0382]: borrow of moved value: `key`
  --> src/lib.rs:41:18
   |
38 |     let key: String = (0..100)
   |         --- move occurs because `key` has type `String`, which does not implement the `Copy` trait
...
41 |     (key, encode(&key, s).unwrap())
   |      ---         ^^^^ value borrowed here after move
   |      |
   |      value moved here
   |
   = note: borrow occurs due to deref coercion to `str`
help: consider cloning the value if the performance cost is acceptable
   |
41 |     (key.clone(), encode(&key, s).unwrap())
   |         ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `simple_cipher` (lib) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.