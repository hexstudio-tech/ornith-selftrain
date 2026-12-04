The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 44 tests
......................... 25/44
gt_varying_positive_precisions --- FAILED
gt_varying_negative_precisions --- FAILED
................ 43/44
unequal_number_of_decimal_places --- FAILED

failures:

---- gt_varying_positive_precisions stdout ----

thread 'gt_varying_positive_precisions' (344273) panicked at tests/decimal.rs:161:5:
assertion failed: decimal("1.1") > decimal("1.01")

---- gt_varying_negative_precisions stdout ----

thread 'gt_varying_negative_precisions' (344272) panicked at tests/decimal.rs:181:5:
assertion failed: decimal("-1.01") > decimal("-1.1")
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- unequal_number_of_decimal_places stdout ----

thread 'unequal_number_of_decimal_places' (344290) panicked at tests/decimal.rs:115:5:
assertion failed: decimal("3.14") > decimal("3.131")


failures:
    gt_varying_negative_precisions
    gt_varying_positive_precisions
    unequal_number_of_decimal_places

test result: FAILED. 41 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test decimal`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.