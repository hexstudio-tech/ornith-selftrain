The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
no_matching_triplets_for_1001 --- FAILED
returns_all_matching_triplets --- FAILED
triplets_for_large_number --- FAILED
several_matching_triplets --- FAILED
triplets_whose_sum_is_1000 --- FAILED
triplets_whose_sum_is_108 --- FAILED
triplets_whose_sum_is_12 --- FAILED

failures:

---- no_matching_triplets_for_1001 stdout ----

thread 'no_matching_triplets_for_1001' (3464053) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 1001, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- returns_all_matching_triplets stdout ----

thread 'returns_all_matching_triplets' (3464054) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 90, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c

---- triplets_for_large_number stdout ----

thread 'triplets_for_large_number' (3464056) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 30000, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c

---- several_matching_triplets stdout ----

thread 'several_matching_triplets' (3464055) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 840, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c

---- triplets_whose_sum_is_1000 stdout ----

thread 'triplets_whose_sum_is_1000' (3464057) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 1000, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c

---- triplets_whose_sum_is_108 stdout ----

thread 'triplets_whose_sum_is_108' (3464058) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 108, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c

---- triplets_whose_sum_is_12 stdout ----

thread 'triplets_whose_sum_is_12' (3464059) panicked at src/lib.rs:4:5:
not yet implemented: Given the sum 12, return all possible Pythagorean triplets, which produce the said sum, or an empty HashSet if there are no such triplets. Note that you are expected to return triplets in [a, b, c] order, where a < b < c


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