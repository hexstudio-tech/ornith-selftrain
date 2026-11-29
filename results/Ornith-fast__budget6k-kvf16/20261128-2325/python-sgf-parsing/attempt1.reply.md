Looking at this task, I need to implement an SGF parser that handles the tree structure, properties with multiple values, escape sequences, and proper error handling.

Let me analyze the format:
- `(` starts a node with children
- `;` starts a node with properties
- `KEY[value]` is a property
- `)` ends a node's children
- Escape handling with `\` for newlines/whitespace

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


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")

    text = input_string
    n = len(text)
    pos = 0

    def parse_tree():
        nonlocal pos
        if pos >= n or text[pos] != '(':
            raise ValueError("tree missing")
        pos += 1  # consume '('

        if pos >= n or text[pos] != ';':
            raise ValueError("tree with no nodes")

        root = parse_node()

        children = []
        while pos < n and text[pos] == '(':
            children.append(parse_tree())

        if pos >= n or text[pos] != ')':
            raise ValueError("tree missing")
        pos += 1  # consume ')'

        return SgfTree(properties=root, children=children)

    def parse_node():
        nonlocal pos
        # pos currently at ';'
        pos += 1  # consume ';'

        properties = {}
        while pos < n and text[pos] not in ';)':
            key, value = parse_property()
            properties.setdefault(key, []).append(value)

        if not properties:
            raise ValueError("tree with no nodes")

        return properties

    def parse_property():
        nonlocal pos
        start = pos
        while pos < n and text[pos].isalpha():
            pos += 1
        key = text[start:pos]

        if not key or not key.isupper():
            raise ValueError("property must be in uppercase")

        if pos >= n or text[pos] != '[':
            raise ValueError("properties without delimiter")
        pos += 1  # consume '['

        chars = []
        while pos < n and text[pos] != ']':
            c = text[pos]
            if c == '\\':
                pos += 1
                if pos >= n:
                    raise ValueError("properties without delimiter")
                c = text[pos]
                if c == '\n':
                    # newline after backslash is removed
                    pos += 1
                    continue
                elif c.isspace():
                    # whitespace after backslash -> single space
                    pos += 1
                    chars.append(' ')
                else:
                    # insert escape character as-is
                    pos += 1
                    chars.append(c)
            else:
                pos += 1
                if c == '\n':
                    chars.append('\n')
                elif c.isspace():
                    chars.append(' ')
                else:
                    chars.append(c)

        if pos >= n or text[pos] != ']':
            raise ValueError("properties without delimiter")
        pos += 1  # consume ']'

        return key, ''.join(chars)

    return parse_tree()
```

**Key design decisions:**

1. **Error precedence**: I check for `(` first (→ "tree missing"), then `;` (→ "tree with no nodes"), then property delimiters.

2. **Empty node handling**: `(;)` produces an empty property dict, which raises "tree with no nodes" — matching the requirement that a node must have at least one property.

3. **Key validation**: I read all alphabetic characters as the key, then check `key.isupper()`. This catches both lowercase keys (`b`, `ff`) and empty keys.

4. **Escape processing** (in `parse_property`):
   - `\` followed by `\n` → newline removed entirely
   - `\` followed by other whitespace → single space
   - `\` followed by non-whitespace → character inserted as-is
   - Regular `\n` → kept as newline
   - Regular whitespace → converted to space
   - Other characters → kept as-is

5. **Multiple values**: `properties.setdefault(key, []).append(value)` accumulates values per key into a list.