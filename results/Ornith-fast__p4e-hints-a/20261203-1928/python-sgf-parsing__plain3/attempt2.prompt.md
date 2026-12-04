The tests failed:
```
F......................                                                  [100%]
=================================== FAILURES ===================================
__________________ SgfParsingTest.test_all_lowercase_property __________________

self = <sgf_parsing_test.SgfParsingTest testMethod=test_all_lowercase_property>

    def test_all_lowercase_property(self):
        input_string = "(;a[b])"
        with self.assertRaises(ValueError) as err:
            parse(input_string)
        self.assertEqual(type(err.exception), ValueError)
>       self.assertEqual(err.exception.args[0], "property must be in uppercase")
E       AssertionError: 'properties without delimiter' != 'property must be in uppercase'
E       - properties without delimiter
E       + property must be in uppercase

sgf_parsing_test.py:62: AssertionError
=========================== short test summary info ============================
FAILED sgf_parsing_test.py::SgfParsingTest::test_all_lowercase_property - Ass...
1 failed, 22 passed in 0.02s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.