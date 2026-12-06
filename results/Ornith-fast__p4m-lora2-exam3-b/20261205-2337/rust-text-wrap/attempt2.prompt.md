The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 9 tests
any_whitespace_between_words --- FAILED
characters_not_bytes --- FAILED
greedy_lines --- FAILED
justified_lines --- FAILED
justify_keeps_last_lines_and_single_words --- FAILED
long_words_are_cut --- FAILED
. 7/9
paragraphs --- FAILED
.
failures:

---- any_whitespace_between_words stdout ----

thread 'any_whitespace_between_words' (70347) panicked at tests/text_wrap.rs:13:5:
assertion `left == right` failed
  left: ["space", "here"]
 right: ["lots of", "space", "here"]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- characters_not_bytes stdout ----

thread 'characters_not_bytes' (70348) panicked at tests/text_wrap.rs:27:5:
assertion `left == right` failed
  left: ["à"]
 right: ["ééé èè", "à"]

---- greedy_lines stdout ----

thread 'greedy_lines' (70349) panicked at tests/text_wrap.rs:5:5:
assertion `left == right` failed
  left: ["quick", "dog"]
 right: ["the quick", "brown fox", "jumps over", "the lazy", "dog"]

---- justified_lines stdout ----

thread 'justified_lines' (70350) panicked at tests/text_wrap.rs:43:5:
assertion `left == right` failed
  left: ["dog"]
 right: ["the   quick", "brown   fox", "jumps  over", "the    lazy", "dog"]

---- justify_keeps_last_lines_and_single_words stdout ----

thread 'justify_keeps_last_lines_and_single_words' (70351) panicked at tests/text_wrap.rs:55:5:
assertion `left == right` failed
  left: ["three", "", "five"]
 right: ["one   two", "three", "", "four five"]

---- long_words_are_cut stdout ----

thread 'long_words_are_cut' (70352) panicked at tests/text_wrap.rs:36:5:
assertion `left == right` failed
  left: ["ab", "abcd", "d"]
 right: ["ab", "abcd", "ef c", "d"]

---- paragraphs stdout ----

thread 'paragraphs' (70353) panicked at tests/text_wrap.rs:20:5:
assertion `left == right` failed
  left: ["two", "", "three"]
 right: ["one two", "", "three"]


failures:
    any_whitespace_between_words
    characters_not_bytes
    greedy_lines
    justified_lines
    justify_keeps_last_lines_and_single_words
    long_words_are_cut
    paragraphs

test result: FAILED. 2 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test text_wrap`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.