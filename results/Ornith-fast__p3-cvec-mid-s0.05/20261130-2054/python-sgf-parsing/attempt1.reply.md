Looking at this task, I need to implement a recursive descent parser for the Smart Game Format.

Key design decisions:
- Recursive descent parser with an index pointer
- Parse `(` tree wrapper, `;` nodes, `[...]` properties
- Handle escape sequences per the Text type rules
- Validate keys (2-4 uppercase letters), delimiters, tree structure
- Fix the provided `__eq__` bug and add duplicate-key detection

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
        self.n = len(input_string)

    def parse(self):
        if self.pos >= self.n or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1
        if self.pos >= self.n or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        node = self.parse_node()
        if self.pos >= self.n or self.s[self.pos] != ')':
            raise ValueError("tree missing")
        self.pos += 1
        if self.pos != self.n:
            raise ValueError("tree missing")
        return node

    def parse_node(self):
        self.pos += 1  # consume ';'
        properties = {}
        children = []
        while self.pos < self.n:
            c = self.s[self.pos]
            if c == ';':
                self.pos += 1
                children.append(self.parse_node())
            elif c == '(':
                self.pos += 1
                children.append(self.parse_node())
                if self.pos >= self.n or self.s[self.pos] != ')':
                    raise ValueError("tree missing")
                self.pos += 1
            elif c == '[':
                key = self.parse_key()
                values = []
                while self.pos < self.n and self.s[self.pos] == '[':
                    values.append(self.parse_value())
                if not values:
                    raise ValueError("properties without delimiter")
                if key in properties:
                    raise ValueError("duplicate keys")
                properties[key] = values
            elif c == ']':
                raise ValueError("properties without delimiter")
            else:
                raise ValueError("property must be in uppercase")
        if not properties and not children:
            raise ValueError("tree with no nodes")
        return SgfTree(properties, children)

    def parse_key(self):
        start = self.pos
        while self.pos < self.n and self.s[self.pos] != '[':
            self.pos += 1
        key = self.s[start:self.pos]
        if not self._valid_key(key):
            raise ValueError("property must be in uppercase")
        return key

    @staticmethod
    def _valid_key(key):
        if len(key) < 2 or len(key) > 4:
            return False
        for ch in key:
            if ch < 'A' or ch > 'Z':
                return False
        return True

    def parse_value(self):
        self.pos += 1  # consume '['
        chars = []
        while self.pos < self.n and self.s[self.pos] != ']':
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= self.n:
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    pass  # newline removed
                elif nxt in ' \t\r\f\v':
                    chars.append(' ')
                else:
                    chars.append(nxt)
                self.pos += 1
            else:
                if c.isspace():
                    raise ValueError("unescaped whitespace")
                chars.append(c)
                self.pos += 1
        if self.pos >= self.n or self.s[self.pos] != ']':
            raise ValueError("properties without delimiter")
        self.pos += 1
        return ''.join(chars)


def parse(input_string):
    return _Parser(input_string).parse()
```