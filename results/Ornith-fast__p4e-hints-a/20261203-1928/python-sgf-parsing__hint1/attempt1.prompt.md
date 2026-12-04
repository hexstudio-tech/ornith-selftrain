The tests failed:
```
key(s, index)
                 ^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

s = '(;A[x(y)z][foo]B[bar];C[baz])', index = 10

    def _parse_key(s, index):
        start = index
        while index < len(s) and s[index] != '[':
            index += 1
        if index >= len(s):
            raise ValueError("properties without delimiter")
        key = s[start:index]
        if key == '' or not key.isupper():
>           raise ValueError("property must be in uppercase")
E           ValueError: property must be in uppercase

sgf_parsing.py:94: ValueError
__ SgfParsingTest.test_semicolon_in_property_value_doesn_t_need_to_be_escaped __

self = <sgf_parsing_test.SgfParsingTest testMethod=test_semicolon_in_property_value_doesn_t_need_to_be_escaped>

    def test_semicolon_in_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[a;b][foo]B[bar];C[baz])"
        expected = SgfTree(
            properties={"A": ["a;b", "foo"], "B": ["bar"]},
            children=[SgfTree({"C": ["baz"]})],
        )
>       self.assertEqual(parse(input_string), expected)
                         ^^^^^^^^^^^^^^^^^^^

sgf_parsing_test.py:127: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
sgf_parsing.py:32: in parse
    node, index = _parse_group(input_string, 0)
                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:50: in _parse_group
    node, index = _parse_node(s, index)
                  ^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:74: in _parse_node
    key, index = _parse_key(s, index)
                 ^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

s = '(;A[a;b][foo]B[bar];C[baz])', index = 8

    def _parse_key(s, index):
        start = index
        while index < len(s) and s[index] != '[':
            index += 1
        if index >= len(s):
            raise ValueError("properties without delimiter")
        key = s[start:index]
        if key == '' or not key.isupper():
>           raise ValueError("property must be in uppercase")
E           ValueError: property must be in uppercase

sgf_parsing.py:94: ValueError
_____________________ SgfParsingTest.test_two_child_trees ______________________

self = <sgf_parsing_test.SgfParsingTest testMethod=test_two_child_trees>

    def test_two_child_trees(self):
        input_string = "(;A[B](;B[C])(;C[D]))"
        expected = SgfTree(
            properties={"A": ["B"]},
            children=[SgfTree({"B": ["C"]}), SgfTree({"C": ["D"]})],
        )
>       self.assertEqual(parse(input_string), expected)
E       AssertionError: <sgf_parsing.SgfTree object at 0x7faaf6ea7e30> != <sgf_parsing.SgfTree object at 0x7faaf6ea7e90>

sgf_parsing_test.py:82: AssertionError
________________________ SgfParsingTest.test_two_nodes _________________________

self = <sgf_parsing_test.SgfParsingTest testMethod=test_two_nodes>

    def test_two_nodes(self):
        input_string = "(;A[B];B[C])"
        expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
>       self.assertEqual(parse(input_string), expected)
E       AssertionError: <sgf_parsing.SgfTree object at 0x7faaf6ea6870> != <sgf_parsing.SgfTree object at 0x7faaf6ea7890>

sgf_parsing_test.py:74: AssertionError
=========================== short test summary info ============================
FAILED sgf_parsing_test.py::SgfParsingTest::test_multiple_property_values - V...
FAILED sgf_parsing_test.py::SgfParsingTest::test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_parentheses_in_property_value_don_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_semicolon_in_property_value_doesn_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_two_child_trees - AssertionE...
FAILED sgf_parsing_test.py::SgfParsingTest::test_two_nodes - AssertionError: ...
6 failed, 17 passed in 0.04s

```
A reviewer read your last answer and left these notes:
- sgf_parsing.py, lines 73-81: follow this loop on `(;A[b][c][d])`.
- sgf_parsing.py, lines 52-56: what happens when a node is followed directly by another `;` node?

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.