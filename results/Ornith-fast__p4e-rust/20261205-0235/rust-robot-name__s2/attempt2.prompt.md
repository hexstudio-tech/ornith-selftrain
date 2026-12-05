The tests failed:
```
error[E0432]: unresolved import `rand::thread_rng`
 --> src/lib.rs:6:5
  |
6 | use rand::thread_rng;
  |     ^^^^^^----------
  |           |
  |           no `thread_rng` in the root

error[E0599]: no method named `generate_unique_name` found for mutable reference `&mut RobotFactory` in the current scope
  --> src/lib.rs:34:25
   |
34 |         let name = self.generate_unique_name(rng);
   |                         ^^^^^^^^^^^^^^^^^^^^ method not found in `&mut RobotFactory`

error[E0599]: no method named `gen_range` found for mutable reference `&mut R` in the current scope
  --> src/lib.rs:71:30
   |
71 |         .map(|_| (b'A' + rng.gen_range(0u8..26u8)) as char)
   |                              ^^^^^^^^^ method not found in `&mut R`

error[E0599]: no method named `gen_range` found for mutable reference `&mut R` in the current scope
  --> src/lib.rs:74:30
   |
74 |         .map(|_| (b'0' + rng.gen_range(0u8..10u8)) as char)
   |                              ^^^^^^^^^ method not found in `&mut R`

error[E0382]: use of moved value: `name`
  --> src/lib.rs:63:24
   |
60 |             let name = generate_random_name(rng);
   |                 ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
61 |             let mut used = self.used_names.lock().unwrap();
62 |             if used.insert(name) {
   |                            ---- value moved here
63 |                 return name;
   |                        ^^^^ value used here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
62 |             if used.insert(name.clone()) {
   |                                ++++++++

Some errors have detailed explanations: E0382, E0432, E0599.
For more information about an error, try `rustc --explain E0382`.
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