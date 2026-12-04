The tests failed:
```
p(input_string, 0)
                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:50: in _parse_group
    node, index = _parse_node(s, index)
                  ^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:89: in _parse_node
    key, index = _parse_key(s, index)
                 ^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

s = '(;A[hello\n\nworld])', index = 18

    def _parse_key(s, index):
        start = index
        while index < len(s) and s[index] != '[':
            index += 1
        if index >= len(s):
>           raise ValueError("properties without delimiter")
E           ValueError: properties without delimiter

sgf_parsing.py:104: ValueError
_ SgfParsingTest.test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces _

self = <sgf_parsing_test.SgfParsingTest testMethod=test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces>

    def test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces(
        self,
    ):
        input_string = "(;A[hello\t\tworld])"
        expected = SgfTree(properties={"A": ["hello  world"]})
>       self.assertEqual(parse(input_string), expected)
                         ^^^^^^^^^^^^^^^^^^^

sgf_parsing_test.py:94: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
sgf_parsing.py:32: in parse
    node, index = _parse_group(input_string, 0)
                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:50: in _parse_group
    node, index = _parse_node(s, index)
                  ^^^^^^^^^^^^^^^^^^^^^
sgf_parsing.py:89: in _parse_node
    key, index = _parse_key(s, index)
                 ^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

s = '(;A[hello\t\tworld])', index = 18

    def _parse_key(s, index):
        start = index
        while index < len(s) and s[index] != '[':
            index += 1
        if index >= len(s):
>           raise ValueError("properties without delimiter")
E           ValueError: properties without delimiter

sgf_parsing.py:104: ValueError
=========================== short test summary info ============================
FAILED sgf_parsing_test.py::SgfParsingTest::test_escaped_backslash_in_property_value_becomes_just_a_backslash
FAILED sgf_parsing_test.py::SgfParsingTest::test_escaped_closing_bracket_within_property_value_becomes_just_a_closing_bracket
FAILED sgf_parsing_test.py::SgfParsingTest::test_escaped_newline_in_property_value_is_converted_to_nothing_at_all
FAILED sgf_parsing_test.py::SgfParsingTest::test_escaped_t_and_n_in_property_value_are_just_letters_not_whitespace
FAILED sgf_parsing_test.py::SgfParsingTest::test_escaped_tab_in_property_value_is_converted_to_space
FAILED sgf_parsing_test.py::SgfParsingTest::test_mixing_various_kinds_of_whitespace_and_escaped_characters_in_property_value
FAILED sgf_parsing_test.py::SgfParsingTest::test_multiple_properties - ValueE...
FAILED sgf_parsing_test.py::SgfParsingTest::test_multiple_property_values - V...
FAILED sgf_parsing_test.py::SgfParsingTest::test_node_without_properties - Va...
FAILED sgf_parsing_test.py::SgfParsingTest::test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_parentheses_in_property_value_don_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_semicolon_in_property_value_doesn_t_need_to_be_escaped
FAILED sgf_parsing_test.py::SgfParsingTest::test_single_node_tree - ValueErro...
FAILED sgf_parsing_test.py::SgfParsingTest::test_two_child_trees - ValueError...
FAILED sgf_parsing_test.py::SgfParsingTest::test_two_nodes - ValueError: prop...
FAILED sgf_parsing_test.py::SgfParsingTest::test_within_property_values_newlines_remain_as_newlines
FAILED sgf_parsing_test.py::SgfParsingTest::test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces
17 failed, 6 passed in 0.09s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.