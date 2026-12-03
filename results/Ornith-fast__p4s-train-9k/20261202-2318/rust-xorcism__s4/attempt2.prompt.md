The tests failed:
```
warning: unused imports: `Read`, `Write`, and `self`
 --> src/lib.rs:1:15
  |
1 | use std::io::{self, Read, Write};
  |               ^^^^  ^^^^  ^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0599]: no method named `clone` found for type parameter `Data` in the current scope
  --> src/lib.rs:49:37
   |
43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
   |                  ---- method `clone` not found for this type parameter
...
49 |         self.pos = (self.pos + data.clone().count()) % key_len;
   |                                     ^^^^^ method not found in `Data`
   |
   = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `clone`, perhaps you need to restrict type parameter `Data` with it:
   |
45 |         Data: IntoIterator<Item = u8> + Clone,
   |                                       +++++++

error[E0621]: explicit lifetime required in the type of `key`
  --> src/lib.rs:18:9
   |
18 | /         Xorcism {
19 | |             key: key.as_ref(),
20 | |             pos: 0,
21 | |         }
   | |_________^ lifetime `'a` required
   |
help: add explicit lifetime `'a` to the type of `key`
   |
14 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
   |                           ++

Some errors have detailed explanations: E0599, E0621.
For more information about an error, try `rustc --explain E0599`.
error: could not compile `xorcism` (lib) due to 2 previous errors; 1 warning emitted
error: could not compile `xorcism` (lib test) due to 2 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.