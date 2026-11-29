Looking at this task, I need to implement an SGF parser that handles the tree structure, property values with escaping, and various error conditions.

Let me analyze the key challenges:
1. Recursive tree parsing (nodes separated by `;`, subtrees by `(...)`)
2. Text escaping rules (backslash handling, whitespace conversion)
3. Proper error messages for malformed input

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

    parser = _Parser(input_string)
    return parser.parse()


class _Parser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse(self):
        if self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        node = self.parse_node()
        children = []
        while self.pos < len(self.s) and self.s[self.pos] == '(':
            children.append(self.parse_tree())
        if self.pos >= len(self.s) or self.s[self.pos] != ')':
            raise ValueError("tree missing")
        self.pos += 1  # consume ')'
        node.children = children
        return node

    def parse_node(self):
        # self.s[self.pos] == ';'
        self.pos += 1  # consume ';'
        properties = {}
        while self.pos < len(self.s) and self.s[self.pos] != ')' and self.s[self.pos] != ';':
            key = self.parse_key()
            values = []
            while self.pos < len(self.s) and self.s[self.pos] == '[':
                values.append(self.parse_value())
            if not values:
                raise ValueError("properties without delimiter")
            properties[key] = values
        return SgfTree(properties=properties)

    def parse_key(self):
        start = self.pos
        while self.pos < len(self.s) and self.s[self.pos].isalpha():
            self.pos += 1
        key = self.s[start:self.pos]
        if not key.isupper():
            raise ValueError("property must be in uppercase")
        return key

    def parse_value(self):
        # self.s[self.pos] == '['
        self.pos += 1  # consume '['
        chars = []
        while self.pos < len(self.s) and self.s[self.pos] != ']':
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nc = self.s[self.pos]
                if nc == '\n':
                    self.pos += 1  # newline after backslash removed
                elif nc.isspace():
                    chars.append(' ')
                    self.pos += 1
                else:
                    chars.append(nc)
                    self.pos += 1
            else:
                if c == '\n':
                    chars.append('\n')
                elif c.isspace():
                    chars.append(' ')
                else:
                    chars.append(c)
                self.pos += 1
        if self.pos >= len(self.s) or self.s[self.pos] != ']':
            raise ValueError("properties without delimiter")
        self.pos += 1  # consume ']'
        return ''.join(chars)
```