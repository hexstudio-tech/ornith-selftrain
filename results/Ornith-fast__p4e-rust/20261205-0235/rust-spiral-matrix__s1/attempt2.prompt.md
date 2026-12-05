The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 6 tests
empty_spiral --- FAILED
spiral_of_size_2 --- FAILED
spiral_of_size_4 --- FAILED
spiral_of_size_3 --- FAILED
spiral_of_size_5 --- FAILED
trivial_spiral --- FAILED

failures:

---- empty_spiral stdout ----

thread 'empty_spiral' (3480890) panicked at src/lib.rs:2:5:
not yet implemented: Function that returns the spiral matrix of square size 0
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- spiral_of_size_2 stdout ----

thread 'spiral_of_size_2' (3480891) panicked at src/lib.rs:2:5:
not yet implemented: Function that returns the spiral matrix of square size 2

---- spiral_of_size_4 stdout ----

thread 'spiral_of_size_4' (3480893) panicked at src/lib.rs:2:5:
not yet implemented: Function that returns the spiral matrix of square size 4

---- spiral_of_size_3 stdout ----

thread 'spiral_of_size_3' (3480892) panicked at src/lib.rs:2:5:
not yet implemented: Function that returns the spiral matrix of square size 3

---- spiral_of_size_5 stdout ----

thread 'spiral_of_size_5' (3480894) panicked at src/lib.rs:2:5:
not yet implemented: Function that returns the spiral matrix of square size 5

---- trivial_spiral stdout ----

thread 'trivial_spiral' (3480895) panicked at src/lib.rs:2:5:
not yet implemented: Function that returns the spiral matrix of square size 1


failures:
    empty_spiral
    spiral_of_size_2
    spiral_of_size_3
    spiral_of_size_4
    spiral_of_size_5
    trivial_spiral

test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test spiral_matrix`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.