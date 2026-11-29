Looking at the failures, I can identify several issues:

1. **`parse_node` loop bug**: It kept looping when it hit `(`, then tried to parse a key starting with `(` (empty key → fails `isupper()`).
2. **`test_two_nodes`**: A second `;` at the same level should create a *child* node, not a sibling.
3. **Nested brackets in values**: `[` inside a value doesn't need escaping, so I need bracket-depth tracking to find the real closing `]`.

Let me fix all of these:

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
    return _Parser(input_string).parse_tree()


class _Parser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse_tree(self):
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        node = self.parse_node()
        children = []
        while self.pos < len(self.s) and self.s[self.pos] in ('(', ';'):
            if self.s[self.pos] == ';':
                children.append(self.parse_node())
            else:
                children.append(self.parse_tree())
        if self.pos >= len(self.s) or self.s[self.pos] != ')':
            raise ValueError("tree missing")
        self.pos += 1  # consume ')'
        node.children = children
        return node

    def parse_node(self):
        self.pos += 1  # consume ';'
        properties = {}
        while self.pos < len(self.s) and self.s[self.pos] not in (';', ')', '('):
            key = self.parse_key()
            values = []
            while self.pos < len(self.s) and self.s[self.pos] == '[':
                values.append(self.parse_value())
            if not values:
                raise ValueError("properties without delimiter")
            if key in properties:
                raise ValueError("duplicate key")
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
        self.pos += 1  # consume '['
        chars = []
        depth = 0
        while self.pos < len(self.s) and (self.s[self.pos] != ']' or depth > 0):
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nc = self.s[self.pos]
                if nc == '\n':
                    self.pos += 1
                elif nc.isspace():
                    chars.append(' ')
                    self.pos += 1
                else:
                    chars.append(nc)
                    self.pos += 1
            elif c == '[':
                depth += 1
                chars.append(c)
                self.pos += 1
            elif c == ']':
                depth -= 1
                chars.append(c)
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

Key changes:
- **`parse_node`** now stops at `;`, `)`, or `(` instead of continuing into `(` (which caused the empty-key `isupper()` failure).
- **`parse_tree`** treats a following `;` as a new *child* node (matching the test expectation that `(;A[B];B[C])` becomes root `{A}` with child `{B}`).
- **`parse_value`** now tracks bracket `depth` so unescaped `[`/`]` inside a value are handled correctly (e.g. `abc[def]ghi`), while still respecting `\` escapes.