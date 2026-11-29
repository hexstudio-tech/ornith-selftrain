Looking at this task, I need to implement an SGF parser that:
1. Parses the tree structure (parentheses for nodes, `;` for node separation)
2. Parses properties (uppercase keys with bracketed values)
3. Handles the SGF Text type (escapes, whitespace conversion, line continuation)
4. Raises appropriate `ValueError`s for malformed input

Let me trace through the structure and implement a recursive descent parser.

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
    if not input_string:
        raise ValueError("tree missing")

    if input_string[0] != '(':
        raise ValueError("tree missing")

    tree, index = parse_tree(input_string, 0)

    if index != len(input_string):
        raise ValueError("tree missing")

    return tree


def parse_tree(s, index):
    # s[index] == '('
    index += 1  # skip '('

    # A tree must start with a node (';')
    if index >= len(s):
        raise ValueError("tree missing")
    if s[index] != ';':
        if s[index] == ')':
            raise ValueError("tree with no nodes")
        raise ValueError("tree missing")

    tree, index = parse_node(s, index)

    # Expect closing ')'
    if index >= len(s) or s[index] != ')':
        raise ValueError("tree missing")
    index += 1  # skip ')'

    return tree, index


def parse_node(s, index):
    # s[index] == ';'
    index += 1  # skip ';'

    properties, index = parse_properties(s, index)

    children = []
    while index < len(s):
        c = s[index]
        if c == ';':
            child, index = parse_node(s, index)
            children.append(child)
        elif c == '(':
            child, index = parse_tree(s, index)
            children.append(child)
        else:
            break

    return SgfTree(properties, children), index


def parse_properties(s, index):
    properties = {}

    while index < len(s):
        c = s[index]
        if c == ';' or c == ')' or c == '(':
            break

        # Read the property key (uppercase letters)
        key_start = index
        while index < len(s) and s[index].isupper():
            index += 1
        key = s[key_start:index]

        if key == '':
            # No uppercase letters found for a key
            if index < len(s) and s[index] == '[':
                raise ValueError("properties without delimiter")
            raise ValueError("property must be in uppercase")

        # A property must have a value delimiter '['
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")

        # Parse one or more values
        values = []
        while index < len(s) and s[index] == '[':
            value, index = parse_value(s, index)
            values.append(value)

        if key in properties:
            raise ValueError("duplicate property")

        properties[key] = values

    return properties, index


def parse_value(s, index):
    # s[index] == '['
    index += 1  # skip '['

    chars = []
    while index < len(s) and s[index] != ']':
        c = s[index]
        if c == '\\':
            # Escape character
            index += 1
            if index >= len(s):
                raise ValueError("properties without delimiter")
            nc = s[index]
            if nc == '\n':
                # Newline immediately after backslash is removed (line continuation)
                index += 1
            elif nc.isspace():
                # Other whitespace after backslash becomes a space
                chars.append(' ')
                index += 1
            else:
                # Non-whitespace after backslash is inserted as-is
                chars.append(nc)
                index += 1
        else:
            if c == '\n':
                chars.append('\n')
            elif c.isspace():
                chars.append(' ')
            else:
                chars.append(c)
            index += 1

    # Now s[index] should be ']'
    if index >= len(s) or s[index] != ']':
        raise ValueError("properties without delimiter")
    index += 1  # skip ']'

    return ''.join(chars), index
```