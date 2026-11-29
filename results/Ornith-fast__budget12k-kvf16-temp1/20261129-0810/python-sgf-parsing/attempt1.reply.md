Looking at this task, I need to implement an SGF parser that handles the tree structure, property parsing, escape sequences, and raises appropriate errors.

Let me trace through the key requirements:
- Parse `(...)` trees with `;`-separated nodes containing `KEY[VALUE]` properties
- Handle escape sequences (`\`) and whitespace/newline rules per SGF Text type
- Raise specific `ValueError` messages for malformed input

Here's my complete implementation:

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
    """Parse a Smart Game Format (SGF) string into an SgfTree.

    Raises:
        ValueError("tree missing") - input doesn't form a tree / is empty
        ValueError("tree with no nodes") - tree exists but has no nodes
        ValueError("property must be in uppercase") - key not uppercase
        ValueError("properties without delimiter") - value missing brackets
        ValueError("duplicate tree property") - same key appears twice
    """
    parser = _SgfParser(input_string)
    return parser.parse()


class _SgfParser:
    def __init__(self, text):
        self.text = text
        self.pos = 0

    def _peek(self):
        if self.pos < len(self.text):
            return self.text[self.pos]
        return None

    def _advance(self):
        ch = self.text[self.pos]
        self.pos += 1
        return ch

    def parse(self):
        # Tree must start with '('
        if self._peek() != '(':
            raise ValueError("tree missing")
        self._advance()  # consume '('

        # Root node must start with ';'
        if self._peek() != ';':
            raise ValueError("tree with no nodes")

        root = self._parse_node()

        # Parse any variation children
        while self._peek() == '(':
            self._advance()  # consume '('
            if self._peek() != ';':
                raise ValueError("tree with no nodes")
            child = self._parse_node()
            root.children.append(child)
            if self._peek() != ')':
                raise ValueError("tree missing")
            self._advance()  # consume ')'

        # Tree must end with ')'
        if self._peek() != ')':
            raise ValueError("tree missing")
        self._advance()  # consume ')'

        return root

    def _parse_node(self):
        if self._peek() != ';':
            raise ValueError("tree with no nodes")
        self._advance()  # consume ';'

        properties = {}
        while True:
            ch = self._peek()
            # No more properties when we hit end, '(' or ')'
            if ch is None or ch == '(' or ch == ')':
                break

            key = self._parse_key()
            if key is None:
                raise ValueError("properties without delimiter")

            value = self._parse_value()
            if value is None:
                raise ValueError("properties without delimiter")

            if key in properties:
                raise ValueError("duplicate tree property")
            properties[key] = value

        return SgfTree(properties=properties, children=[])

    def _parse_key(self):
        """Parse a property key: one or more uppercase letters/digits."""
        key = ''
        ch = self._peek()
        if ch is None or ch == '(' or ch == ')' or ch == ';' or ch == '[':
            # Not a valid key start
            return None

        while True:
            ch = self._peek()
            if ch is None:
                raise ValueError("properties without delimiter")
            if ch.isupper() or ch.isdigit():
                key += self._advance()
            else:
                break

        if key == '':
            # First char wasn't a valid key char
            ch = self._peek()
            if ch is not None and ch.isalpha() and not ch.isupper():
                raise ValueError("property must be in uppercase")
            raise ValueError("properties without delimiter")

        # Key must be followed by '['
        if self._peek() != '[':
            raise ValueError("properties without delimiter")

        return key

    def _parse_value(self):
        """Parse a Text value: '[' ... ']' with escape/whitespace rules."""
        if self._peek() != '[':
            return None
        self._advance()  # consume '['

        chars = []
        while True:
            ch = self._peek()
            if ch is None:
                raise ValueError("properties without delimiter")
            if ch == ']':
                self._advance()  # consume ']'
                break
            if ch == '\\':
                self._advance()  # consume backslash
                nxt = self._peek()
                if nxt is None:
                    # Trailing backslash with no following char
                    raise ValueError("properties without delimiter")
                if nxt == '\n':
                    # Newline right after backslash is removed
                    self._advance()
                elif nxt.isspace():
                    # Other whitespace after backslash -> space
                    self._advance()
                    chars.append(' ')
                else:
                    # Non-whitespace after backslash -> inserted as-is
                    self._advance()
                    chars.append(nxt)
            else:
                if ch.isspace():
                    # Whitespace -> space
                    chars.append(' ')
                else:
                    chars.append(ch)
                self._advance()

        return ''.join(chars)
```