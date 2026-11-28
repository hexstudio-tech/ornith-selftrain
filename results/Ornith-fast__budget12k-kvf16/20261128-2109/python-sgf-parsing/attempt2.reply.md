Looking at the failures, the issue is my `validate_key` method requires keys to be exactly 2 characters long (`len(key) != 2`), but the tests use single-character keys like `A`. I need to remove the length check while still validating that keys are uppercase.

Let me trace through the logic to confirm all other parsing (escapes, whitespace, tree structure) is correct, then just fix the validation.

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
    def __init__(self, input_string):
        self.s = input_string
        self.pos = 0
        self.length = len(input_string)

    def parse(self):
        if self.pos >= self.length or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('
        node = self.parse_node()
        children = []
        while self.pos < self.length and self.s[self.pos] == '(':
            children.append(self.parse_tree())
        self.expect(')')
        return SgfTree(node.properties, children)

    def parse_node(self):
        if self.pos >= self.length or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1  # consume ';'
        properties = {}
        while self.pos < self.length and self.s[self.pos] not in ';)':
            key = self.read_key()
            values = self.read_values()
            self.validate_key(key)
            properties[key] = values
        return SgfTree(properties)

    def read_key(self):
        start = self.pos
        while self.pos < self.length and self.s[self.pos] not in '[];()':
            self.pos += 1
        return self.s[start:self.pos]

    def read_values(self):
        if self.pos >= self.length or self.s[self.pos] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while self.pos < self.length and self.s[self.pos] == '[':
            values.append(self.read_value())
        return values

    def read_value(self):
        self.pos += 1  # consume '['
        chars = []
        while self.pos < self.length and self.s[self.pos] != ']':
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1  # consume backslash
                if self.pos >= self.length:
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    # newline immediately after backslash is removed
                    self.pos += 1
                elif nxt.isspace():
                    # other whitespace after backslash -> space
                    self.pos += 1
                    chars.append(' ')
                else:
                    # non-whitespace after backslash -> as-is
                    chars.append(nxt)
                    self.pos += 1
            else:
                if c == '\n':
                    chars.append('\n')
                elif c.isspace():
                    chars.append(' ')
                else:
                    chars.append(c)
                self.pos += 1
        self.expect(']')
        return ''.join(chars)

    def validate_key(self, key):
        if not key.isalpha() or not key.isupper():
            raise ValueError("property must be in uppercase")

    def expect(self, char):
        if self.pos >= self.length or self.s[self.pos] != char:
            raise ValueError("tree missing")
        self.pos += 1


def parse(input_string):
    return SgfParser(input_string).parse()
```