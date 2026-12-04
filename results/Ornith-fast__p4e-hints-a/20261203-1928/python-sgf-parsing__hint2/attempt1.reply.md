Looking at the failures, I can identify the issues:

1. **`_parse_node` loop**: It didn't handle continuation values (when `[` immediately follows a value, it belongs to the same property). Also it didn't stop at `;` (which starts a child node).
2. **`_parse_group`**: It only handled `(` child groups, not `;` child nodes directly.

Let me trace through `(;A[b][c][d])` and `(;A[a;b][foo]B[bar];C[baz])` to confirm my fix.

path/to/file.py
```python
class SgfTree:
    def __init__(self, properties=None, children=None):
        self.properties = properties or {}
        self.children = children or []

    def __eq__(self, other):
        if not isinstance(other, SgfTree):
            return False
        for key, value in self.properties.items():
            if key not in other.properties:
                return False
            if other.properties[key] != value:
                return False
        for key in other.properties.keys():
            if key not in self.properties:
                return False
        if len(self.children) != len(other.children):
            return False
        for child, other_child in zip(self.children, other.children):
            if child != other_child:
                return False
        return True

    def __ne__(self, other):
        return not self == other


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")

    node, index = _parse_group(input_string, 0)

    if index != len(input_string):
        raise ValueError("tree missing")

    return node


def _parse_group(s, index):
    # s[index] must be '('
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('

    # A group must begin with a node (';')
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")

    node, index = _parse_node(s, index)

    # Parse child nodes (following ';') and child groups (variations)
    children = []
    while index < len(s) and (s[index] == ';' or s[index] == '('):
        if s[index] == ';':
            child, index = _parse_node(s, index)
        else:
            child, index = _parse_group(s, index)
        children.append(child)

    # Now we must be at the closing ')'
    if index >= len(s) or s[index] != ')':
        raise ValueError("properties without delimiter")
    index += 1  # consume ')'

    return node, index


def _parse_node(s, index):
    # s[index] must be ';'
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    while index < len(s) and s[index] not in ');(':
        if s[index] == '[':
            # A '[' here means another value for the previous property
            key = list(properties.keys())[-1]
            value, index = _parse_value(s, index)
            properties[key].append(value)
        else:
            key, index = _parse_key(s, index)
            if index >= len(s) or s[index] != '[':
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            if key in properties:
                properties[key].append(value)
            else:
                properties[key] = [value]

    return SgfTree(properties=properties, children=[]), index


def _parse_key(s, index):
    start = index
    while index < len(s) and s[index] != '[':
        index += 1
    if index >= len(s):
        raise ValueError("properties without delimiter")
    key = s[start:index]
    if key == '' or not key.isupper():
        raise ValueError("property must be in uppercase")
    return key, index


def _parse_value(s, index):
    # s[index] must be '['
    if index >= len(s) or s[index] != '[':
        raise ValueError("properties without delimiter")
    index += 1  # consume '['

    result = []
    while index < len(s):
        c = s[index]
        if c == ']':
            index += 1  # consume ']'
            return ''.join(result), index
        elif c == '\\':
            index += 1
            if index >= len(s):
                raise ValueError("properties without delimiter")
            next_c = s[index]
            index += 1
            if next_c == '\n':
                # A newline immediately after a backslash is removed
                pass
            elif next_c.isspace():
                result.append(' ')
            else:
                result.append(next_c)
        elif c == '\n':
            result.append('\n')
            index += 1
        elif c.isspace():
            result.append(' ')
            index += 1
        else:
            result.append(c)
            index += 1

    # No closing ']' found
    raise ValueError("properties without delimiter")
```