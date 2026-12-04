The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 44 tests
........ 8/44
add_id --- FAILED
......... 18/44
eq_vary_sig_digits --- FAILED
.............. 33/44
negatives --- FAILED
..........
failures:

---- add_id stdout ----

thread 'add_id' (25572) panicked at tests/decimal.rs:79:5:
assertion `left == right` failed
  left: Decimal { sign: 0, mag: [0, 1], scale: 1 }
 right: Decimal { sign: 1, mag: [0, 1], scale: 1 }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- eq_vary_sig_digits stdout ----

thread 'eq_vary_sig_digits' (25584) panicked at tests/decimal.rs:132:5:
assertion failed: decimal("0") == decimal("0000000000000.0000000000000000000000")

---- negatives stdout ----

thread 'negatives' (25597) panicked at tests/decimal.rs:189:5:
assertion `left == right` failed
  left: Decimal { sign: 0, mag: [1], scale: 0 }
 right: Decimal { sign: -1, mag: [1], scale: 0 }


failures:
    add_id
    eq_vary_sig_digits
    negatives

test result: FAILED. 41 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test decimal`

```
A reviewer read your last answer and left these notes:
- src/lib.rs, line 186: which sign does the result have when the first number is zero and the second is not?
- src/lib.rs, lines 249-255: follow this code by hand while it compares `0` with `0.00`. Are the two lists of digits the same length?

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.