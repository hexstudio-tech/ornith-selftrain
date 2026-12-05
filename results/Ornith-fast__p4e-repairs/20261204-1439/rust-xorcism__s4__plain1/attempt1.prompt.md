The tests failed:
```
 bound introduced by this call
     |
note: the method call chain might not have had the expected associated types
    --> tests/xorcism.rs:1649:31
     |
1649 |             let input = INPUT.as_bytes();
     |                         ----- ^^^^^^^^^^ `IntoIterator::Item` is `&u8` here
     |                         |
     |                         this expression has type `&str`
note: required by a bound in `xorcism::Xorcism::<'a>::munge`
    --> src/lib.rs:45:28
     |
  10 | impl<'a> Xorcism<'a> {
...
  43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
  44 |     where
  45 |         Data: IntoIterator<Item = u8>,
     |                            ^^^^^^^^^ required by this bound in `Xorcism::<'a>::munge`

error[E0271]: type mismatch resolving `<&[u8] as IntoIterator>::Item == u8`
    --> tests/xorcism.rs:1652:35
     |
1652 |             let result: Vec<u8> = xorcism.munge(input).collect();
     |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u8`, found `&u8`
     |
note: required by a bound in `xorcism::Xorcism::<'a>::munge`
    --> src/lib.rs:45:28
     |
  10 | impl<'a> Xorcism<'a> {
...
  43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
  44 |     where
  45 |         Data: IntoIterator<Item = u8>,
     |                            ^^^^^^^^^ required by this bound in `Xorcism::<'a>::munge`

error[E0271]: type mismatch resolving `<&[u8] as IntoIterator>::Item == u8`
    --> tests/xorcism.rs:1666:45
     |
1666 |             let munge_iter = xorcism1.munge(input);
     |                                       ----- ^^^^^ expected `u8`, found `&u8`
     |                                       |
     |                                       required by a bound introduced by this call
     |
note: the method call chain might not have had the expected associated types
    --> tests/xorcism.rs:1662:31
     |
1662 |             let input = INPUT.as_bytes();
     |                         ----- ^^^^^^^^^^ `IntoIterator::Item` is `&u8` here
     |                         |
     |                         this expression has type `&str`
note: required by a bound in `xorcism::Xorcism::<'a>::munge`
    --> src/lib.rs:45:28
     |
  10 | impl<'a> Xorcism<'a> {
...
  43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
  44 |     where
  45 |         Data: IntoIterator<Item = u8>,
     |                            ^^^^^^^^^ required by this bound in `Xorcism::<'a>::munge`

error[E0271]: type mismatch resolving `<&[u8] as IntoIterator>::Item == u8`
    --> tests/xorcism.rs:1667:35
     |
1667 |             let result: Vec<u8> = xorcism2.munge(munge_iter).collect();
     |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u8`, found `&u8`
     |
note: required by a bound in `xorcism::Xorcism::<'a>::munge`
    --> src/lib.rs:45:28
     |
  10 | impl<'a> Xorcism<'a> {
...
  43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
  44 |     where
  45 |         Data: IntoIterator<Item = u8>,
     |                            ^^^^^^^^^ required by this bound in `Xorcism::<'a>::munge`

error[E0271]: type mismatch resolving `<&[u8] as IntoIterator>::Item == u8`
    --> tests/xorcism.rs:1667:35
     |
1667 |             let result: Vec<u8> = xorcism2.munge(munge_iter).collect();
     |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u8`, found `&u8`
     |
note: required by a bound in `xorcism::Xorcism::<'a>::munge`
    --> src/lib.rs:45:28
     |
  10 | impl<'a> Xorcism<'a> {
...
  43 |     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
  44 |     where
  45 |         Data: IntoIterator<Item = u8>,
     |                            ^^^^^^^^^ required by this bound in `Xorcism::<'a>::munge`

For more information about this error, try `rustc --explain E0271`.
error: could not compile `xorcism` (test "xorcism") due to 92 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.