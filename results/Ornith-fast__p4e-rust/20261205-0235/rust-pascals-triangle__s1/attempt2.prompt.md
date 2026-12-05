The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 8 tests
five_rows --- FAILED
four_rows --- FAILED
single_row --- FAILED
ten_rows --- FAILED
six_rows --- FAILED
three_rows --- FAILED
two_rows --- FAILED
zero_rows --- FAILED

failures:

---- five_rows stdout ----

thread 'five_rows' (3458310) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 5 rows
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- four_rows stdout ----

thread 'four_rows' (3458311) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 4 rows

---- single_row stdout ----

thread 'single_row' (3458312) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 1 rows

---- ten_rows stdout ----

thread 'ten_rows' (3458314) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 10 rows

---- six_rows stdout ----

thread 'six_rows' (3458313) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 6 rows

---- three_rows stdout ----

thread 'three_rows' (3458315) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 3 rows

---- two_rows stdout ----

thread 'two_rows' (3458316) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 2 rows

---- zero_rows stdout ----

thread 'zero_rows' (3458317) panicked at src/lib.rs:5:9:
not yet implemented: create Pascal's triangle with 0 rows


failures:
    five_rows
    four_rows
    single_row
    six_rows
    ten_rows
    three_rows
    two_rows
    zero_rows

test result: FAILED. 0 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test pascals_triangle`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.