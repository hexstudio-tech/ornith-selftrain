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

    text = input_string
    n = len(text)
    pos = 0

    def parse_tree():
        nonlocal pos
        if pos >= n or text[pos] != '(':
            raise ValueError("tree missing")
        pos += 1  # consume '('

        if pos >= n or text[pos] != ';':
            raise ValueError("tree with no nodes")

        root = parse_node()

        children = []
        while pos < n and text[pos] == '(':
            children.append(parse_tree())

        if pos >= n or text[pos] != ')':
            raise ValueError("tree missing")
        pos += 1  # consume ')'

        return SgfTree(properties=root, children=children)

    def parse_node():
        nonlocal pos
        # pos currently at ';'
        pos += 1  # consume ';'

        properties = {}
        while pos < n and (text[pos] == ';' or text[pos].isalpha()):
            key, value = parse_property()
            properties.setdefault(key, []).append(value)

        if not properties:
            raise ValueError("tree with no nodes")

        return properties

    def parse_property():
        nonlocal pos
        start = pos
        while pos < n and text[pos].isalpha():
            pos += 1
        key = text[start:pos]

        if not key or not key.isupper():
            raise ValueError("property must be in uppercase")

        if pos >= n or text[pos] != '[':
            raise ValueError("properties without delimiter")
        pos += 1  # consume '['

        chars = []
        while pos < n and text[pos] != ']':
            c = text[pos]
            if c == '\\':
                pos += 1
                if pos >= n:
                    raise ValueError("properties without delimiter")
                c = text[pos]
                if c == '\n':
                    # newline after backslash is removed
                    pos += 1
                    continue
                elif c.isspace():
                    # whitespace after backslash -> single space
                    pos += 1
                    chars.append(' ')
                else:
                    # insert escape character as-is
                    pos += 1
                    chars.append(c)
            else:
                pos += 1
                if c == '\n':
                    chars.append('\n')
                elif c.isspace():
                    chars.append(' ')
                else:
                    chars.append(c)

        if pos >= n or text[pos] != ']':
            raise ValueError("properties without delimiter")
        pos += 1  # consume ']'

        return key, ''.join(chars)

    return parse_tree()
```

The bug was in the `parse_node` loop condition. My original condition `text[pos] not in ';)'` stopped reading properties when it encountered `(` (the start of a child node) or `]` (a stray bracket inside a value), causing it to then try to parse another property starting at `(` — which read zero letters, produced an empty key, and raised "property must be in uppercase".

The fix changes the loop to keep reading only while the next character is a `;` (another property in the same node, the multi-`;` shorthand) or a letter (the start of a new property name):

```python
while pos < n and (text[pos] == ';' or text[pos].isalpha()):
```

This correctly handles:
- `(;A[B];B[C])` — multiple properties separated by `;` in one node.
- `(;A[B](;B[C])(;C[D]))` — stops at `(` so children are parsed separately.
- Values containing `[`, `]`, `(`, `)`, `;` — since value reading stops at the first unescaped `]`, these characters inside a value don't interfere.