The tests failed:
```
     + illegal operation

forth_test.py:239: AssertionError
____ ForthTest.test_user_defined_words_cannot_redefine_non_negative_numbers ____

self = <forth_test.ForthTest testMethod=test_user_defined_words_cannot_redefine_non_negative_numbers>

    def test_user_defined_words_cannot_redefine_non_negative_numbers(self):
        with self.assertRaises(ValueError) as err:
            evaluate([": 1 2 ;"])
        self.assertEqual(type(err.exception), ValueError)
>       self.assertEqual(str(err.exception.args[0]), "illegal operation")
E       AssertionError: '1 cannot be redefined' != 'illegal operation'
E       - 1 cannot be redefined
E       + illegal operation

forth_test.py:233: AssertionError
_________ ForthTest.test_user_defined_words_execute_in_the_right_order _________

self = <forth_test.ForthTest testMethod=test_user_defined_words_execute_in_the_right_order>

    def test_user_defined_words_execute_in_the_right_order(self):
>       self.assertEqual(evaluate([": countup 1 2 3 ;", "countup"]), [1, 2, 3])
                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

forth_test.py:208: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

input_data = [': countup 1 2 3 ;', 'countup']

    def evaluate(input_data):
        stack = []
        definitions = {}
        in_definition = False
        def_word = None
        def_tokens = []
    
        for line in input_data:
            tokens = line.split()
            i = 0
            while i < len(tokens):
                token = tokens[i]
                upper = token.upper()
    
                if in_definition:
                    if token == ';':
                        if _is_number(def_word):
                            raise ValueError("{} cannot be redefined".format(def_word))
                        definitions[def_word] = _resolve_body(def_tokens, definitions)
                        in_definition = False
                        def_word = None
                        def_tokens = []
                        i += 1
                    else:
                        def_tokens.append(token)
                        i += 1
                else:
                    if upper == ':':
                        if i + 1 >= len(tokens):
                            raise ValueError("undefined operation")
                        def_word = tokens[i + 1]
                        def_tokens = []
                        in_definition = True
                        i += 2
                    elif _is_number(token):
                        stack.append(int(token))
                        i += 1
                    elif upper in definitions:
                        _execute(definitions[upper], stack)
                        i += 1
                    elif upper in BUILTINS:
                        BUILTINS[upper](stack)
                        i += 1
                    else:
>                       raise ValueError("undefined operation")
E                       ValueError: undefined operation

forth.py:155: ValueError
=========================== short test summary info ============================
FAILED forth_test.py::ForthTest::test_case_insensitivity_user_defined_words_are_case_insensitive
FAILED forth_test.py::ForthTest::test_user_defined_words_can_consist_of_built_in_words
FAILED forth_test.py::ForthTest::test_user_defined_words_can_define_word_that_uses_word_with_the_same_name
FAILED forth_test.py::ForthTest::test_user_defined_words_can_override_built_in_words
FAILED forth_test.py::ForthTest::test_user_defined_words_can_override_other_user_defined_words
FAILED forth_test.py::ForthTest::test_user_defined_words_can_use_different_words_with_the_same_name
FAILED forth_test.py::ForthTest::test_user_defined_words_cannot_redefine_negative_numbers
FAILED forth_test.py::ForthTest::test_user_defined_words_cannot_redefine_non_negative_numbers
FAILED forth_test.py::ForthTest::test_user_defined_words_execute_in_the_right_order
9 failed, 45 passed in 0.06s

```
A reviewer read your last answer and left these notes:
- forth.py, line 141: words are case-insensitive. Compare how the name is stored here with how it is looked up later.
- forth.py, line 128: compare this message with the one the failed test expects.

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.