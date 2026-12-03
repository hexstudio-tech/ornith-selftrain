The tests failed:
```
warning: unused imports: `Read`, `Write`, and `self`
 --> src/lib.rs:2:15
  |
2 | use std::io::{self, Read, Write};
  |               ^^^^  ^^^^  ^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0369]: no implementation for `<Data as IntoIterator>::Item ^ u8`
  --> src/lib.rs:64:18
   |
64 |             byte ^ key_byte
   |             ---- ^ -------- u8
   |             |
   |             <Data as IntoIterator>::Item
   |
help: consider further restricting the associated type
   |
52 |         Data::Item: Copy, <Data as IntoIterator>::Item: BitXor<u8>
   |                           ++++++++++++++++++++++++++++++++++++++++

error[E0271]: expected `{closure@lib.rs:58:30}` to return `u8`, but it returns `<Data as IntoIterator>::Item`
  --> src/lib.rs:64:13
   |
49 |       pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
   |                                                    ------------------------ closure used here
...
58 |           data.into_iter().map(move |byte| {
   |           -                    ----------- this closure
   |  _________|
   | |
59 | |             if len == 0 {
60 | |                 return byte;
...  |
64 | |             byte ^ key_byte
   | |             ^^^^^^^^^^^^^^^ expected `u8`, found associated type
65 | |         })
   | |__________- return type was inferred to be `Map<<Data as IntoIterator>::IntoIter, {closure@src/lib.rs:58:30: 58:41}>` here
   |
   = note:         expected type `u8`
           found associated type `<Data as IntoIterator>::Item`
   = note: required for `Map<<Data as IntoIterator>::IntoIter, {closure@src/lib.rs:58:30: 58:41}>` to implement `Iterator`
help: consider constraining the associated type `<Data as IntoIterator>::Item` to `u8`
   |
51 |         Data: IntoIterator<Item = u8>,
   |                           +++++++++++

error[E0621]: explicit lifetime required in the type of `key`
  --> src/lib.rs:21:9
   |
21 | /         Xorcism {
22 | |             key: key.as_ref(),
23 | |             position: Cell::new(0),
24 | |         }
   | |_________^ lifetime `'a` required
   |
help: add explicit lifetime `'a` to the type of `key`
   |
17 |     pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
   |                           ++

Some errors have detailed explanations: E0271, E0369, E0621.
For more information about an error, try `rustc --explain E0271`.
error: could not compile `xorcism` (lib) due to 3 previous errors; 1 warning emitted
error: could not compile `xorcism` (lib test) due to 3 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.