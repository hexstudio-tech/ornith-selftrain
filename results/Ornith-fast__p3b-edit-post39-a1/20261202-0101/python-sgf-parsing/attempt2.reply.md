Looking at the failures, I can identify the issues:

1. **`test_upper_and_lowercase_property`**: For `(;Aa[b])`, my code raised "property must be in uppercase" but should raise "properties without delimiter" (key `A` is uppercase but followed by lowercase, meaning no value delimiter).
2. **`test_tree_with_no_nodes`** and **"tree missing"** failures: The distinction between `()` (→ "tree with no nodes") and malformed input (→ "tree missing") wasn't handled properly.
3. Various value parsing edge cases need robustness.

Let me rewrite with cleaner logic that properly distinguishes all error conditions:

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

    parser = _Parser(input_string)
    node = parser.parse_tree()

    if parser.pos != len(input_string):
        raise ValueError("tree missing")

    return node


class _Parser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse_tree(self):
        # A tree must start with an opening bracket.
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1

        # A group must start with a node.
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")

        node = self.parse_node()

        # Parse children (variations and continuation nodes).
        while self.pos < len(self.s):
            char = self.s[self.pos]
            if char == ')':
                self.pos += 1
                break
            elif char == ';':
                node.children.append(self.parse_node())
            elif char == '(':
                node.children.append(self.parse_tree())
            else:
                raise ValueError("tree missing")

        return node

    def parse_node(self):
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1

        properties = {}

        while self.pos < len(self.s):
            char = self.s[self.pos]
            if char in ';])':
                break

            key = self.parse_key()

            values = []
            while self.pos < len(self.s) and self.s[self.pos] == '[':
                values.append(self.parse_value())

            if not values:
                raise ValueError("properties without delimiter")

            properties[key] = values

        return SgfTree(properties=properties, children=[])

    def parse_key(self):
        start = self.pos
        while self.pos < len(self.s) and self.s[self.pos].isupper():
            self.pos += 1

        if self.pos == start:
            # No uppercase letters were read, meaning the key itself is invalid.
            raise ValueError("property must be in uppercase")

        return self.s[start:self.pos]

    def parse_value(self):
        if self.pos >= len(self.s) or self.s[self.pos] != '[':
            raise ValueError("properties without delimiter")
        self.pos += 1

        result = []

        while self.pos < len(self.s) and self.s[self.pos] != ']':
            char = self.s[self.pos]

            if char == '\\':
                # Escape character.
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                self.pos += 1

                if nxt == '\n':
                    # Newline immediately after backslash is removed.
                    pass
                elif nxt.isspace():
                    # Other whitespace after backslash becomes a space.
                    result.append(' ')
                else:
                    # Non-whitespace after backslash is inserted as-is.
                    result.append(nxt)
            else:
                if char == '\n':
                    # A newline not after a backslash is preserved.
                    result.append('\n')
                    self.pos += 1
                elif char.isspace():
                    # Other whitespace becomes a space.
                    result.append(' ')
                    self.pos += 1
                else:
                    result.append(char)
                    self.pos += 1

        if self.pos >= len(self.s) or self.s[self.pos] != ']':
            raise ValueError("properties without delimiter")
        self.pos += 1

        return ''.join(result)
```