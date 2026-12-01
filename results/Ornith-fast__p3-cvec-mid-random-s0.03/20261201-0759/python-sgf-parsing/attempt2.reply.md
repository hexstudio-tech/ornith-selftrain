Looking at the error, the bug is in my `parse_node` method. After consuming the opening `[`, I was checking `if text[self.pos] == '['` before parsing, but `self.pos` now points *inside* the value (at the first content char), not at another `[`. So the value-parsing loop never ran, leaving `values` empty.

The fix: parse the first value directly (after consuming `[`), then loop for any additional `[...]` values.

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


def _parse_value(text, pos):
    """Parse SGF Text value content starting at text[pos] (first char after '[').

    Returns (value_string, new_pos_after_closing_bracket).
    """
    result = []
    i = pos
    n = len(text)
    while i < n and text[i] != ']':
        ch = text[i]
        if ch == '\\':
            i += 1
            if i >= n:
                raise ValueError("properties without delimiter")
            nxt = text[i]
            if nxt.isspace():
                if nxt != '\n':
                    # Any whitespace other than newline becomes a space.
                    result.append(' ')
                # A newline immediately after a backslash is removed.
            else:
                # Any non-whitespace character is inserted as-is.
                result.append(nxt)
            i += 1
        else:
            if ch.isspace():
                # Newlines remain, all other whitespace becomes a space.
                result.append('\n' if ch == '\n' else ' ')
            else:
                result.append(ch)
            i += 1
    if i >= n:
        raise ValueError("properties without delimiter")
    i += 1  # consume the closing ']'
    return ''.join(result), i


def _parse_key(text, pos):
    """Parse an uppercase property key starting at text[pos].

    Returns (key, new_pos).
    """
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
            # Parse the first value directly (we've already consumed '[').
            value, self.pos = _parse_value(self.text, self.pos)
            values.append(value)
            # Parse any additional values.
            while self.pos < len(self.text) and self.text[self.pos] == '[':
                self.pos += 1  # consume '['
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