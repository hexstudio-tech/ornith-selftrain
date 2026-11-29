Looking at this task, I need to implement an SGF parser that handles the tree structure, property values, escape sequences, and raises appropriate exceptions.

Let me analyze the format:
- `(...)` wraps a tree
- `;` starts a node
- `KEY[value]` are properties
- Nested `(...)` are children (variations)
- `[...]` values with escape handling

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


class _Parser:
    def __init__(self, input_string):
        self.s = input_string
        self.pos = 0
        self.length = len(input_string)

    def parse(self):
        if self.length == 0:
            raise ValueError("tree missing")
        tree = self._parse_tree()
        if self.pos != self.length:
            raise ValueError("tree missing")
        return tree

    def _parse_tree(self):
        self._expect('(')
        node = self._parse_node()
        self._expect(')')
        return node

    def _parse_node(self):
        if self.pos < self.length and self.s[self.pos] == ')':
            raise ValueError("tree with no nodes")
        self._expect(';')

        properties = {}
        while self.pos < self.length and self.s[self.pos] not in '();':
            key = self._parse_key()
            values = self._parse_values()
            properties[key] = values

        children = []
        while self.pos < self.length and self.s[self.pos] == '(':
            children.append(self._parse_tree())

        return SgfTree(properties, children)

    def _parse_key(self):
        start = self.pos
        while self.pos < self.length and self.s[self.pos].isalpha():
            self.pos += 1
        if self.pos == start:
            raise ValueError("properties without delimiter")
        key = self.s[start:self.pos]
        if not key.isupper():
            raise ValueError("property must be in uppercase")
        return key

    def _parse_values(self):
        values = []
        while self.pos < self.length and self.s[self.pos] == '[':
            values.append(self._parse_value())
        if not values:
            raise ValueError("properties without delimiter")
        return values

    def _parse_value(self):
        self._expect('[')
        chars = []
        while self.pos < self.length and self.s[self.pos] != ']':
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= self.length:
                    break
                nc = self.s[self.pos]
                if nc == '\n':
                    # Newline immediately after backslash is removed.
                    self.pos += 1
                elif nc.isspace():
                    # Whitespace after backslash becomes a single space.
                    chars.append(' ')
                    self.pos += 1
                else:
                    # Any non-whitespace character is inserted as-is.
                    chars.append(nc)
                    self.pos += 1
            else:
                if c == '\n':
                    # Newline not after backslash remains.
                    chars.append(c)
                elif c.isspace():
                    chars.append(' ')
                else:
                    chars.append(c)
                self.pos += 1
        self._expect(']')
        return ''.join(chars)

    def _expect(self, expected):
        if self.pos >= self.length or self.s[self.pos] != expected:
            raise ValueError("tree missing")
        self.pos += 1


def parse(input_string):
    return _Parser(input_string).parse()
```