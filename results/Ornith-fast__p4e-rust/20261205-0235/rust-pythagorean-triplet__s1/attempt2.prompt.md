The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
returns_all_matching_triplets --- FAILED
no_matching_triplets_for_1001 --- FAILED
several_matching_triplets --- FAILED
triplets_whose_sum_is_1000 --- FAILED
triplets_whose_sum_is_108 --- FAILED
triplets_whose_sum_is_12 --- FAILED
triplets_for_large_number --- FAILED

failures:

---- returns_all_matching_triplets stdout ----

thread 'returns_all_matching_triplets' (3463213) panicked at src/lib.rs:11:25:
attempt to subtract with overflow

---- no_matching_triplets_for_1001 stdout ----

thread 'no_matching_triplets_for_1001' (3463212) panicked at src/lib.rs:11:25:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- several_matching_triplets stdout ----

thread 'several_matching_triplets' (3463214) panicked at src/lib.rs:11:25:
attempt to subtract with overflow

---- triplets_whose_sum_is_1000 stdout ----

thread 'triplets_whose_sum_is_1000' (3463216) panicked at src/lib.rs:11:25:
attempt to subtract with overflow

---- triplets_whose_sum_is_108 stdout ----

thread 'triplets_whose_sum_is_108' (3463217) panicked at src/lib.rs:11:25:
attempt to subtract with overflow

---- triplets_whose_sum_is_12 stdout ----

thread 'triplets_whose_sum_is_12' (3463218) panicked at src/lib.rs:11:25:
attempt to subtract with overflow

---- triplets_for_large_number stdout ----

thread 'triplets_for_large_number' (3463215) panicked at src/lib.rs:11:25:
attempt to subtract with overflow


failures:
    no_matching_triplets_for_1001
    returns_all_matching_triplets
    several_matching_triplets
    triplets_for_large_number
    triplets_whose_sum_is_1000
    triplets_whose_sum_is_108
    triplets_whose_sum_is_12

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test pythagorean_triplet`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.