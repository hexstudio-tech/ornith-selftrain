The tests failed:
```
error: lifetimes cannot use keyword names
  --> src/lib.rs:69:21
   |
69 |             inner: &'mut R,
   |                     ^^^^

error: lifetimes cannot use keyword names
  --> src/lib.rs:70:26
   |
70 |         ) -> impl Read + 'mut
   |                          ^^^^

error: lifetimes cannot use keyword names
  --> src/lib.rs:72:17
   |
72 |             'a: 'mut,
   |                 ^^^^

error: lifetimes cannot use keyword names
  --> src/lib.rs:85:21
   |
85 |             inner: &'mut W,
   |                     ^^^^

error: lifetimes cannot use keyword names
  --> src/lib.rs:86:27
   |
86 |         ) -> impl Write + 'mut
   |                           ^^^^

error: lifetimes cannot use keyword names
  --> src/lib.rs:88:17
   |
88 |             'a: 'mut,
   |                 ^^^^

error[E0271]: expected `{closure@lib.rs:49:41}` to return `u8`, but it returns `<Data as IntoIterator>::Item`
  --> src/lib.rs:49:45
   |
43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
   |                                                  ------------------------ closure used here
...
49 |             return data.into_iter().map(|b| b);
   |                                         --- ^ expected `u8`, found associated type
   |                                         |
   |                                         this closure
   |
   = note:         expected type `u8`
           found associated type `<Data as IntoIterator>::Item`
   = note: required for `Map<<Data as IntoIterator>::IntoIter, {closure@src/lib.rs:49:41: 49:44}>` to implement `Iterator`
help: consider constraining the associated type `<Data as IntoIterator>::Item` to `u8`
   |
45 |         Data: IntoIterator<Item = u8>,
   |                           +++++++++++

error[E0369]: no implementation for `<Data as IntoIterator>::Item ^ u8`
  --> src/lib.rs:54:18
   |
54 |             byte ^ key[(start + i) % key.len()]
   |             ---- ^ ---------------------------- u8
   |             |
   |             <Data as IntoIterator>::Item
   |
help: consider further restricting the associated type
   |
45 |         Data: IntoIterator, <Data as IntoIterator>::Item: BitXor<u8>
   |                             ++++++++++++++++++++++++++++++++++++++++

Some errors have detailed explanations: E0271, E0369.
For more information about an error, try `rustc --explain E0271`.
error: could not compile `xorcism` (lib) due to 8 previous errors
error: could not compile `xorcism` (lib test) due to 8 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.