The tests failed:
```
_user_defined_words_cannot_redefine_negative_numbers>

    def test_user_defined_words_cannot_redefine_negative_numbers(self):
>       with self.assertRaises(ValueError) as err:
             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       AssertionError: ValueError not raised

forth_test.py:236: AssertionError
____ ForthTest.test_user_defined_words_cannot_redefine_non_negative_numbers ____

self = <forth_test.ForthTest testMethod=test_user_defined_words_cannot_redefine_non_negative_numbers>

    def test_user_defined_words_cannot_redefine_non_negative_numbers(self):
>       with self.assertRaises(ValueError) as err:
             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       AssertionError: ValueError not raised

forth_test.py:230: AssertionError
=========================== short test summary info ============================
FAILED forth_test.py::ForthTest::test_addition_can_add_two_numbers - Assertio...
FAILED forth_test.py::ForthTest::test_addition_errors_if_there_is_only_one_value_on_the_stack
FAILED forth_test.py::ForthTest::test_addition_more_than_two_values_on_the_stack
FAILED forth_test.py::ForthTest::test_case_insensitivity_definitions_are_case_insensitive
FAILED forth_test.py::ForthTest::test_case_insensitivity_drop_is_case_insensitive
FAILED forth_test.py::ForthTest::test_case_insensitivity_over_is_case_insensitive
FAILED forth_test.py::ForthTest::test_case_insensitivity_swap_is_case_insensitive
FAILED forth_test.py::ForthTest::test_combined_arithmetic_addition_and_multiplication
FAILED forth_test.py::ForthTest::test_combined_arithmetic_addition_and_subtraction
FAILED forth_test.py::ForthTest::test_combined_arithmetic_multiplication_and_addition
FAILED forth_test.py::ForthTest::test_combined_arithmetic_multiplication_and_division
FAILED forth_test.py::ForthTest::test_division_can_divide_two_numbers - Asser...
FAILED forth_test.py::ForthTest::test_division_errors_if_there_is_only_one_value_on_the_stack
FAILED forth_test.py::ForthTest::test_division_more_than_two_values_on_the_stack
FAILED forth_test.py::ForthTest::test_division_performs_integer_division - As...
FAILED forth_test.py::ForthTest::test_drop_removes_the_top_value_on_the_stack_if_it_is_not_the_only_one
FAILED forth_test.py::ForthTest::test_drop_removes_the_top_value_on_the_stack_if_it_is_the_only_one
FAILED forth_test.py::ForthTest::test_multiplication_can_multiply_two_numbers
FAILED forth_test.py::ForthTest::test_multiplication_errors_if_there_is_only_one_value_on_the_stack
FAILED forth_test.py::ForthTest::test_multiplication_more_than_two_values_on_the_stack
FAILED forth_test.py::ForthTest::test_over_copies_the_second_element_if_there_are_more_than_two
FAILED forth_test.py::ForthTest::test_over_copies_the_second_element_if_there_are_only_two
FAILED forth_test.py::ForthTest::test_over_errors_if_there_is_only_one_value_on_the_stack
FAILED forth_test.py::ForthTest::test_subtraction_can_subtract_two_numbers - ...
FAILED forth_test.py::ForthTest::test_subtraction_errors_if_there_is_only_one_value_on_the_stack
FAILED forth_test.py::ForthTest::test_subtraction_more_than_two_values_on_the_stack
FAILED forth_test.py::ForthTest::test_swap_errors_if_there_is_only_one_value_on_the_stack
FAILED forth_test.py::ForthTest::test_swap_swaps_the_top_two_values_on_the_stack_if_they_are_not_the_only_ones
FAILED forth_test.py::ForthTest::test_swap_swaps_the_top_two_values_on_the_stack_if_they_are_the_only_ones
FAILED forth_test.py::ForthTest::test_user_defined_words_can_define_word_that_uses_word_with_the_same_name
FAILED forth_test.py::ForthTest::test_user_defined_words_can_override_built_in_operators
FAILED forth_test.py::ForthTest::test_user_defined_words_can_override_built_in_words
FAILED forth_test.py::ForthTest::test_user_defined_words_can_use_different_words_with_the_same_name
FAILED forth_test.py::ForthTest::test_user_defined_words_cannot_redefine_negative_numbers
FAILED forth_test.py::ForthTest::test_user_defined_words_cannot_redefine_non_negative_numbers
35 failed, 19 passed in 0.11s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.