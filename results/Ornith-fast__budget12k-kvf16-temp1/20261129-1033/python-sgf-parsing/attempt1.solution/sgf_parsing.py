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
    def __init__(self, s):
        self.s = s
        self.i = 0

    def _peek(self):
        if self.i < len(self.s):
            return self.s[self.i]
        return None

    def _expect(self, char):
        if self._peek() != char:
            raise ValueError(f"expected {char!r} but found {self._peek()!r}")
        self.i += 1

    def parse(self):
        if not self.s:
            raise ValueError("tree missing")
        if self.s[0] != '(':
            raise ValueError("tree missing")
        return self._parse_tree()

    def _parse_tree(self):
        self._expect('(')
        root = self._parse_node()
        current = root
        while True:
            c = self._peek()
            if c is None:
                raise ValueError("tree missing")
            if c == ')':
                self._expect(')')
                break
            if c == ';':
                child = self._parse_node()
                current.children.append(child)
                current = child
            elif c == '(':
                child_tree = self._parse_tree()
                current.children.append(child_tree)
            else:
                raise ValueError("tree missing")
        return root

    def _parse_node(self):
        self._expect(';')
        properties = {}
        while True:
            c = self._peek()
            if c is None or c == ')' or c == '(' or c == ';':
                break
            key, value = self._parse_property()
            if len(key) < 2:
                raise ValueError("property must be in uppercase")
            if not all(ch.isupper() for ch in key):
                raise ValueError("property must be in uppercase")
            properties.setdefault(key, []).append(value)
        return SgfTree(properties)

    def _parse_property(self):
        start = self.i
        while self._peek() is not None and self._peek().isupper():
            self.i += 1
        key = self.s[start:self.i]
        if key == '':
            raise ValueError("property must be in uppercase")
        self._expect('[')
        value = self._parse_value()
        self._expect(']')
        return key, value

    def _parse_value(self):
        out = []
        while True:
            c = self._peek()
            if c is None or c == ']':
                break
            if c == '\\':
                self.i += 1
                esc = self._peek()
                if esc is None:
                    raise ValueError("properties without delimiter")
                if esc == '\n':
                    self.i += 1
                elif esc.isspace():
                    out.append(' ')
                    self.i += 1
                else:
                    out.append(esc)
                    self.i += 1
            else:
                if c == '\n':
                    out.append('\n')
                elif c.isspace():
                    out.append(' ')
                else:
                    out.append(c)
                self.i += 1
        return ''.join(out)


def parse(input_string):
    return _Parser(input_string).parse()
