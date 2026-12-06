The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
...... 6/9
justified_lines --- FAILED
..
failures:

---- justified_lines stdout ----

thread 'justified_lines' (105076) panicked at tests/text_wrap.rs:50:5:
assertion `left == right` failed
  left: ["aa b c", "d e"]
 right: ["aa  b c", "d e"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    justified_lines

test result: FAILED. 8 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test text_wrap`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.