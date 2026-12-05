The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 10 tests
can_extract_column --- FAILED
can_extract_column_from_non_square_matrix_with_no_corresponding_row --- FAILED
can_extract_row --- FAILED
can_extract_row_from_non_square_matrix_with_no_corresponding_column --- FAILED
cannot_extract_column_with_no_corresponding_column_in_matrix --- FAILED
cannot_extract_row_with_no_corresponding_row_in_matrix --- FAILED
extract_column_from_one_number_matrix --- FAILED
extract_column_where_numbers_have_different_widths --- FAILED
extract_row_from_one_number_matrix --- FAILED
extract_row_where_numbers_have_different_widths --- FAILED

failures:

---- can_extract_column stdout ----

thread 'can_extract_column' (3454212) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2 3
4 5 6
7 8 9
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- can_extract_column_from_non_square_matrix_with_no_corresponding_row stdout ----

thread 'can_extract_column_from_non_square_matrix_with_no_corresponding_row' (3454213) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2 3 4
5 6 7 8
9 8 7 6

---- can_extract_row stdout ----

thread 'can_extract_row' (3454214) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2
3 4

---- can_extract_row_from_non_square_matrix_with_no_corresponding_column stdout ----

thread 'can_extract_row_from_non_square_matrix_with_no_corresponding_column' (3454215) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2 3
4 5 6
7 8 9
8 7 6

---- cannot_extract_column_with_no_corresponding_column_in_matrix stdout ----

thread 'cannot_extract_column_with_no_corresponding_column_in_matrix' (3454216) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2 3
4 5 6
7 8 9

---- cannot_extract_row_with_no_corresponding_row_in_matrix stdout ----

thread 'cannot_extract_row_with_no_corresponding_row_in_matrix' (3454217) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2 3
4 5 6
7 8 9

---- extract_column_from_one_number_matrix stdout ----

thread 'extract_column_from_one_number_matrix' (3454218) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1

---- extract_column_where_numbers_have_different_widths stdout ----

thread 'extract_column_where_numbers_have_different_widths' (3454219) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 89 1903 3
18 3 1
9 4 800

---- extract_row_from_one_number_matrix stdout ----

thread 'extract_row_from_one_number_matrix' (3454220) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1

---- extract_row_where_numbers_have_different_widths stdout ----

thread 'extract_row_where_numbers_have_different_widths' (3454221) panicked at src/lib.rs:7:9:
not yet implemented: Create new method to store the 1 2
10 20


failures:
    can_extract_column
    can_extract_column_from_non_square_matrix_with_no_corresponding_row
    can_extract_row
    can_extract_row_from_non_square_matrix_with_no_corresponding_column
    cannot_extract_column_with_no_corresponding_column_in_matrix
    cannot_extract_row_with_no_corresponding_row_in_matrix
    extract_column_from_one_number_matrix
    extract_column_where_numbers_have_different_widths
    extract_row_from_one_number_matrix
    extract_row_where_numbers_have_different_widths

test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test matrix`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.