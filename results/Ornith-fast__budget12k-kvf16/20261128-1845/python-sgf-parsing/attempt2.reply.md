Looking at the failure, I can trace the bug. In `(;A[B](;B[C])(;C[D]))`, after parsing the root property `A[B]`, the parser position is at index 6 (the `(` starting the first child). However, `_parse_node`'s loop condition only stops at `;` and `)`, so it continues and tries to parse a "key" starting at `(`.

The key `;(B` (indices 6-8) passes the `isupper()` check because `str.isupper()` only checks cased characters — `;` and `(` aren't cased, and `B` is uppercase, so `";(B".isupper()` returns `True`. This causes the root node to greedily consume the child's property, leaving `pos` at 13 instead of 21, triggering "tree missing".

The fix: `_parse_node` must also stop when it encounters `(` (a child tree).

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
        raise ValueError("tree with no nodes")

    node, pos = _parse_node(s, pos)

    children = []
    while pos < len(s) and s[pos] != ')':
        if s[pos] == ';':
            child, pos = _parse_node(s, pos)
        elif s[pos] == '(':
            child, pos = _parse_tree(s, pos)
        else:
            raise ValueError("tree missing")
        children.append(child)

    if pos >= len(s) or s[pos] != ')':
        raise ValueError("tree missing")
    pos += 1  # skip ')'

    node.children = children
    return node, pos


def _parse_node(s, pos):
    # s[pos] == ';'
    pos += 1  # skip ';'
    properties = {}
    while pos < len(s) and s[pos] not in (';', ')', '('):
        key, pos = _parse_key(s, pos)
        values = []
        while pos < len(s) and s[pos] == '[':
            value, pos = _parse_value(s, pos)
            values.append(value)
        if not values:
            raise ValueError("properties without delimiter")
        properties[key] = values
    return SgfTree(properties=properties), pos


def _parse_key(s, pos):
    start = pos
    while pos < len(s) and s[pos] != '[':
        pos += 1
    key = s[start:pos]
    if not key.isupper():
        raise ValueError("property must be in uppercase")
    return key, pos


def _parse_value(s, pos):
    # s[pos] == '['
    pos += 1  # skip '['
    chars = []
    while pos < len(s) and s[pos] != ']':
        c = s[pos]
        if c == '\\':
            pos += 1
            if pos < len(s):
                nc = s[pos]
                if nc == '\n':
                    # newline immediately after backslash is removed
                    pass
                elif nc.isspace():
                    # whitespace after backslash -> single space
                    chars.append(' ')
                else:
                    # any other char inserted as-is
                    chars.append(nc)
                pos += 1
            else:
                # stray backslash at end of input
                break
        elif c == '\n':
            # newline not preceded by backslash is kept
            chars.append('\n')
            pos += 1
        elif c.isspace():
            # other whitespace converted to space
            chars.append(' ')
            pos += 1
        else:
            chars.append(c)
            pos += 1

    if pos >= len(s) or s[pos] != ']':
        raise ValueError("properties without delimiter")
    pos += 1  # skip ']'
    return ''.join(chars), pos
```