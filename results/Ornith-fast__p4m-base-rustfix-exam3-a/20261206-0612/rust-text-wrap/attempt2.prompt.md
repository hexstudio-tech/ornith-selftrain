The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
.. 2/9
greedy_lines --- FAILED
justified_lines --- FAILED
.....
failures:

---- greedy_lines stdout ----

thread 'greedy_lines' (97379) panicked at tests/text_wrap.rs:7:5:
assertion `left == right` failed
  left: ["a b c"]
 right: ["a b", "c"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- justified_lines stdout ----

thread 'justified_lines' (97380) panicked at tests/text_wrap.rs:43:5:
assertion `left == right` failed
  left: ["the   quick", "brown   fox", "jumps  over", "the lazy dog"]
 right: ["the   quick", "brown   fox", "jumps  over", "the    lazy", "dog"]


failures:
    greedy_lines
    justified_lines

test result: FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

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