Looking at the failures, I can identify the core issues:

1. **Node separators (`;`)**: A group can contain multiple nodes separated by `;`, not just child groups. My code didn't handle `;` between nodes.
2. **Multiple values per key**: After a value `]`, the next thing can be another `[value]` (same key) or a new key — my loop condition broke on this.
3. **Key parsing started at `[`**: The loop allowed `[` through, then `_parse_key` failed.

Let me rewrite with a cleaner design: `_parse_node` consumes the leading `;` and parses keys (with inner value loops), while `_parse_group` handles `;`-separated nodes and `(` child groups.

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
    index += 1  # consume ';'

    node, index = _parse_node(s, index)

    children = []
    while index < len(s) and s[index] != ')':
        if s[index] == ';':
            index += 1  # consume ';'
            child, index = _parse_node(s, index)
            children.append(child)
        elif s[index] == '(':
            child, index = _parse_group(s, index)
            children.append(child)
        else:
            raise ValueError("properties without delimiter")

    # Now we must be at the closing ')'
    if index >= len(s) or s[index] != ')':
        raise ValueError("tree missing")
    index += 1  # consume ')'

    node.children = children
    return node, index


def _parse_node(s, index):
    properties = {}
    # Each property begins with an uppercase key
    while index < len(s) and s[index].isupper():
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        values = []
        # A key may have multiple values
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        properties[key] = values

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