The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 8 tests
empty_plaintext_results_in_an_empty_ciphertext --- FAILED
normalization_results_in_empty_plaintext --- FAILED
lowercase --- FAILED
remove_punctuation --- FAILED
remove_spaces --- FAILED
test_54_character_plaintext_results_in_8_chunks_the_last_two_with_trailing_spaces --- FAILED
test_8_character_plaintext_results_in_3_chunks_the_last_one_with_a_trailing_space --- FAILED
test_9_character_plaintext_results_in_3_chunks_of_3_characters --- FAILED

failures:

---- empty_plaintext_results_in_an_empty_ciphertext stdout ----

thread 'empty_plaintext_results_in_an_empty_ciphertext' (3438897) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "" using a square code
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- normalization_results_in_empty_plaintext stdout ----

thread 'normalization_results_in_empty_plaintext' (3438899) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "... --- ..." using a square code

---- lowercase stdout ----

thread 'lowercase' (3438898) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "A" using a square code

---- remove_punctuation stdout ----

thread 'remove_punctuation' (3438900) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "@1,%!" using a square code

---- remove_spaces stdout ----

thread 'remove_spaces' (3438901) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "  b " using a square code

---- test_54_character_plaintext_results_in_8_chunks_the_last_two_with_trailing_spaces stdout ----

thread 'test_54_character_plaintext_results_in_8_chunks_the_last_two_with_trailing_spaces' (3438902) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "If man was meant to stay on the ground, god would have given us roots." using a square code

---- test_8_character_plaintext_results_in_3_chunks_the_last_one_with_a_trailing_space stdout ----

thread 'test_8_character_plaintext_results_in_3_chunks_the_last_one_with_a_trailing_space' (3438903) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "Chill out." using a square code

---- test_9_character_plaintext_results_in_3_chunks_of_3_characters stdout ----

thread 'test_9_character_plaintext_results_in_3_chunks_of_3_characters' (3438904) panicked at src/lib.rs:2:5:
not yet implemented: Encrypt "This is fun!" using a square code


failures:
    empty_plaintext_results_in_an_empty_ciphertext
    lowercase
    normalization_results_in_empty_plaintext
    remove_punctuation
    remove_spaces
    test_54_character_plaintext_results_in_8_chunks_the_last_two_with_trailing_spaces
    test_8_character_plaintext_results_in_3_chunks_the_last_one_with_a_trailing_space
    test_9_character_plaintext_results_in_3_chunks_of_3_characters

test result: FAILED. 0 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test crypto_square`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.