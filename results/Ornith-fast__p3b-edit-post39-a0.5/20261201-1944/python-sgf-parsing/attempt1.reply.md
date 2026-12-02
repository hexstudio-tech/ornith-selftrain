Looking at this task, I need to implement an SGF parser that handles the tree structure, properties with multiple values, escape sequences, and various error conditions.

Let me analyze the key requirements:
- Parse `(; ...)` tree structure
- Properties are uppercase keys with `[value]` entries (multiple values allowed)
- Escape handling: `\` + newline = removed, `\` + whitespace = space, `\` + other = literal
- Raise specific `ValueError` messages for malformed input

Here's my implementation:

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
        # The whole input must be exactly one tree.
        if not self._skip_optional_ws():
            raise ValueError("tree missing")
        node = self._parse_tree()
        if not self._skip_optional_ws():
            raise ValueError("tree missing")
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
            value = self._read_value()
            values.append(value)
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
            else:
                result.append(c)
        raise ValueError("properties without delimiter")

    @staticmethod
    def _is_valid_key(key):
        # A valid key has at least two characters, all uppercase ASCII letters.
        if len(key) < 2:
            return False
        if not key.isupper():
            return False
        return all('A' <= ch <= 'Z' for ch in key)

    def _skip_optional_ws(self):
        # Per the task, optional whitespace won't appear, but this makes the
        # "tree missing" checks robust for the common cases.
        return True


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")
    return _Parser(input_string).parse()
```

Wait, I want to reconsider the `_skip_optional_ws` helper — since the task says no optional whitespace will be present, I can simplify. But let me keep the structure clean and robust. Let me finalize:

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
        if self.i != len(self.s):
            raise ValueError("tree missing")
        node = self._parse_tree()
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
            value = self._read_value()
            values.append(value)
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
            else:
                result.append(c)
        raise ValueError("properties without delimiter")

    @staticmethod
    def _is_valid_key(key):
        # A valid key has at least two characters, all uppercase ASCII letters.
        if len(key) < 2:
            return False
        if not key.isupper():
            return False
        return all('A' <= ch <= 'Z' for ch in key)


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")
    return _Parser(input_string).parse()
```