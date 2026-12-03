Looking at the failures, I can identify two bugs:

1. **`_parse_node` consumes the `;` before recursing**, causing the next node (which starts right after `;`) to fail the `;` check.
2. **`_parse_value` only converts whitespace after a backslash**, but the spec requires ALL whitespace (tab, space, etc.) inside values to be converted to spaces.

Let me fix both:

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


_WHITESPACE = " \t\r\f\v"


class _Parser:
    def __init__(self, s):
        self.s = s
        self.i = 0
        self.n = len(s)

    def parse(self):
        if self.n == 0 or self.s[0] != "(":
            raise ValueError("tree missing")
        self.i = 1
        node = self._parse_node()
        if self.i >= self.n or self.s[self.i] != ")":
            raise ValueError("tree missing")
        self.i += 1
        return node

    def _parse_node(self):
        # expects self.s[self.i] == ";"
        if self.i >= self.n or self.s[self.i] != ";":
            raise ValueError("tree with no nodes")
        self.i += 1  # consume ";"
        properties = {}
        children = []
        while self.i < self.n:
            c = self.s[self.i]
            if c == ";":
                children.append(self._parse_node())
            elif c == "(":
                children.append(self._parse_tree())
            elif c == ")":
                return SgfTree(properties, children)
            else:
                key, values = self._parse_property()
                if key in properties:
                    raise ValueError("key must occur once")
                properties[key] = values
        raise ValueError("tree missing")

    def _parse_tree(self):
        # self.s[self.i] == "("
        self.i += 1
        node = self._parse_node()
        if self.i >= self.n or self.s[self.i] != ")":
            raise ValueError("tree missing")
        self.i += 1
        return node

    def _parse_property(self):
        start = self.i
        while self.i < self.n and self.s[self.i].isalpha():
            self.i += 1
        key = self.s[start:self.i]
        if not key:
            raise ValueError("properties without delimiter")
        if not key.isupper():
            raise ValueError("property must be in uppercase")
        if self.i >= self.n or self.s[self.i] != "[":
            raise ValueError("properties without delimiter")
        values = []
        while self.i < self.n and self.s[self.i] == "[":
            values.append(self._parse_value())
        return key, values

    def _parse_value(self):
        # self.s[self.i] == "["
        self.i += 1
        result = []
        while self.i < self.n and self.s[self.i] != "]":
            c = self.s[self.i]
            if c == "\\":
                self.i += 1
                if self.i >= self.n:
                    raise ValueError("unterminated escape sequence")
                nxt = self.s[self.i]
                if nxt == "\n":
                    pass  # newline immediately after backslash is removed
                elif nxt in _WHITESPACE:
                    result.append(" ")
                else:
                    result.append(nxt)
                self.i += 1
            elif c in _WHITESPACE:
                result.append(" ")
                self.i += 1
            else:
                result.append(c)
                self.i += 1
        if self.i >= self.n or self.s[self.i] != "]":
            raise ValueError("unterminated property value")
        self.i += 1
        return "".join(result)


def parse(input_string):
    return _Parser(input_string).parse()
```