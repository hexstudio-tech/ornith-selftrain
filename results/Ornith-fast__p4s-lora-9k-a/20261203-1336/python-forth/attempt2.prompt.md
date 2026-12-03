The tests failed:
```
.............................................F...FFF..                   [100%]
=================================== FAILURES ===================================
_ ForthTest.test_user_defined_words_can_define_word_that_uses_word_with_the_same_name _

self = <forth_test.ForthTest testMethod=test_user_defined_words_can_define_word_that_uses_word_with_the_same_name>

    def test_user_defined_words_can_define_word_that_uses_word_with_the_same_name(self):
>       self.assertEqual(evaluate([": foo 10 ;", ": foo foo 1 + ;", "foo"]), [11])
                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

forth_test.py:227: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
forth.py:155: in evaluate
    _process_tokens(definitions[upper], stack, definitions)
forth.py:110: in _process_tokens
    _process_tokens(definitions[upper], stack, definitions)
forth.py:110: in _process_tokens
    _process_tokens(definitions[upper], stack, definitions)
E   RecursionError: maximum recursion depth exceeded
!!! Recursion detected (same locals & position)
_ ForthTest.test_user_defined_words_can_use_different_words_with_the_same_name _

self = <forth_test.ForthTest testMethod=test_user_defined_words_can_use_different_words_with_the_same_name>

    def test_user_defined_words_can_use_different_words_with_the_same_name(self):
>       self.assertEqual(
            evaluate([": foo 5 ;", ": bar foo ;", ": foo 6 ;", "bar foo"]), [5, 6]
        )
E       AssertionError: Lists differ: [6, 6] != [5, 6]
E       
E       First differing element 0:
E       6
E       5
E       
E       - [6, 6]
E       ?  ^
E       
E       + [5, 6]
E       ?  ^

forth_test.py:222: AssertionError
______ ForthTest.test_user_defined_words_cannot_redefine_negative_numbers ______

self = <forth_test.ForthTest testMethod=test_user_defined_words_cannot_redefine_negative_numbers>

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
FAILED forth_test.py::ForthTest::test_user_defined_words_can_define_word_that_uses_word_with_the_same_name
FAILED forth_test.py::ForthTest::test_user_defined_words_can_use_different_words_with_the_same_name
FAILED forth_test.py::ForthTest::test_user_defined_words_cannot_redefine_negative_numbers
FAILED forth_test.py::ForthTest::test_user_defined_words_cannot_redefine_non_negative_numbers
4 failed, 50 passed in 0.04s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.