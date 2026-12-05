The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 10 tests
....... 7/10
student_not_added_to_other_grade_for_multiple_grades --- FAILED
..
failures:

---- student_not_added_to_other_grade_for_multiple_grades stdout ----

thread 'student_not_added_to_other_grade_for_multiple_grades' (3443739) panicked at tests/grade_school.rs:50:5:
assertion `left == right` failed
  left: ["James", "Paul"]
 right: ["Paul"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    student_not_added_to_other_grade_for_multiple_grades

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test grade_school`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.