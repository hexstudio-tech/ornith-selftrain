The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 10 tests
.... 4/10
camelcase --- FAILED
.....
failures:

---- camelcase stdout ----

thread 'camelcase' (3431258) panicked at tests/acronym.rs:89:5:
assertion `left == right` failed
  left: "HML"
 right: "HTML"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    camelcase

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test acronym`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.