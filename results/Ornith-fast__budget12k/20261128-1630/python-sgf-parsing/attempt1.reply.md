Looking at this task, I need to implement an SGF parser that:
1. Parses the tree structure of nodes and properties
2. Handles the SGF Text type escaping rules
3. Raises `ValueError` with specific messages for various error conditions

Let me analyze the structure and write a recursive descent parser.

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
        # A top-level tree is wrapped in parentheses
        if self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1
        tree = self.parse_tree()
        if self.pos >= len(self.s) or self.s[self.pos] != ')':
            raise ValueError("tree missing")
        self.pos += 1
        return tree

    def parse_tree(self):
        # A tree is a node followed by zero or more child trees
        node = self.parse_node()
        children = []
        while self.pos < len(self.s) and self.s[self.pos] == '(':
            child = self.parse_tree()
            children.append(child)
        node.children = children
        return node

    def parse_node(self):
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1
        properties = {}
        while self.pos < len(self.s) and self.s[self.pos] not in ';)':
            key, values = self.parse_property()
            if key in properties:
                raise ValueError("duplicate key")
            properties[key] = values
        return SgfTree(properties=properties)

    def parse_property(self):
        # Read the property key (uppercase letters) up to '['
        key = ''
        while self.pos < len(self.s) and self.s[self.pos] != '[':
            key += self.s[self.pos]
            self.pos += 1
        if not key or not key.isalpha() or not key.isupper():
            raise ValueError("property must be in uppercase")

        # Read one or more bracketed values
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
                # Escape character
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    # Newline immediately after backslash is removed
                    self.pos += 1
                    continue
                elif nxt.isspace():
                    # Any other whitespace after backslash becomes a space
                    value += ' '
                    self.pos += 1
                    continue
                else:
                    # Non-whitespace after backslash is inserted as-is
                    value += nxt
                    self.pos += 1
                    continue
            elif char == '\n':
                # Newline not after backslash stays as newline
                value += char
                self.pos += 1
                continue
            elif char.isspace():
                # Any other whitespace is converted to a space
                value += ' '
                self.pos += 1
                continue
            else:
                value += char
                self.pos += 1
        return value
```