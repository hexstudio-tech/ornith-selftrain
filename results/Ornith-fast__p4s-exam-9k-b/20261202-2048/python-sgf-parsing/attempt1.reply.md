Looking at this task, I need to implement an SGF parser that handles the tree structure, properties, multiple values, and escape sequences, while raising appropriate `ValueError` exceptions.

Let me trace through the format:
- Trees wrapped in `(...)`
- Nodes separated by `;`
- Properties are `KEY[value]` pairs (uppercase keys)
- Multiple values per property: `KEY[v1][v2]`
- Escape rules for `\` and whitespace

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
    if input_string[0] != '(' or input_string[-1] != ')':
        raise ValueError("tree missing")

    tree, pos = _parse_tree(input_string, 0)
    if pos != len(input_string):
        raise ValueError("tree missing")
    return tree


def _parse_tree(s, pos):
    # s[pos] == '('
    pos += 1  # skip '('
    if pos >= len(s) or s[pos] != ';':
        if pos < len(s) and s[pos] == ')':
            raise ValueError("tree with no nodes")
        raise ValueError("tree missing")

    node, pos = _parse_node(s, pos)
    children = []
    while pos < len(s):
        if s[pos] == ';':
            child, pos = _parse_node(s, pos)
            children.append(child)
        elif s[pos] == '(':
            child, pos = _parse_tree(s, pos)
            children.append(child)
        elif s[pos] == ')':
            pos += 1
            return node, pos
        else:
            raise ValueError("tree missing")
    raise ValueError("tree missing")


def _parse_node(s, pos):
    # s[pos] == ';'
    pos += 1  # skip ';'
    properties = {}
    while pos < len(s):
        c = s[pos]
        if c in ';()':
            break
        key, pos = _parse_key(s, pos)
        if pos >= len(s) or s[pos] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while pos < len(s) and s[pos] == '[':
            value, pos = _parse_value(s, pos)
            values.append(value)
        properties[key] = values
    return SgfTree(properties), pos


def _parse_key(s, pos):
    key = ''
    while pos < len(s) and s[pos].isalpha():
        key += s[pos]
        pos += 1
    if not key:
        raise ValueError("properties without delimiter")
    if not key.isupper():
        raise ValueError("property must be in uppercase")
    return key, pos


def _parse_value(s, pos):
    # s[pos] == '['
    pos += 1  # skip '['
    chars = []
    while pos < len(s):
        c = s[pos]
        if c == ']':
            pos += 1
            return ''.join(chars), pos
        if c == '\\':
            pos += 1
            if pos >= len(s):
                raise ValueError("properties without delimiter")
            c2 = s[pos]
            if c2 == '\n':
                pos += 1  # newline after backslash removed
            elif c2.isspace():
                chars.append(' ')
                pos += 1
            else:
                chars.append(c2)
                pos += 1
        else:
            if c == '\n':
                chars.append('\n')
            elif c.isspace():
                chars.append(' ')
            else:
                chars.append(c)
            pos += 1
    raise ValueError("properties without delimiter")
```