The tests failed:
```
ry_to_single_decimal --- FAILED
decimal_to_binary --- FAILED
input_base_is_one --- FAILED
empty_list --- FAILED
hexadecimal_to_trinary --- FAILED
input_base_is_zero --- FAILED
invalid_positive_digit --- FAILED
leading_zeros --- FAILED
multiple_zeros --- FAILED
output_base_is_one --- FAILED
output_base_is_zero --- FAILED
single_bit_one_to_decimal --- FAILED
single_decimal_to_binary --- FAILED
single_zero --- FAILED
test_15_bit_integer --- FAILED
trinary_to_hexadecimal --- FAILED

failures:

---- binary_to_multiple_decimal stdout ----

thread 'binary_to_multiple_decimal' (3433094) panicked at src/lib.rs:39:5:
not yet implemented: Convert [1, 0, 1, 0, 1, 0] from base 2 to base 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- binary_to_single_decimal stdout ----

thread 'binary_to_single_decimal' (3433095) panicked at src/lib.rs:39:5:
not yet implemented: Convert [1, 0, 1] from base 2 to base 10

---- decimal_to_binary stdout ----

thread 'decimal_to_binary' (3433096) panicked at src/lib.rs:39:5:
not yet implemented: Convert [4, 2] from base 10 to base 2

---- input_base_is_one stdout ----

thread 'input_base_is_one' (3433099) panicked at src/lib.rs:39:5:
not yet implemented: Convert [0] from base 1 to base 10

---- empty_list stdout ----

thread 'empty_list' (3433097) panicked at src/lib.rs:39:5:
not yet implemented: Convert [] from base 2 to base 10

---- hexadecimal_to_trinary stdout ----

thread 'hexadecimal_to_trinary' (3433098) panicked at src/lib.rs:39:5:
not yet implemented: Convert [2, 10] from base 16 to base 3

---- input_base_is_zero stdout ----

thread 'input_base_is_zero' (3433100) panicked at src/lib.rs:39:5:
not yet implemented: Convert [] from base 0 to base 10

---- invalid_positive_digit stdout ----

thread 'invalid_positive_digit' (3433101) panicked at src/lib.rs:39:5:
not yet implemented: Convert [1, 2, 1, 0, 1, 0] from base 2 to base 10

---- leading_zeros stdout ----

thread 'leading_zeros' (3433102) panicked at src/lib.rs:39:5:
not yet implemented: Convert [0, 6, 0] from base 7 to base 10

---- multiple_zeros stdout ----

thread 'multiple_zeros' (3433103) panicked at src/lib.rs:39:5:
not yet implemented: Convert [0, 0, 0] from base 10 to base 2

---- output_base_is_one stdout ----

thread 'output_base_is_one' (3433104) panicked at src/lib.rs:39:5:
not yet implemented: Convert [1, 0, 1, 0, 1, 0] from base 2 to base 1

---- output_base_is_zero stdout ----

thread 'output_base_is_zero' (3433105) panicked at src/lib.rs:39:5:
not yet implemented: Convert [7] from base 10 to base 0

---- single_bit_one_to_decimal stdout ----

thread 'single_bit_one_to_decimal' (3433106) panicked at src/lib.rs:39:5:
not yet implemented: Convert [1] from base 2 to base 10

---- single_decimal_to_binary stdout ----

thread 'single_decimal_to_binary' (3433107) panicked at src/lib.rs:39:5:
not yet implemented: Convert [5] from base 10 to base 2

---- single_zero stdout ----

thread 'single_zero' (3433108) panicked at src/lib.rs:39:5:
not yet implemented: Convert [0] from base 10 to base 2

---- test_15_bit_integer stdout ----

thread 'test_15_bit_integer' (3433109) panicked at src/lib.rs:39:5:
not yet implemented: Convert [3, 46, 60] from base 97 to base 73

---- trinary_to_hexadecimal stdout ----

thread 'trinary_to_hexadecimal' (3433110) panicked at src/lib.rs:39:5:
not yet implemented: Convert [1, 1, 2, 0] from base 3 to base 16


failures:
    binary_to_multiple_decimal
    binary_to_single_decimal
    decimal_to_binary
    empty_list
    hexadecimal_to_trinary
    input_base_is_one
    input_base_is_zero
    invalid_positive_digit
    leading_zeros
    multiple_zeros
    output_base_is_one
    output_base_is_zero
    single_bit_one_to_decimal
    single_decimal_to_binary
    single_zero
    test_15_bit_integer
    trinary_to_hexadecimal

test result: FAILED. 0 passed; 17 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test all_your_base`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.