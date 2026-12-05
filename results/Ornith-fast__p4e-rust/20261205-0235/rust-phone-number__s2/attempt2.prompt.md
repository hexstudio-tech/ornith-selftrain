The tests failed:
```
rc/lib.rs:2:5:
not yet implemented: Given the number entered by user '1 (223) 056-7890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_if_exchange_code_starts_with_1 stdout ----

thread 'invalid_if_exchange_code_starts_with_1' (3461279) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '(223) 156-7890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_if_exchange_code_starts_with_1_on_valid_11_digit_number stdout ----

thread 'invalid_if_exchange_code_starts_with_1_on_valid_11_digit_number' (3461280) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '1 (223) 156-7890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_when_11_digits_does_not_start_with_a_1 stdout ----

thread 'invalid_when_11_digits_does_not_start_with_a_1' (3461281) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '22234567890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_when_9_digits stdout ----

thread 'invalid_when_9_digits' (3461282) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '123456789', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_when_more_than_11_digits stdout ----

thread 'invalid_when_more_than_11_digits' (3461283) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '321234567890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_with_letters stdout ----

thread 'invalid_with_letters' (3461284) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '523-abc-7890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- invalid_with_punctuations stdout ----

thread 'invalid_with_punctuations' (3461285) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '523-@:!-7890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- valid_when_11_digits_and_starting_with_1 stdout ----

thread 'valid_when_11_digits_and_starting_with_1' (3461286) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '12234567890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.

---- valid_when_11_digits_and_starting_with_1_even_with_punctuation stdout ----

thread 'valid_when_11_digits_and_starting_with_1_even_with_punctuation' (3461287) panicked at src/lib.rs:2:5:
not yet implemented: Given the number entered by user '+1 (223) 456-7890', convert it into SMS-friendly format. If the entered number is not a valid NANP number, return None.


failures:
    cleans_numbers_with_dots
    cleans_numbers_with_multiple_spaces
    cleans_the_number
    invalid_if_area_code_starts_with_0
    invalid_if_area_code_starts_with_0_on_valid_11_digit_number
    invalid_if_area_code_starts_with_1
    invalid_if_area_code_starts_with_1_on_valid_11_digit_number
    invalid_if_exchange_code_starts_with_0
    invalid_if_exchange_code_starts_with_0_on_valid_11_digit_number
    invalid_if_exchange_code_starts_with_1
    invalid_if_exchange_code_starts_with_1_on_valid_11_digit_number
    invalid_when_11_digits_does_not_start_with_a_1
    invalid_when_9_digits
    invalid_when_more_than_11_digits
    invalid_with_letters
    invalid_with_punctuations
    valid_when_11_digits_and_starting_with_1
    valid_when_11_digits_and_starting_with_1_even_with_punctuation

test result: FAILED. 0 passed; 18 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test phone_number`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.