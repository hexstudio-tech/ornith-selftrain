The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 77 tests
............................................................................ 76/77
statefulness --- FAILED

failures:

---- statefulness stdout ----

thread 'statefulness' (212802) panicked at tests/xorcism.rs:77:5:
assertion `left == right` failed
  left: [170, 84]
 right: [174, 80]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    statefulness

test result: FAILED. 76 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

warning: trait `ToByte` is more private than the item `Xorcism::<'a>::munge`
  --> src/lib.rs:43:5
   |
43 | /     pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
44 | |     where
45 | |         Data: IntoIterator,
46 | |         <Data as IntoIterator>::Item: ToByte,
   | |_____________________________________________^ method `Xorcism::<'a>::munge` is reachable at visibility `pub`
   |
note: but trait `ToByte` is only usable at visibility `pub(crate)`
  --> src/lib.rs:63:1
   |
63 | trait ToByte {
   | ^^^^^^^^^^^^
   = note: `#[warn(private_bounds)]` on by default

error: test failed, to rerun pass `--test xorcism`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.