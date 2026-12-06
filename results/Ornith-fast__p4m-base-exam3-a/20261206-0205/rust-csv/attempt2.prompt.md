The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 8 tests
empty_lines_are_records_with_one_empty_field --- FAILED
. 2/8
field_counts --- FAILED
. 4/8
plain_records --- FAILED
quoted_fields --- FAILED
reading_back_what_was_written --- FAILED
.
failures:

---- empty_lines_are_records_with_one_empty_field stdout ----

thread 'empty_lines_are_records_with_one_empty_field' (77054) panicked at tests/csv.rs:20:34:
called `Result::unwrap()` on an `Err` value: FieldCount { line: 2, expected: 0, found: 1 }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- field_counts stdout ----

thread 'field_counts' (77056) panicked at tests/csv.rs:49:5:
assertion `left == right` failed
  left: Err(FieldCount { line: 1, expected: 1, found: 2 })
 right: Err(FieldCount { line: 2, expected: 2, found: 1 })

---- plain_records stdout ----

thread 'plain_records' (77057) panicked at tests/csv.rs:9:36:
called `Result::unwrap()` on an `Err` value: FieldCount { line: 1, expected: 1, found: 2 }

---- quoted_fields stdout ----

thread 'quoted_fields' (77059) panicked at tests/csv.rs:28:35:
called `Result::unwrap()` on an `Err` value: BadQuote { line: 1 }

---- reading_back_what_was_written stdout ----

thread 'reading_back_what_was_written' (77060) panicked at tests/csv.rs:66:34:
called `Result::unwrap()` on an `Err` value: BadQuote { line: 1 }


failures:
    empty_lines_are_records_with_one_empty_field
    field_counts
    plain_records
    quoted_fields
    reading_back_what_was_written

test result: FAILED. 3 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

warning: variable does not need to be mutable
   --> src/lib.rs:145:9
    |
145 |     let mut extra = String::new();
    |         ----^^^^^
    |         |
    |         help: remove this `mut`
    |
    = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error: test failed, to rerun pass `--test csv`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.