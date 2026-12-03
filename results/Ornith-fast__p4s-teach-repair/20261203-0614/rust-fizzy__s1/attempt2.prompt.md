The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
f64 --- FAILED
custom --- FAILED
minimal_generic_bounds --- FAILED
nonsequential --- FAILED
u64 --- FAILED
simple --- FAILED
u8 --- FAILED

failures:

---- f64 stdout ----

thread 'f64' (208037) panicked at src/lib.rs:46:5:
not yet implemented

---- custom stdout ----

thread 'custom' (208036) panicked at src/lib.rs:27:9:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- minimal_generic_bounds stdout ----

thread 'minimal_generic_bounds' (208038) panicked at src/lib.rs:46:5:
not yet implemented

---- nonsequential stdout ----

thread 'nonsequential' (208039) panicked at src/lib.rs:46:5:
not yet implemented

---- u64 stdout ----

thread 'u64' (208041) panicked at src/lib.rs:46:5:
not yet implemented

---- simple stdout ----

thread 'simple' (208040) panicked at src/lib.rs:46:5:
not yet implemented

---- u8 stdout ----

thread 'u8' (208042) panicked at src/lib.rs:46:5:
not yet implemented


failures:
    custom
    f64
    minimal_generic_bounds
    nonsequential
    simple
    u64
    u8

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test fizzy`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.