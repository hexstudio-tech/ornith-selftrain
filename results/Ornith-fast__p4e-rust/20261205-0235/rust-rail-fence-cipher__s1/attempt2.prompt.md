The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
decode_with_five_rails --- FAILED
decode_with_three_rails --- FAILED
decode_with_six_rails --- FAILED
encode_wide_characters --- FAILED
encode_with_ending_in_the_middle --- FAILED
encode_with_three_rails --- FAILED
encode_with_two_rails --- FAILED

failures:

---- decode_with_five_rails stdout ----

thread 'decode_with_five_rails' (3465945) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 5 rails
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- decode_with_three_rails stdout ----

thread 'decode_with_three_rails' (3465947) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 3 rails

---- decode_with_six_rails stdout ----

thread 'decode_with_six_rails' (3465946) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 6 rails

---- encode_wide_characters stdout ----

thread 'encode_wide_characters' (3465948) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 3 rails

---- encode_with_ending_in_the_middle stdout ----

thread 'encode_with_ending_in_the_middle' (3465949) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 4 rails

---- encode_with_three_rails stdout ----

thread 'encode_with_three_rails' (3465950) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 3 rails

---- encode_with_two_rails stdout ----

thread 'encode_with_two_rails' (3465951) panicked at src/lib.rs:5:9:
not yet implemented: Construct a new fence with 2 rails


failures:
    decode_with_five_rails
    decode_with_six_rails
    decode_with_three_rails
    encode_wide_characters
    encode_with_ending_in_the_middle
    encode_with_three_rails
    encode_with_two_rails

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test rail_fence_cipher`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.