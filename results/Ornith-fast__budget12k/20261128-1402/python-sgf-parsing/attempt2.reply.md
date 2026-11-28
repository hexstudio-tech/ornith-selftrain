Looking at the failing tests, I can see the issue: the spec says newlines **not** preceded by a backslash should remain as newlines, but my code converts all whitespace (including newlines) to spaces in the `else` branch.

Let me trace through `test_within_property_values_newlines_remain_as_newlines`: `hello\n\nworld` should keep the newlines, but my code turned them into spaces.

The fix is to check for newline specifically in the `else` branch and preserve it, only converting *other* whitespace to spaces.

path/sgf_parsing.py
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

    tree, pos = _parse_tree(input_string, 0)

    if pos != len(input_string):
        raise ValueError("tree missing")

    return tree


def _parse_tree(s, pos):
    if pos >= len(s) or s[pos] != '(':
        raise ValueError("tree missing")

    pos += 1  # skip '('

    if pos < len(s) and s[pos] == ')':
        raise ValueError("tree with no nodes")

    node, pos = _parse_node(s, pos)

    while pos < len(s):
        if s[pos] == ';':
            # another child in the same node (a sequence)
            child, pos = _parse_node(s, pos)
            node.children.append(child)
        elif s[pos] == '(':
            # a variation (child tree)
            child, pos = _parse_tree(s, pos)
            node.children.append(child)
        elif s[pos] == ')':
            pos += 1
            return node, pos
        else:
            raise ValueError("tree missing")

    raise ValueError("tree missing")


def _parse_node(s, pos):
    if pos >= len(s) or s[pos] != ';':
        raise ValueError("tree missing")

    pos += 1  # skip ';'

    properties = {}

    while pos < len(s):
        c = s[pos]
        if c == ';' or c == ')' or c == '(':
            # end of this node's properties
            break
        if c == '[':
            raise ValueError("properties without delimiter")

        # parse the key: read until the opening '['
        key_start = pos
        while pos < len(s) and s[pos] != '[':
            pos += 1
        if pos >= len(s):
            raise ValueError("properties without delimiter")
        key = s[key_start:pos]

        # keys must be non-empty and all uppercase letters
        if not key or any(not ch.isupper() for ch in key):
            raise ValueError("property must be in uppercase")

        # parse one or more values
        values = []
        while pos < len(s) and s[pos] == '[':
            value, pos = _parse_value(s, pos)
            values.append(value)

        if not values:
            raise ValueError("properties without delimiter")

        properties[key] = values

    return SgfTree(properties=properties), pos


def _parse_value(s, pos):
    if pos >= len(s) or s[pos] != '[':
        raise ValueError("properties without delimiter")

    pos += 1  # skip '['

    chars = []
    while pos < len(s):
        c = s[pos]
        if c == ']':
            pos += 1
            break
        if c == '\\':
            pos += 1
            if pos >= len(s):
                raise ValueError("properties without delimiter")
            nxt = s[pos]
            if nxt == '\n':
                # newline immediately after backslash is removed
                pos += 1
            elif nxt.isspace():
                # other whitespace becomes a space
                chars.append(' ')
                pos += 1
            else:
                # any other character is inserted as-is
                chars.append(nxt)
                pos += 1
        else:
            if c == '\n':
                # newline not preceded by a backslash remains a newline
                chars.append(c)
            elif c.isspace():
                chars.append(' ')
            else:
                chars.append(c)
            pos += 1
    else:
        # ran off the end without a closing bracket
        raise ValueError("properties without delimiter")

    return ''.join(chars), pos
```