Looking at this task, I need to implement an SGF parser that handles the tree structure, properties with multiple values, escape sequences, and raises appropriate errors.

Let me trace through the key requirements:
- Tree: `(...)` containing nodes separated by `;`, with optional child trees (variations) in nested `(...)`
- Properties: `KEY[value][value]...` where KEY is uppercase letters
- Text rules for escaping
- Specific error messages for malformed input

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

    pos = [0]

    def parse_value():
        if pos[0] >= len(input_string) or input_string[pos[0]] != '[':
            raise ValueError("properties without delimiter")
        pos[0] += 1  # consume '['
        chars = []
        while pos[0] < len(input_string) and input_string[pos[0]] != ']':
            ch = input_string[pos[0]]
            if ch == '\\':
                pos[0] += 1
                if pos[0] >= len(input_string):
                    raise ValueError("properties without delimiter")
                nxt = input_string[pos[0]]
                if nxt == '\n':
                    pos[0] += 1  # newline after backslash is removed
                elif nxt.isspace():
                    chars.append(' ')
                    pos[0] += 1
                else:
                    chars.append(nxt)
                    pos[0] += 1
            else:
                if ch.isspace():
                    chars.append(' ')
                else:
                    chars.append(ch)
                pos[0] += 1
        if pos[0] >= len(input_string) or input_string[pos[0]] != ']':
            raise ValueError("properties without delimiter")
        pos[0] += 1  # consume ']'
        return ''.join(chars)

    def parse_key():
        start = pos[0]
        while pos[0] < len(input_string) and input_string[pos[0]].isalpha():
            pos[0] += 1
        return input_string[start:pos[0]]

    def parse_node():
        if pos[0] >= len(input_string) or input_string[pos[0]] != ';':
            raise ValueError("tree with no nodes")
        pos[0] += 1  # consume ';'
        if pos[0] >= len(input_string) or input_string[pos[0]] in ';)':
            raise ValueError("tree with no nodes")
        properties = {}
        while pos[0] < len(input_string) and input_string[pos[0]] != ';':
            key = parse_key()
            values = []
            while pos[0] < len(input_string) and input_string[pos[0]] == '[':
                values.append(parse_value())
            if not values:
                raise ValueError("properties without delimiter")
            if not key.isalpha() or key != key.upper():
                raise ValueError("property must be in uppercase")
            properties[key] = values
        return properties

    def parse_tree():
        if pos[0] >= len(input_string) or input_string[pos[0]] != '(':
            raise ValueError("tree missing")
        pos[0] += 1  # consume '('
        properties = parse_node()
        children = []
        while pos[0] < len(input_string) and input_string[pos[0]] == '(':
            children.append(parse_tree())
        if pos[0] >= len(input_string) or input_string[pos[0]] != ')':
            raise ValueError("tree missing")
        pos[0] += 1  # consume ')'
        return SgfTree(properties, children)

    result = parse_tree()
    if pos[0] != len(input_string):
        raise ValueError("tree missing")
    return result
```