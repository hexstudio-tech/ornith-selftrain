Let me analyze the failures:

1. **Values must be lists** - the tests expect `{"A": ["b"]}` (list of values), not `{"A": "b"}`.
2. **`Aa` should raise "property must be in uppercase"** - my `_parse_key` breaks on lowercase and raises the wrong message.
3. **Newlines inside values must remain** - I was converting all whitespace (including newlines) to spaces.
4. **Sibling nodes via `;`** - my loop didn't handle `;`-separated nodes at the same level.
5. **Empty node `(;)` should raise "tree with no nodes"**.

Let me rewrite the parser to handle all these cases correctly.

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
        self._advance()  # consume ';'

        root = self._parse_node()

        # Tree must end with ')'
        if self._peek() != ')':
            raise ValueError("tree missing")
        self._advance()  # consume ')'

        return root

    def _parse_node(self):
        properties = {}
        while True:
            ch = self._peek()
            if ch is None or ch == '(' or ch == ')' or ch == ';':
                break
            key = self._parse_key()
            if key is None:
                raise ValueError("properties without delimiter")
            value = self._parse_value()
            if value is None:
                raise ValueError("properties without delimiter")
            if key in properties:
                raise ValueError("duplicate tree property")
            properties[key] = [value]

        if not properties:
            raise ValueError("tree with no nodes")

        node = SgfTree(properties=properties, children=[])

        # Sibling nodes (each preceded by ';')
        while self._peek() == ';':
            self._advance()  # consume ';'
            child = self._parse_node()
            node.children.append(child)

        return node

    def _parse_key(self):
        ch = self._peek()
        if ch is None or ch == '(' or ch == ')' or ch == ';' or ch == '[':
            return None

        key = ''
        while True:
            ch = self._peek()
            if ch is None:
                raise ValueError("properties without delimiter")
            if ch.isupper() or ch.isdigit():
                key += self._advance()
            elif ch.islower():
                raise ValueError("property must be in uppercase")
            else:
                break

        if key == '':
            raise ValueError("properties without delimiter")

        # Key must be followed by '['
        if self._peek() != '[':
            raise ValueError("properties without delimiter")

        return key

    def _parse_value(self):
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
                    raise ValueError("properties without delimiter")
                if nxt == '\n':
                    self._advance()  # newline right after '\' is removed
                elif nxt.isspace():
                    self._advance()
                    chars.append(' ')
                else:
                    self._advance()
                    chars.append(nxt)
            else:
                self._advance()
                if ch == '\n':
                    chars.append(ch)  # newlines remain as-is
                elif ch.isspace():
                    chars.append(' ')
                else:
                    chars.append(ch)

        return ''.join(chars)
```