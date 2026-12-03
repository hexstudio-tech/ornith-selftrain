The tests failed:
```
with no nodes

sgf_parsing.py:49: ValueError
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
sgf_parsing.py:122: in parse
    return _Parser(input_string).parse()
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:41: in parse
    node = self._parse_node()
           ^^^^^^^^^^^^^^^^^^
sgf_parsing.py:57: in _parse_node
    children.append(self._parse_node())
                    ^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <sgf_parsing._Parser object at 0x7f181d665910>

    def _parse_node(self):
        if self.i >= self.n or self.s[self.i] != ";":
>           raise ValueError("tree with no nodes")
E           ValueError: tree with no nodes

sgf_parsing.py:49: ValueError
________________________ SgfParsingTest.test_two_nodes _________________________

self = <sgf_parsing_test.SgfParsingTest testMethod=test_two_nodes>

    def test_two_nodes(self):
        input_string = "(;A[B];B[C])"
        expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
>       self.assertEqual(parse(input_string), expected)
                         ^^^^^^^^^^^^^^^^^^^

sgf_parsing_test.py:74: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
sgf_parsing.py:122: in parse
    return _Parser(input_string).parse()
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:41: in parse
    node = self._parse_node()
           ^^^^^^^^^^^^^^^^^^
sgf_parsing.py:57: in _parse_node
    children.append(self._parse_node())
                    ^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

self = <sgf_parsing._Parser object at 0x7f181d45d770>

    def _parse_node(self):
        if self.i >= self.n or self.s[self.i] != ";":
>           raise ValueError("tree with no nodes")
E           ValueError: tree with no nodes

sgf_parsing.py:49: ValueError
_ SgfParsingTest.test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces _

self = <sgf_parsing_test.SgfParsingTest testMethod=test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces>

    def test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces(
        self,
    ):
        input_string = "(;A[hello\t\tworld])"
        expected = SgfTree(properties={"A": ["hello  world"]})
>       self.assertEqual(parse(input_string), expected)
E       AssertionError: <sgf_parsing.SgfTree object at 0x7f181d486ff0> != <sgf_parsing.SgfTree object at 0x7f181d486a50>

sgf_parsing_test.py:94: AssertionError
=========================== short test summary info ============================
FAILED sgf_parsing_test.py::SgfParsingTest::test_mixing_various_kinds_of_whitespace_and_escaped_characters_in_property_value
FAILED sgf_parsing_test.py::SgfParsingTest::test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_parentheses_in_property_value_don_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_semicolon_in_property_value_doesn_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_two_nodes - ValueError: tree...
FAILED sgf_parsing_test.py::SgfParsingTest::test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces
6 failed, 17 passed in 0.04s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.