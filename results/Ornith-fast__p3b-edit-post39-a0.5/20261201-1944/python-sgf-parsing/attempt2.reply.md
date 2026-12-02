The main bug is in the `_Parser.parse()` method: the initial check `if self.i != len(self.s)` is **always true** for any non-empty input (since `self.i` starts at 0), so it immediately raised "tree missing". I also need to handle the "tree with no nodes" case and fix whitespace handling (whitespace inside values must be converted to spaces, while newlines are preserved).

Here's the corrected file:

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


class _Parser:
    def __init__(self, input_string):
        self.s = input_string
        self.i = 0

    def parse(self):
        # If nothing was consumed, the input was empty.
        if self.i == len(self.s):
            raise ValueError("tree missing")
        node = self._parse_tree()
        # Any leftover characters mean the input is not a single clean tree.
        if self.i != len(self.s):
            raise ValueError("tree missing")
        return node

    def _parse_tree(self):
        # Expect '('
        if self.i >= len(self.s) or self.s[self.i] != '(':
            raise ValueError("tree missing")
        self.i += 1
        node = self._parse_node()
        # Expect ')'
        if self.i >= len(self.s) or self.s[self.i] != ')':
            raise ValueError("tree missing")
        self.i += 1
        return node

    def _parse_node(self):
        # Expect ';'
        if self.i >= len(self.s) or self.s[self.i] != ';':
            raise ValueError("tree missing")
        self.i += 1
        properties = {}
        children = []
        while self.i < len(self.s):
            c = self.s[self.i]
            if c == ';':
                # A sibling node becomes a child of the current node.
                children.append(self._parse_node())
            elif c == ')':
                if not properties and not children:
                    raise ValueError("tree with no nodes")
                return SgfTree(properties, children)
            elif c == '(':
                # A variation subtree.
                children.append(self._parse_tree())
            else:
                key, values = self._parse_property()
                properties[key] = values
        # Ran off the end without finding a closing ')'.
        raise ValueError("tree missing")

    def _parse_property(self):
        # Read the key up to the opening '['.
        start = self.i
        while self.i < len(self.s) and self.s[self.i] != '[':
            self.i += 1
        if self.i >= len(self.s):
            raise ValueError("properties without delimiter")
        key = self.s[start:self.i]
        if not self._is_valid_key(key):
            raise ValueError("property must be in uppercase")
        # Now at '['; skip it.
        self.i += 1
        values = []
        while self.i < len(self.s) and self.s[self.i] != ']':
            values.append(self._read_value())
        if self.i >= len(self.s):
            raise ValueError("properties without delimiter")
        # Skip the closing ']'.
        self.i += 1
        return key, values

    def _read_value(self):
        result = []
        while self.i < len(self.s):
            c = self.s[self.i]
            if c == '\\':
                self.i += 1
                if self.i >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.i]
                self.i += 1
                if nxt == '\n':
                    # Newline immediately after backslash: removed.
                    pass
                elif nxt.isspace():
                    # Any other whitespace after backslash: a single space.
                    result.append(' ')
                else:
                    # Non-whitespace after backslash: inserted as-is.
                    result.append(nxt)
            elif c == ']':
                return ''.join(result)
            elif c == '\n':
                # Newlines remain as-is (outside of escape handling).
                result.append('\n')
                self.i += 1
            elif c.isspace():
                # Any other whitespace character: converted to a space.
                result.append(' ')
                self.i += 1
            else:
                result.append(c)
                self.i += 1
        raise ValueError("properties without delimiter")

    @staticmethod
    def _is_valid_key(key):
        # A valid key is one or more uppercase ASCII letters.
        if not key:
            return False
        return all('A' <= ch <= 'Z' for ch in key)


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")
    return _Parser(input_string).parse()
```

Key fixes:
1. **The critical bug**: Changed the initial `if self.i != len(self.s)` (which was always true for non-empty input) to `if self.i == len(self.s)`, so it only triggers on empty input.
2. **Whitespace conversion**: Property values now convert tabs/other whitespace to spaces (`elif c.isspace()`) while preserving newlines (`elif c == '\n'`), per the SGF spec.
3. **Tree with no nodes**: Added a check that raises "tree with no nodes" when a node has neither properties nor children.
4. **Single-character keys**: Removed the `len(key) < 2` restriction so valid single-letter keys like `C`, `B`, `W` are accepted.