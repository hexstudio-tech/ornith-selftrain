The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 13 tests
.... 4/13
find_the_largest_palindrome_from_single_digit_factors --- FAILED
find_the_largest_palindrome_from_double_digit_factors --- FAILED
find_the_smallest_palindrome_from_single_digit_factors --- FAILED
find_the_smallest_palindrome_from_double_digit_factors --- FAILED
find_the_largest_palindrome_from_triple_digit_factors --- FAILED
find_the_smallest_palindrome_from_triple_digit_factors --- FAILED
smallest_product_does_not_use_the_smallest_factor --- FAILED
find_the_largest_palindrome_from_four_digit_factors --- FAILED
find_the_smallest_palindrome_from_four_digit_factors --- FAILED

failures:

---- find_the_largest_palindrome_from_single_digit_factors stdout ----

thread 'find_the_largest_palindrome_from_single_digit_factors' (3456767) panicked at tests/palindrome_products.rs:18:5:
assertion failed: output.is_some()
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- find_the_largest_palindrome_from_double_digit_factors stdout ----

thread 'find_the_largest_palindrome_from_double_digit_factors' (3456765) panicked at tests/palindrome_products.rs:40:5:
assertion failed: output.is_some()

---- find_the_smallest_palindrome_from_single_digit_factors stdout ----

thread 'find_the_smallest_palindrome_from_single_digit_factors' (3456771) panicked at tests/palindrome_products.rs:7:5:
assertion failed: output.is_some()

---- find_the_smallest_palindrome_from_double_digit_factors stdout ----

thread 'find_the_smallest_palindrome_from_double_digit_factors' (3456769) panicked at tests/palindrome_products.rs:29:5:
assertion failed: output.is_some()

---- find_the_largest_palindrome_from_triple_digit_factors stdout ----

thread 'find_the_largest_palindrome_from_triple_digit_factors' (3456768) panicked at tests/palindrome_products.rs:62:5:
assertion failed: output.is_some()

---- find_the_smallest_palindrome_from_triple_digit_factors stdout ----

thread 'find_the_smallest_palindrome_from_triple_digit_factors' (3456772) panicked at tests/palindrome_products.rs:51:5:
assertion failed: output.is_some()

---- smallest_product_does_not_use_the_smallest_factor stdout ----

thread 'smallest_product_does_not_use_the_smallest_factor' (3456773) panicked at tests/palindrome_products.rs:123:5:
assertion failed: output.is_some()

---- find_the_largest_palindrome_from_four_digit_factors stdout ----

thread 'find_the_largest_palindrome_from_four_digit_factors' (3456766) panicked at tests/palindrome_products.rs:84:5:
assertion failed: output.is_some()

---- find_the_smallest_palindrome_from_four_digit_factors stdout ----

thread 'find_the_smallest_palindrome_from_four_digit_factors' (3456770) panicked at tests/palindrome_products.rs:73:5:
assertion failed: output.is_some()


failures:
    find_the_largest_palindrome_from_double_digit_factors
    find_the_largest_palindrome_from_four_digit_factors
    find_the_largest_palindrome_from_single_digit_factors
    find_the_largest_palindrome_from_triple_digit_factors
    find_the_smallest_palindrome_from_double_digit_factors
    find_the_smallest_palindrome_from_four_digit_factors
    find_the_smallest_palindrome_from_single_digit_factors
    find_the_smallest_palindrome_from_triple_digit_factors
    smallest_product_does_not_use_the_smallest_factor

test result: FAILED. 4 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s

error: test failed, to rerun pass `--test palindrome_products`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.