Looking at the failures, I can identify two main issues:

1. **Tree structure**: In SGF, `;` introduces a child node (not a sibling), while `(` introduces a sibling (variation). My `parse_node`/`parse_tree` split was wrong, causing `"(;A[B];B[C])"` to fail.

2. **Outer parenthesis handling**: `parse_tree()` now consumes the enclosing parens itself, so `parse()` shouldn't re-check for a trailing `)`.

Let me rewrite the parser:

path/sgf_parsing.py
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

    parser = SgfParser(input_string)
    return parser.parse()


class SgfParser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse(self):
        # A top-level tree must start with an opening parenthesis.
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        tree = self.parse_tree()
        # After a complete tree there should be nothing left.
        if self.pos < len(self.s):
            raise ValueError("tree missing")
        return tree

    def parse_tree(self):
        # A tree is a node, optionally followed by sibling nodes (variations).
        # The whole tree is enclosed in parentheses.
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('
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
        # A node begins with ';'.
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1  # consume ';'
        properties = {}
        while self.pos < len(self.s) and self.s[self.pos] != ';':
            key, values = self.parse_property()
            if key in properties:
                raise ValueError("duplicate key")
            properties[key] = values
        # Subsequent ';' introduce child nodes of this node.
        children = []
        while self.pos < len(self.s) and self.s[self.pos] == ';':
            children.append(self.parse_node())
        return SgfTree(properties=properties, children=children)

    def parse_property(self):
        # Read the property key (uppercase letters) up to '['.
        key = ''
        while self.pos < len(self.s) and self.s[self.pos] != '[':
            key += self.s[self.pos]
            self.pos += 1
        if not key or not key.isalpha() or not key.isupper():
            raise ValueError("property must be in uppercase")

        # Read one or more bracketed values.
        values = []
        while self.pos < len(self.s) and self.s[self.pos] == '[':
            self.pos += 1  # consume '['
            value = self.parse_value()
            values.append(value)
            if self.pos >= len(self.s) or self.s[self.pos] != ']':
                raise ValueError("properties without delimiter")
            self.pos += 1  # consume ']'

        if not values:
            raise ValueError("properties without delimiter")
        return key, values

    def parse_value(self):
        value = ''
        while self.pos < len(self.s) and self.s[self.pos] != ']':
            char = self.s[self.pos]
            if char == '\\':
                # Escape character.
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    # A newline immediately after a backslash is removed.
                    self.pos += 1
                    continue
                elif nxt.isspace():
                    # Any other whitespace after a backslash becomes a space.
                    value += ' '
                    self.pos += 1
                    continue
                else:
                    # Any non-whitespace character after a backslash is inserted as-is.
                    value += nxt
                    self.pos += 1
                    continue
            elif char == '\n':
                # A newline not preceded by a backslash is kept as-is.
                value += char
                self.pos += 1
                continue
            elif char.isspace():
                # Any other whitespace character is converted to a space.
                value += ' '
                self.pos += 1
                continue
            else:
                value += char
                self.pos += 1
        return value
```