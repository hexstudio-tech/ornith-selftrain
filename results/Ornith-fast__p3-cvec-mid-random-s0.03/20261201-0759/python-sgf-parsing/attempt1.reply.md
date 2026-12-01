Looking at this task, I need to implement an SGF parser that handles the tree structure, properties with multiple values, and the SGF Text type escape rules.

Let me analyze the structure:
- A tree is `( node (node)* )` where each `(node)` is a child
- A node is `;` followed by properties
- A property is `KEY[value][value]...`
- Values follow SGF Text escaping rules

```python
path/sgf_parsing.py
```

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


def _parse_value(text, pos):
    """Parse an SGF Text value starting at text[pos] (the opening '[').

    Returns (value_string, new_pos_after_closing_bracket).
    """
    result = []
    i = pos
    n = len(text)
    while i < n and text[i] != ']':
        ch = text[i]
        if ch == '\\':
            # Escape character
            i += 1
            if i >= n:
                raise ValueError("properties without delimiter")
            nxt = text[i]
            if nxt.isspace():
                if nxt == '\n':
                    # A newline right after a backslash is removed
                    pass
                else:
                    # Any other whitespace becomes a space
                    result.append(' ')
            else:
                # Non-whitespace is inserted as-is
                result.append(nxt)
            i += 1
        else:
            if ch.isspace():
                # Newlines are kept, other whitespace becomes a space
                result.append('\n' if ch == '\n' else ' ')
            else:
                result.append(ch)
            i += 1
    if i >= n or text[i] != ']':
        raise ValueError("properties without delimiter")
    i += 1  # consume closing ']'
    return ''.join(result), i


def _parse_key(text, pos):
    """Parse an uppercase property key starting at text[pos]."""
    start = pos
    while pos < len(text) and text[pos].isalpha():
        pos += 1
    key = text[start:pos]
    if not key:
        raise ValueError("properties without delimiter")
    if not key.isupper():
        raise ValueError("property must be in uppercase")
    return key, pos


class _Parser:
    def __init__(self, text):
        self.text = text
        self.pos = 0

    def parse_tree(self):
        if self.pos >= len(self.text) or self.text[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('

        node = self.parse_node()

        children = []
        while self.pos < len(self.text) and self.text[self.pos] == '(':
            children.append(self.parse_tree())

        if self.pos >= len(self.text) or self.text[self.pos] != ')':
            raise ValueError("tree missing")
        self.pos += 1  # consume ')'

        node.children = children
        return node

    def parse_node(self):
        if self.pos < len(self.text) and self.text[self.pos] == ')':
            raise ValueError("tree with no nodes")
        if self.pos >= len(self.text) or self.text[self.pos] != ';':
            raise ValueError("tree missing")
        self.pos += 1  # consume ';'

        properties = {}
        while self.pos < len(self.text) and self.text[self.pos] not in '()':
            key, self.pos = _parse_key(self.text, self.pos)
            if self.pos >= len(self.text) or self.text[self.pos] != '[':
                raise ValueError("properties without delimiter")
            self.pos += 1  # consume '['

            values = []
            while self.pos < len(self.text) and self.text[self.pos] == '[':
                value, self.pos = _parse_value(self.text, self.pos)
                values.append(value)
            if not values:
                raise ValueError("properties without delimiter")

            properties[key] = values

        return SgfTree(properties)


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")

    parser = _Parser(input_string)
    root = parser.parse_tree()

    if parser.pos != len(parser.text):
        raise ValueError("tree missing")

    return root
```