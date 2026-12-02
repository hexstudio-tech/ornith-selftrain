Looking at this task, I need to implement an SGF parser that:
1. Parses the tree structure `(node child*)`
2. Handles properties with keys and multiple values
3. Implements the Text type escape rules
4. Raises appropriate `ValueError` messages for malformed input

Let me write the complete implementation:

path/to/sgf_parsing.py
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
    if not input_string or input_string[0] != '(':
        raise ValueError("tree missing")

    node, pos = parse_subtree(input_string, 1)
    return node


def parse_subtree(s, pos):
    node, pos = parse_node(s, pos)

    children = []
    while pos < len(s) and s[pos] == '(':
        child, pos = parse_subtree(s, pos + 1)
        children.append(child)

    if pos < len(s) and s[pos] == ')':
        pos += 1
    else:
        raise ValueError("tree missing")

    return node, pos


def parse_node(s, pos):
    if pos >= len(s) or s[pos] != ';':
        raise ValueError("tree with no nodes")

    pos += 1
    properties = {}

    while pos < len(s) and s[pos] not in '()':
        key, pos = parse_key(s, pos)
        values, pos = parse_values(s, pos)
        if key in properties:
            raise ValueError("duplicate key")
        properties[key] = values

    return SgfTree(properties), pos


def parse_key(s, pos):
    key_start = pos
    while pos < len(s) and s[pos].isalpha():
        pos += 1

    key = s[key_start:pos]
    if not key:
        raise ValueError("properties without delimiter")
    if not key.isupper():
        raise ValueError("property must be in uppercase")

    return key, pos


def parse_values(s, pos):
    values = []
    while pos < len(s) and s[pos] == '[':
        value, pos = parse_value(s, pos + 1)
        values.append(value)

    if not values:
        raise ValueError("properties without delimiter")

    return values, pos


def parse_value(s, pos):
    result = []
    while pos < len(s) and s[pos] != ']':
        c = s[pos]
        if c == '\\':
            if pos + 1 < len(s):
                nxt = s[pos + 1]
                if nxt == '\n':
                    pos += 2
                elif nxt.isspace():
                    result.append(' ')
                    pos += 2
                else:
                    result.append(nxt)
                    pos += 2
            else:
                pos += 1
        elif c == '\n':
            result.append(c)
            pos += 1
        elif c.isspace():
            result.append(' ')
            pos += 1
        else:
            result.append(c)
            pos += 1

    if pos >= len(s) or s[pos] != ']':
        raise ValueError("properties without delimiter")
    pos += 1  # skip ']'

    return ''.join(result), pos
```