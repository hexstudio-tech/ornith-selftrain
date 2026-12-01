Looking at this task, I need to implement an SGF parser that:
1. Parses a tree structure with nodes and properties
2. Handles multiple values per key
3. Handles variations (children)
4. Properly escapes text values
5. Raises appropriate `ValueError` messages

Let me trace through the format rules carefully and write the implementation.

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

    parser = _SgfParser(input_string)
    node = parser.parse_node()
    if parser.pos != len(input_string):
        raise ValueError("tree missing")
    return node


class _SgfParser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse_node(self):
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('

        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1  # consume ';'

        properties = self.parse_properties()

        children = []
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == '(':
                children.append(self.parse_node())
            elif c == ')':
                self.pos += 1
                return SgfTree(properties=properties, children=children)
            else:
                raise ValueError("tree missing")

        raise ValueError("tree missing")

    def parse_properties(self):
        properties = {}
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c in ';)(':
                break
            if c == '[':
                raise ValueError("properties without delimiter")

            key_start = self.pos
            while self.pos < len(self.s) and self.s[self.pos] != '[':
                self.pos += 1

            if self.pos >= len(self.s) or self.s[self.pos] != '[':
                raise ValueError("properties without delimiter")

            key = self.s[key_start:self.pos]
            self._validate_key(key)

            self.pos += 1  # consume '['
            value = self.parse_value()

            if key in properties:
                properties[key].append(value)
            else:
                properties[key] = [value]

        return properties

    def _validate_key(self, key):
        if len(key) < 2:
            raise ValueError("properties without delimiter")
        for ch in key:
            if not ('A' <= ch <= 'Z' or '0' <= ch <= '9'):
                raise ValueError("property must be in uppercase")

    def parse_value(self):
        result = []
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    self.pos += 1  # drop newline
                elif nxt in ' \t':
                    result.append(' ')
                    self.pos += 1
                else:
                    result.append(nxt)
                    self.pos += 1
            elif c == ']':
                self.pos += 1
                return ''.join(result)
            elif c == '\n':
                result.append('\n')
                self.pos += 1
            elif c in ' \t':
                result.append(' ')
                self.pos += 1
            else:
                result.append(c)
                self.pos += 1
        raise ValueError("properties without delimiter")
```