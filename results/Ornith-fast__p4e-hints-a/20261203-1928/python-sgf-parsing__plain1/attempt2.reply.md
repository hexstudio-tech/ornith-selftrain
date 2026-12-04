Looking at the failures, I can see the core bug: in `_parse_node`, I included `[` in the loop stop set (`';(['`), but `_parse_key` reads until `[`. This causes the loop to either exit prematurely or, worse, continue past the closing `)` (since `)` wasn't in the stop set) and call `_parse_key` at the end of the string.

The fix: the loop should stop only at `;`, `(`, `)` — and handle `[` *inside* the loop as a value continuation.

sgf_parsing.py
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

    # Parse child groups (variations) or sibling nodes.
    # A child can be introduced either by ';' (a new node at this level)
    # or by '(' (a nested tree / variation).
    children = []
    while index < len(s) and s[index] in ';(':
        if s[index] == ';':
            child, index = _parse_node(s, index)
            children.append(child)
        else:  # s[index] == '('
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
    current_key = None
    # Stop only at ';', '(', ')'. A '[' inside the loop starts a value.
    while index < len(s) and s[index] not in ';()':
        if s[index] == '[':
            # Another value for the current key
            if current_key is None:
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key].append(value)
        else:
            # A new property key
            key, index = _parse_key(s, index)
            current_key = key
            if index >= len(s) or s[index] != '[':
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key] = [value]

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