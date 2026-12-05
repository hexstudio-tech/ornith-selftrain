The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 10 tests
all_caps_word --- FAILED
apostrophes --- FAILED
basic --- FAILED
consecutive_delimiters --- FAILED
camelcase --- FAILED
lowercase_words --- FAILED
punctuation --- FAILED
punctuation_without_whitespace --- FAILED
underscore_emphasis --- FAILED
very_long_abbreviation --- FAILED

failures:

---- all_caps_word stdout ----

thread 'all_caps_word' (3430772) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'GNU Image Manipulation Program', return its acronym
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- apostrophes stdout ----

thread 'apostrophes' (3430773) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'Halley's Comet', return its acronym

---- basic stdout ----

thread 'basic' (3430774) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'Portable Network Graphics', return its acronym

---- consecutive_delimiters stdout ----

thread 'consecutive_delimiters' (3430776) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'Something - I made up from thin air', return its acronym

---- camelcase stdout ----

thread 'camelcase' (3430775) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'HyperText Markup Language', return its acronym

---- lowercase_words stdout ----

thread 'lowercase_words' (3430777) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'Ruby on Rails', return its acronym

---- punctuation stdout ----

thread 'punctuation' (3430778) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'First In, First Out', return its acronym

---- punctuation_without_whitespace stdout ----

thread 'punctuation_without_whitespace' (3430779) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'Complementary metal-oxide semiconductor', return its acronym

---- underscore_emphasis stdout ----

thread 'underscore_emphasis' (3430780) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'The Road _Not_ Taken', return its acronym

---- very_long_abbreviation stdout ----

thread 'very_long_abbreviation' (3430781) panicked at src/lib.rs:2:5:
not yet implemented: Given the phrase 'Rolling On The Floor Laughing So Hard That My Dogs Came Over And Licked Me', return its acronym


failures:
    all_caps_word
    apostrophes
    basic
    camelcase
    consecutive_delimiters
    lowercase_words
    punctuation
    punctuation_without_whitespace
    underscore_emphasis
    very_long_abbreviation

test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test acronym`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.