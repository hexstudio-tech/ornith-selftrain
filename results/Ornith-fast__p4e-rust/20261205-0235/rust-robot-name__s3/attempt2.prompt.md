The tests failed:
```
error[E0599]: no method named `gen_range` found for mutable reference `&mut R` in the current scope
  --> src/lib.rs:21:22
   |
21 |         .map(|_| rng.gen_range(b'A'..=b'Z') as char)
   |                      ^^^^^^^^^ method not found in `&mut R`

error[E0599]: no method named `gen_range` found for mutable reference `&mut R` in the current scope
  --> src/lib.rs:24:22
   |
24 |         .map(|_| rng.gen_range(b'0'..=b'9') as char)
   |                      ^^^^^^^^^ method not found in `&mut R`

error[E0596]: cannot borrow data in an `Arc` as mutable
  --> src/lib.rs:47:32
   |
47 |         let name = unique_name(&mut self.used_names, rng);
   |                                ^^^^^^^^^^^^^^^^^^^^ cannot borrow as mutable
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<HashSet<String>>`

error[E0596]: cannot borrow data in an `Arc` as mutable
  --> src/lib.rs:63:9
   |
63 |         self.used_names.remove(&old);
   |         ^^^^^^^^^^^^^^^ cannot borrow as mutable
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<HashSet<String>>`

error[E0596]: cannot borrow data in an `Arc` as mutable
  --> src/lib.rs:68:36
   |
68 |             if candidate != old && self.used_names.insert(candidate.clone()) {
   |                                    ^^^^^^^^^^^^^^^ cannot borrow as mutable
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<HashSet<String>>`

Some errors have detailed explanations: E0596, E0599.
For more information about an error, try `rustc --explain E0596`.
error: could not compile `robot_name` (lib) due to 5 previous errors
error: could not compile `robot_name` (lib test) due to 5 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.