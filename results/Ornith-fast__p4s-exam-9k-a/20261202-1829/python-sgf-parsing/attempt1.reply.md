Looking at this task, I need to implement an SGF parser that handles tree structures, properties with multiple values, escape sequences, and raises appropriate errors.

Let me trace through the grammar and edge cases carefully:
- Tree: `(` one-or-more-nodes (child-trees)* `)`
- Node: `;` zero-or-more-properties
- Property: `KEY[value][value]...`

Key error distinctions: `()` → "tree with no nodes", `;node`/empty → "tree missing", missing `[`/duplicate keys → "properties without delimiter", lowercase/non-alpha keys → "property must be in uppercase".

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

    length = len(input_string)
    index = 0

    def parse_tree():
        nonlocal index
        if input_string[index] != '(':
            raise ValueError("tree missing")
        index += 1  # consume '('

        node = parse_node()

        children = []
        while index < length and input_string[index] == '(':
            children.append(parse_tree())

        if index >= length or input_string[index] != ')':
            raise ValueError("tree missing")
        index += 1  # consume ')'

        return SgfTree(node.properties, children)

    def parse_node():
        nonlocal index
        if index >= length or input_string[index] != ';':
            if index < length and input_string[index] == ')':
                raise ValueError("tree with no nodes")
            raise ValueError("tree missing")
        index += 1  # consume ';'

        properties = {}
        while index < length and input_string[index] not in ');(':
            key, value = parse_property()
            if key in properties:
                raise ValueError("properties without delimiter")
            properties[key] = value

        if not properties:
            raise ValueError("properties without delimiter")

        return SgfTree(properties)

    def parse_property():
        nonlocal index
        key_start = index
        while index < length and input_string[index].isalpha():
            index += 1
        key = input_string[key_start:index]

        if not key or not key.isupper():
            raise ValueError("property must be in uppercase")

        if index >= length or input_string[index] != '[':
            raise ValueError("properties without delimiter")
        index += 1  # consume '['

        value_chars = []
        while index < length and input_string[index] != ']':
            if input_string[index] == '\\':
                index += 1
                if index >= length:
                    raise ValueError("properties without delimiter")
                char = input_string[index]
                if char == '\n':
                    pass  # newline after backslash is removed
                elif char.isspace():
                    value_chars.append(' ')
                else:
                    value_chars.append(char)
                index += 1
            else:
                char = input_string[index]
                value_chars.append(' ' if char.isspace() else char)
                index += 1

        if index >= length or input_string[index] != ']':
            raise ValueError("properties without delimiter")
        index += 1  # consume ']'

        return key, value_chars

    tree = parse_tree()

    if index != length:
        raise ValueError("tree missing")

    return tree
```