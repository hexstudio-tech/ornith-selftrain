The tests failed:
```
error: expected identifier, found reserved keyword `gen`
  --> src/lib.rs:62:30
   |
62 |         .map(|_| (b'A' + rng.gen::<u8>() % 26) as char)
   |                              ^^^ expected identifier, found reserved keyword
   |
help: escape `gen` to use it as an identifier
   |
62 |         .map(|_| (b'A' + rng.r#gen::<u8>() % 26) as char)
   |                              ++

error: expected identifier, found reserved keyword `gen`
  --> src/lib.rs:65:30
   |
65 |         .map(|_| (b'0' + rng.gen::<u8>() % 10) as char)
   |                              ^^^ expected identifier, found reserved keyword
   |
help: escape `gen` to use it as an identifier
   |
65 |         .map(|_| (b'0' + rng.r#gen::<u8>() % 10) as char)
   |                              ++

error[E0599]: no method named `r#gen` found for mutable reference `&mut R` in the current scope
  --> src/lib.rs:62:30
   |
62 |         .map(|_| (b'A' + rng.gen::<u8>() % 26) as char)
   |                              ^^^ method not found in `&mut R`

error[E0599]: no method named `r#gen` found for mutable reference `&mut R` in the current scope
  --> src/lib.rs:65:30
   |
65 |         .map(|_| (b'0' + rng.gen::<u8>() % 10) as char)
   |                              ^^^ method not found in `&mut R`

error[E0382]: use of moved value: `name`
  --> src/lib.rs:55:16
   |
49 |         let name = random_name(rng);
   |             ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
...
54 |         set.insert(name);
   |                    ---- value moved here
55 |         return name;
   |                ^^^^ value used here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
54 |         set.insert(name.clone());
   |                        ++++++++

Some errors have detailed explanations: E0382, E0599.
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