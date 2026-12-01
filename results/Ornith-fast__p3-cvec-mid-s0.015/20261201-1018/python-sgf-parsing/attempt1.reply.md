Looking at this task, I need to implement an SGF parser that produces a tree structure.

Let me analyze the format:
- `;` starts a node
- `KEY[VALUE]` properties (keys uppercase, may have multiple `[VALUE]`)
- `(...)` wraps a tree / marks variations
- Children can be main-line (`;`) or variations (`(...)`)
- Text escaping with `\`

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


_WHITESPACE = " \t\r\f"


class _Parser:
    def __init__(self, text):
        self.text = text
        self.pos = 0

    def parse(self):
        # Top-level tree must be wrapped in parentheses.
        if self.pos >= len(self.text) or self.text[self.pos] != "(":
            raise ValueError("tree missing")
        self.pos += 1  # consume '('

        # A tree must contain at least one node.
        if self.pos >= len(self.text) or self.text[self.pos] != ";":
            raise ValueError("tree with no nodes")

        node = self._parse_node()

        if self.pos >= len(self.text) or self.text[self.pos] != ")":
            raise ValueError("tree missing")
        self.pos += 1  # consume ')'
        return node

    def _parse_node(self):
        # Consume ';'
        self.pos += 1
        properties = self._parse_properties()
        children = []

        # Children are either main-line nodes (';') or variations ('(...)')
        while self.pos < len(self.text) and self.text[self.pos] in ";(":
            if self.text[self.pos] == ";":
                children.append(self._parse_node())
            else:  # '('
                children.append(self._parse_tree())

        return SgfTree(properties, children)

    def _parse_tree(self):
        # Assumes current char is '('
        if self.text[self.pos] != "(":
            raise ValueError("tree missing")
        self.pos += 1  # consume '('

        if self.pos >= len(self.text) or self.text[self.pos] != ";":
            raise ValueError("tree with no nodes")

        node = self._parse_node()

        if self.pos >= len(self.text) or self.text[self.pos] != ")":
            raise ValueError("tree missing")
        self.pos += 1  # consume ')'
        return node

    def _parse_properties(self):
        properties = {}
        while self.pos < len(self.text) and self.text[self.pos] not in ";()":
            key = self._parse_key()
            values = []
            while self.pos < len(self.text) and self.text[self.pos] == "[":
                values.append(self._parse_value())
            if not values:
                raise ValueError("properties without delimiter")
            properties[key] = values
        return properties

    def _parse_key(self):
        start = self.pos
        while self.pos < len(self.text) and self.text[self.pos].isalpha():
            self.pos += 1
        if self.pos == start:
            raise ValueError("property must be in uppercase")
        key = self.text[start:self.pos]
        if not key.isupper():
            raise ValueError("property must be in uppercase")
        return key

    def _parse_value(self):
        # Assumes current char is '['
        self.pos += 1  # consume '['
        chars = []
        while self.pos < len(self.text) and self.text[self.pos] != "]":
            c = self.text[self.pos]
            if c == "\\":
                self.pos += 1
                if self.pos >= len(self.text):
                    raise ValueError("unterminated value")
                c = self.text[self.pos]
                if c == "\n":
                    # A newline immediately after a backslash is removed.
                    pass
                elif c in _WHITESPACE:
                    chars.append(" ")
                else:
                    chars.append(c)
                self.pos += 1
            elif c == "\n":
                chars.append("\n")
                self.pos += 1
            elif c in _WHITESPACE:
                chars.append(" ")
                self.pos += 1
            else:
                chars.append(c)
                self.pos += 1
        if self.pos >= len(self.text):
            raise ValueError("unterminated value")
        self.pos += 1  # consume ']'
        return "".join(chars)


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")
    return _Parser(input_string).parse()
```