Looking at the failures, I can identify two main issues:

1. **`parse_node`'s loop condition**: It stopped at `(` and `)` but not at `;`. Since `;` introduces a new node (or a shorthand child), the loop must stop there too.
2. **`parse_subtree` didn't handle shorthand children**: In SGF, a single child can be denoted by `;` directly (without parentheses), e.g. `(;A[B];B[C])`. My code only handled `(` children.

Let me fix both:

path/to/sgf_parsing.py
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

    node, _ = parse_subtree(input_string, 1)
    return node


def parse_subtree(s, pos):
    node, pos = parse_node(s, pos)

    children = []
    while pos < len(s) and s[pos] != ')':
        if s[pos] == '(':
            child, pos = parse_subtree(s, pos + 1)
            children.append(child)
        elif s[pos] == ';':
            child, pos = parse_node(s, pos)
            children.append(child)
        else:
            raise ValueError("tree missing")

    if pos < len(s) and s[pos] == ')':
        pos += 1
    else:
        raise ValueError("tree missing")

    return node, pos


def parse_node(s, pos):
    if pos >= len(s) or s[pos] != ';':
        raise ValueError("tree with no nodes")

    pos += 1
    properties = {}

    while pos < len(s) and s[pos] not in ';()':
        key, pos = parse_key(s, pos)
        values, pos = parse_values(s, pos)
        if key in properties:
            raise ValueError("duplicate key")
        properties[key] = values

    return SgfTree(properties), pos


def parse_key(s, pos):
    key_start = pos
    while pos < len(s) and s[pos].isalpha():
        pos += 1

    key = s[key_start:pos]
    if not key:
        raise ValueError("properties without delimiter")
    if not key.isupper():
        raise ValueError("property must be in uppercase")

    return key, pos


def parse_values(s, pos):
    values = []
    while pos < len(s) and s[pos] == '[':
        value, pos = parse_value(s, pos + 1)
        values.append(value)

    if not values:
        raise ValueError("properties without delimiter")

    return values, pos


def parse_value(s, pos):
    result = []
    while pos < len(s) and s[pos] != ']':
        c = s[pos]
        if c == '\\':
            if pos + 1 < len(s):
                nxt = s[pos + 1]
                if nxt == '\n':
                    pos += 2
                elif nxt.isspace():
                    result.append(' ')
                    pos += 2
                else:
                    result.append(nxt)
                    pos += 2
            else:
                pos += 1
        elif c == '\n':
            result.append(c)
            pos += 1
        elif c.isspace():
            result.append(' ')
            pos += 1
        else:
            result.append(c)
            pos += 1

    if pos >= len(s) or s[pos] != ']':
        raise ValueError("properties without delimiter")
    pos += 1  # skip ']'

    return ''.join(result), pos
```

**Key changes:**
- `parse_node` loop condition changed from `s[pos] not in '()'` to `s[pos] not in ';()'`, so property parsing stops correctly at `;` (new node), `(` (child), and `)` (end of tree).
- `parse_subtree` now handles both `(` (variation children) and `;` (shorthand single child) to build the child list, rather than requiring every child to be wrapped in parentheses.