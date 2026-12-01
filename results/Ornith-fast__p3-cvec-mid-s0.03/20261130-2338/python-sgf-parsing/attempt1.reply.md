Looking at this task, I need to implement an SGF parser that handles the recursive tree structure, property parsing, value escaping, and proper error handling.

Let me trace through the key logic:
- Tree: `(` node `)` where children are `;`-separated (siblings) or `(`-enclosed (variations)
- Node: `;` then properties, then children
- Property: `KEY[value][value]...` with uppercase key requirement
- Value: escape handling per SGF text rules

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
        self.i += 1
        if self.i >= self.n or self.s[self.i] != ';':
            raise ValueError("tree missing")
        node = self.parse_node()
        children = []
        while self.i < self.n and self.s[self.i] == '(':
            children.append(self.parse())
        if self.i >= self.n or self.s[self.i] != ')':
            raise ValueError("tree missing")
        self.i += 1
        node.children = children
        if not node.properties and not node.children:
            raise ValueError("tree with no nodes")
        return node

    def parse_node(self):
        self.i += 1  # consume ';'
        properties = {}
        while self.i < self.n and self.s[self.i] not in ';)':
            key, values = self.parse_property()
            properties[key] = values
        children = []
        while self.i < self.n and self.s[self.i] == ';':
            self.i += 1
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
        while self.i < self.n and self.s[self.i] != ']':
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
            else:
                if c == '\n':
                    result.append('\n')
                elif c in (' ', '\t'):
                    result.append(' ')
                else:
                    result.append(c)
                self.i += 1
        if self.i >= self.n or self.s[self.i] != ']':
            raise ValueError("properties without delimiter")
        self.i += 1  # consume ']'
        return ''.join(result)


def parse(input_string):
    return SgfParser(input_string).parse()
```

**Key design decisions:**

1. **Tree structure**: `parse()` handles the outer `(`, first `;` node, `(`-enclosed variation children, and closing `)`. `parse_node()` handles `;`-separated siblings and `(` children recursively.

2. **Error precedence**:
   - Empty / non-`(` start → `"tree missing"`
   - Missing `;` after `(`, or missing `]` → `"tree missing"` / `"properties without delimiter"`
   - Missing `[` after a key → `"properties without delimiter"`
   - Key not all uppercase letters → `"property must be in uppercase"`
   - Node with no properties and no children → `"tree with no nodes"`

3. **Value escaping** per SGF text rules:
   - `\` + newline → removed
   - `\` + other whitespace (space/tab) → single space
   - `\` + non-whitespace → literal character
   - Standalone newline → kept
   - Standalone space/tab → converted to space