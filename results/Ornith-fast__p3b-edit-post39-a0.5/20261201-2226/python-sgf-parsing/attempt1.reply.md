Looking at this task, I need to implement an SGF parser that handles the tree structure, properties with multiple values, escape sequences, and raises appropriate `ValueError` exceptions.

Let me trace through the format:
- Trees are `(node (child)... )` where bare `;node`s form child chains and `(...)` create siblings
- Properties are `KEY[VALUE][VALUE]...` with uppercase keys
- Values support escape sequences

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
    if not input_string or input_string[0] != '(':
        raise ValueError("tree missing")
    tree, i = _parse_tree(input_string, 0)
    if i != len(input_string):
        raise ValueError("tree missing")
    return tree


def _parse_tree(s, i):
    # s[i] == '('
    i += 1
    if i >= len(s) or s[i] != ';':
        raise ValueError("tree with no nodes")
    root, i = _parse_node(s, i)
    current = root
    while i < len(s):
        c = s[i]
        if c == ';':
            new_node, i = _parse_node(s, i)
            current.children.append(new_node)
            current = new_node
        elif c == '(':
            child, i = _parse_tree(s, i)
            root.children.append(child)
        elif c == ')':
            i += 1
            break
        else:
            raise ValueError("tree missing")
    return root, i


def _parse_node(s, i):
    # s[i] == ';'
    i += 1
    properties = {}
    while i < len(s) and s[i] not in ';()':
        key = ''
        while i < len(s) and s[i] != '[':
            key += s[i]
            i += 1
        if i >= len(s) or s[i] != '[':
            raise ValueError("properties without delimiter")
        if not key:
            raise ValueError("properties without delimiter")
        if not key.isupper():
            raise ValueError("property must be in uppercase")
        values = []
        while i < len(s) and s[i] == '[':
            value, i = _parse_value(s, i)
            values.append(value)
        if key in properties:
            raise ValueError("duplicated key")
        properties[key] = values
    return SgfTree(properties=properties), i


def _parse_value(s, i):
    # s[i] == '['
    i += 1
    value = ''
    while i < len(s) and s[i] != ']':
        c = s[i]
        if c == '\\':
            i += 1
            if i >= len(s):
                raise ValueError("properties without delimiter")
            nc = s[i]
            if nc == '\n':
                pass
            elif nc.isspace():
                value += ' '
            else:
                value += nc
            i += 1
        else:
            if c == '\n':
                value += '\n'
            elif c.isspace():
                value += ' '
            else:
                value += c
            i += 1
    # s[i] == ']'
    i += 1
    return value, i
```

**Explanation of the implementation:**

- **`parse`**: Validates the input starts with `(` (otherwise `tree missing`), parses the tree, and checks that the entire string was consumed (otherwise `tree missing`).

- **`_parse_tree`**: Handles the group `( ... )`. The first `;` starts the root node. Subsequent bare `;node`s become children of the previous node (forming a chain), while `(...)` become children of the root. An empty group (no `;`) raises `tree with no nodes`.

- **`_parse_node`**: Parses `;KEY[VALUE]...`. A key with no following `[` raises `properties without delimiter`; a `[` with no preceding key raises the same. Keys must be uppercase (`property must be in uppercase`).

- **`_parse_value`**: Implements the SGF Text type rules — backslash escapes (newline removed, other whitespace → space, non-whitespace inserted as-is), literal whitespace → space, literal newline preserved.