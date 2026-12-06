The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 10 tests
characters_that_are_not_tokens --- FAILED
....... 8/10
syntax_before_evaluation --- FAILED
syntax_errors --- FAILED

failures:

---- characters_that_are_not_tokens stdout ----

thread 'characters_that_are_not_tokens' (89282) panicked at tests/expr_eval.rs:52:5:
assertion `left == right` failed
  left: Ok(3)
 right: Err(UnexpectedChar(1))
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- syntax_before_evaluation stdout ----

thread 'syntax_before_evaluation' (89290) panicked at tests/expr_eval.rs:76:5:
assertion `left == right` failed
  left: Err(UnexpectedToken(4))
 right: Err(UnexpectedEnd)

---- syntax_errors stdout ----

thread 'syntax_errors' (89291) panicked at tests/expr_eval.rs:62:5:
assertion `left == right` failed
  left: Err(UnexpectedToken(2))
 right: Err(UnexpectedEnd)


failures:
    characters_that_are_not_tokens
    syntax_before_evaluation
    syntax_errors

test result: FAILED. 7 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test expr_eval`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.