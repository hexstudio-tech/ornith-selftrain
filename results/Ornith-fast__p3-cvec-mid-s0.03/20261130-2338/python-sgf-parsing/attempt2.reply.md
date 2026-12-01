Looking at the failures, I identified three bugs:

1. **`parse_node` consumed an extra `;`**: The caller already consumed the `;`, but `parse_node` consumed another, eating the first property's key character (causing "property must be in uppercase").
2. **Check ordering**: The "tree with no nodes" check must come *before* the closing `)` check so `();` reports correctly.
3. **Value parser stopped at the first `]`**: It needs to track bracket depth so inner `[`/`]` are kept and only the matching outer `]` closes the value.

Here's the corrected file:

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


class SgfParser:
    def __init__(self, s):
        self.s = s
        self.i = 0
        self.n = len(s)

    def parse(self):
        if self.i >= self.n or self.s[self.i] != '(':
            raise ValueError("tree missing")
        self.i += 1  # consume '('
        if self.i >= self.n or self.s[self.i] != ';':
            raise ValueError("tree missing")
        self.i += 1  # consume ';'
        node = self.parse_node()
        children = []
        while self.i < self.n and self.s[self.i] == '(':
            children.append(self.parse())
        if not node.properties and not children:
            raise ValueError("tree with no nodes")
        if self.i >= self.n or self.s[self.i] != ')':
            raise ValueError("tree missing")
        self.i += 1  # consume ')'
        node.children = children
        return node

    def parse_node(self):
        properties = {}
        while self.i < self.n and self.s[self.i] not in ';)':
            key, values = self.parse_property()
            properties[key] = values
        children = []
        while self.i < self.n and self.s[self.i] == ';':
            self.i += 1  # consume ';'
            children.append(self.parse_node())
        while self.i < self.n and self.s[self.i] == '(':
            children.append(self.parse())
        return SgfTree(properties, children)

    def parse_property(self):
        key = ''
        while self.i < self.n and self.s[self.i] != '[':
            key += self.s[self.i]
            self.i += 1
        if self.i >= self.n or self.s[self.i] != '[':
            raise ValueError("properties without delimiter")
        if not key or not all(c.isupper() and c.isalpha() for c in key):
            raise ValueError("property must be in uppercase")
        values = []
        while self.i < self.n and self.s[self.i] == '[':
            values.append(self.parse_value())
        return key, values

    def parse_value(self):
        self.i += 1  # consume '['
        result = []
        depth = 0
        while self.i < self.n:
            c = self.s[self.i]
            if c == '\\':
                self.i += 1
                if self.i >= self.n:
                    raise ValueError("properties without delimiter")
                nc = self.s[self.i]
                if nc == '\n':
                    self.i += 1
                elif nc in (' ', '\t'):
                    result.append(' ')
                    self.i += 1
                else:
                    result.append(nc)
                    self.i += 1
            elif c == '[':
                depth += 1
                result.append(c)
                self.i += 1
            elif c == ']':
                if depth == 0:
                    self.i += 1  # consume closing ']'
                    return ''.join(result)
                depth -= 1
                result.append(c)
                self.i += 1
            else:
                if c == '\n':
                    result.append('\n')
                elif c in (' ', '\t'):
                    result.append(' ')
                else:
                    result.append(c)
                self.i += 1
        raise ValueError("properties without delimiter")


def parse(input_string):
    return SgfParser(input_string).parse()
```