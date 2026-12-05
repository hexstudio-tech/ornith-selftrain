The tests failed:
```
warning: unused imports: `Read` and `Write`
 --> src/lib.rs:1:15
  |
1 | use std::io::{Read, Write};
  |               ^^^^  ^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0369]: no implementation for `<Data as IntoIterator>::Item ^ u8`
  --> src/lib.rs:62:31
   |
62 |             let result = byte ^ key[*pos % len];
   |                          ---- ^ --------------- u8
   |                          |
   |                          <Data as IntoIterator>::Item
   |
help: consider further restricting the associated type
   |
56 |         Data: IntoIterator, <Data as IntoIterator>::Item: BitXor<u8>
   |                             ++++++++++++++++++++++++++++++++++++++++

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

Some errors have detailed explanations: E0369, E0621.
For more information about an error, try `rustc --explain E0369`.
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