The issue is that `(;Aa[b])` has a key `Aa` — it starts with an uppercase letter but contains a lowercase one. My `_parse_key` only reads uppercase letters, so it reads `A`, stops at `a`, and then `_parse_node` sees `a` instead of `[`, raising "properties without delimiter". 

I need to read the full key up to `[` and then validate that it's all uppercase.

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

    tree, pos = _parse_tree(input_string, 0)
    if pos != len(input_string):
        raise ValueError("tree missing")
    return tree


def _parse_tree(s, pos):
    # A tree starts with '('
    if pos >= len(s) or s[pos] != '(':
        raise ValueError("tree missing")
    pos += 1  # consume '('

    # The root node must start with ';'
    if pos >= len(s) or s[pos] != ';':
        raise ValueError("tree with no nodes")

    root, pos = _parse_node(s, pos)

    # Children: either ';node' (continuation) or '(tree)' (variation)
    children = []
    while pos < len(s):
        if s[pos] == ';':
            node, pos = _parse_node(s, pos)
            children.append(node)
        elif s[pos] == '(':
            child, pos = _parse_tree(s, pos)
            children.append(child)
        else:
            break

    if pos >= len(s) or s[pos] != ')':
        raise ValueError("tree missing")
    pos += 1  # consume ')'

    return SgfTree(properties=root.properties, children=children), pos


def _parse_node(s, pos):
    pos += 1  # consume ';'

    properties = {}
    while pos < len(s) and s[pos] not in ');(':
        key, pos = _parse_key(s, pos)
        if pos >= len(s) or s[pos] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while pos < len(s) and s[pos] == '[':
            value, pos = _parse_value(s, pos)
            values.append(value)
        properties[key] = values

    return SgfTree(properties=properties), pos


def _parse_key(s, pos):
    key = ''
    while pos < len(s) and s[pos] != '[':
        key += s[pos]
        pos += 1
    if not key or not key.isupper():
        raise ValueError("property must be in uppercase")
    return key, pos


def _parse_value(s, pos):
    pos += 1  # consume '['
    value = ''
    while pos < len(s) and s[pos] != ']':
        c = s[pos]
        if c == '\\':
            pos += 1
            if pos >= len(s):
                break
            c = s[pos]
            pos += 1
            if c == '\n':
                # newline immediately after backslash is removed
                continue
            elif c.isspace():
                # other whitespace after backslash becomes a space
                value += ' '
                continue
            else:
                # non-whitespace after backslash is inserted as-is
                value += c
                continue
        else:
            pos += 1
            if c == '\n':
                # newline not after backslash remains
                value += '\n'
                continue
            elif c.isspace():
                # other whitespace becomes a space
                value += ' '
                continue
            else:
                value += c
                continue

    if pos >= len(s) or s[pos] != ']':
        raise ValueError("properties without delimiter")
    pos += 1  # consume ']'
    return value, pos
```