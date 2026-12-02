Looking at this task, I need to implement an SGF parser that handles the tree structure, property values with escape sequences, and proper error handling.

Let me analyze the key requirements:
- Parse `(...)` groups containing `;node` sequences
- Each node has properties `KEY[VALUE]` where VALUE can repeat
- Handle escape sequences per SGF Text type rules
- Raise specific `ValueError` messages for malformed input

Here's my implementation:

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

    index, node = _parse_group(input_string, 0)

    if index != len(input_string):
        raise ValueError("tree missing")

    return node


def _parse_group(s, index):
    # s[index] must be '('
    if s[index] != '(':
        raise ValueError("tree missing")
    index += 1

    # The group must start with a node ';'
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")

    # Parse the first (root) node of this group
    node, index = _parse_node(s, index)

    # Parse children
    while index < len(s):
        char = s[index]
        if char == ')':
            index += 1
            break
        elif char == ';':
            # Continuation node in the same group
            child, index = _parse_node(s, index)
            node.children.append(child)
        elif char == '(':
            # Separate child group (variation)
            child, index = _parse_group(s, index)
            node.children.append(child)
        else:
            raise ValueError("tree missing")

    return node, index


def _parse_node(s, index):
    # s[index] must be ';'
    if s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1

    properties = {}

    while index < len(s):
        char = s[index]
        if char == ';':
            break
        if char == ')':
            break
        if char == '(':
            break

        key, index = _parse_key(s, index)

        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)

        if not values:
            raise ValueError("properties without delimiter")

        properties[key] = values

    return SgfTree(properties=properties, children=[]), index


def _parse_key(s, index):
    key = []
    while index < len(s) and s[index].isupper():
        key.append(s[index])
        index += 1

    if not key:
        if index < len(s) and s[index].islower():
            raise ValueError("property must be in uppercase")
        raise ValueError("properties without delimiter")

    return ''.join(key), index


def _parse_value(s, index):
    if index >= len(s) or s[index] != '[':
        raise ValueError("properties without delimiter")
    index += 1

    result = []

    while index < len(s) and s[index] != ']':
        char = s[index]

        if char == '\\':
            # Escape character
            index += 1
            if index >= len(s):
                raise ValueError("properties without delimiter")
            nxt = s[index]
            index += 1

            if nxt == '\n':
                # Newline immediately after backslash is removed
                pass
            elif nxt.isspace():
                # Other whitespace after backslash becomes a space
                result.append(' ')
            else:
                # Non-whitespace after backslash is inserted as-is
                result.append(nxt)
        else:
            if char == '\n':
                # Newline not after backslash is preserved
                result.append('\n')
                index += 1
            elif char.isspace():
                # Other whitespace becomes a space
                result.append(' ')
                index += 1
            else:
                result.append(char)
                index += 1

    if index >= len(s) or s[index] != ']':
        raise ValueError("properties without delimiter")
    index += 1

    return ''.join(result), index
```