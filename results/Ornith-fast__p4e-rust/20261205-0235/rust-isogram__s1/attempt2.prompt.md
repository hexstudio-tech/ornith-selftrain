The tests failed:
```
s_an_isogram --- FAILED
same_first_and_last_characters --- FAILED
word_with_duplicated_character_and_with_two_hyphens --- FAILED
word_with_duplicated_character_in_mixed_case --- FAILED
word_with_duplicated_character_in_mixed_case_lowercase_first --- FAILED
word_with_one_duplicated_character --- FAILED
word_with_one_duplicated_character_from_the_end_of_the_alphabet --- FAILED

failures:

---- duplicated_character_in_the_middle stdout ----

thread 'duplicated_character_in_the_middle' (3447822) panicked at src/lib.rs:2:5:
not yet implemented: Is accentor an isogram?
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- hypothetical_isogrammic_word_with_hyphen stdout ----

thread 'hypothetical_isogrammic_word_with_hyphen' (3447824) panicked at src/lib.rs:2:5:
not yet implemented: Is thumbscrew-japingly an isogram?

---- empty_string stdout ----

thread 'empty_string' (3447823) panicked at src/lib.rs:2:5:
not yet implemented: Is  an isogram?

---- hypothetical_word_with_duplicated_character_following_hyphen stdout ----

thread 'hypothetical_word_with_duplicated_character_following_hyphen' (3447825) panicked at src/lib.rs:2:5:
not yet implemented: Is thumbscrew-jappingly an isogram?

---- isogram_with_duplicated_hyphen stdout ----

thread 'isogram_with_duplicated_hyphen' (3447826) panicked at src/lib.rs:2:5:
not yet implemented: Is six-year-old an isogram?

---- longest_reported_english_isogram stdout ----

thread 'longest_reported_english_isogram' (3447828) panicked at src/lib.rs:2:5:
not yet implemented: Is subdermatoglyphic an isogram?

---- isogram_with_only_lower_case_characters stdout ----

thread 'isogram_with_only_lower_case_characters' (3447827) panicked at src/lib.rs:2:5:
not yet implemented: Is isogram an isogram?

---- made_up_name_that_is_an_isogram stdout ----

thread 'made_up_name_that_is_an_isogram' (3447829) panicked at src/lib.rs:2:5:
not yet implemented: Is Emily Jung Schwartzkopf an isogram?

---- same_first_and_last_characters stdout ----

thread 'same_first_and_last_characters' (3447830) panicked at src/lib.rs:2:5:
not yet implemented: Is angola an isogram?

---- word_with_duplicated_character_and_with_two_hyphens stdout ----

thread 'word_with_duplicated_character_and_with_two_hyphens' (3447831) panicked at src/lib.rs:2:5:
not yet implemented: Is up-to-date an isogram?

---- word_with_duplicated_character_in_mixed_case stdout ----

thread 'word_with_duplicated_character_in_mixed_case' (3447832) panicked at src/lib.rs:2:5:
not yet implemented: Is Alphabet an isogram?

---- word_with_duplicated_character_in_mixed_case_lowercase_first stdout ----

thread 'word_with_duplicated_character_in_mixed_case_lowercase_first' (3447833) panicked at src/lib.rs:2:5:
not yet implemented: Is alphAbet an isogram?

---- word_with_one_duplicated_character stdout ----

thread 'word_with_one_duplicated_character' (3447834) panicked at src/lib.rs:2:5:
not yet implemented: Is eleven an isogram?

---- word_with_one_duplicated_character_from_the_end_of_the_alphabet stdout ----

thread 'word_with_one_duplicated_character_from_the_end_of_the_alphabet' (3447835) panicked at src/lib.rs:2:5:
not yet implemented: Is zzyzx an isogram?


failures:
    duplicated_character_in_the_middle
    empty_string
    hypothetical_isogrammic_word_with_hyphen
    hypothetical_word_with_duplicated_character_following_hyphen
    isogram_with_duplicated_hyphen
    isogram_with_only_lower_case_characters
    longest_reported_english_isogram
    made_up_name_that_is_an_isogram
    same_first_and_last_characters
    word_with_duplicated_character_and_with_two_hyphens
    word_with_duplicated_character_in_mixed_case
    word_with_duplicated_character_in_mixed_case_lowercase_first
    word_with_one_duplicated_character
    word_with_one_duplicated_character_from_the_end_of_the_alphabet

test result: FAILED. 0 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test isogram`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.