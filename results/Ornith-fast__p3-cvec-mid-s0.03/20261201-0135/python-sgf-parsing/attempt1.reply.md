Looking at this task, I need to implement an SGF parser that:
1. Parses the tree structure with nested nodes and children
2. Handles multiple values per key
3. Properly processes the SGF Text type (escapes, whitespace, newlines)
4. Raises `ValueError` with the specified messages for malformed input

Let me trace through the key logic:
- `parse_tree`: expects `(...)`, validates node presence
- `parse_node`: expects `;`, parses properties until `;`, `(`, or `)`
- `parse_key`: requires uppercase letters
- `parse_value`: requires `[...]` delimiters
- `parse_text`: handles escape sequences per SGF rules

```python
path/sgf_parsing.py
```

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
    length = len(text)
    index = 0

    def parse_tree():
        nonlocal index
        if index >= length or text[index] != '(':
            raise ValueError("tree missing")
        index += 1  # consume '('

        if index >= length or text[index] == ')':
            raise ValueError("tree with no nodes")

        node = parse_node()

        children = []
        while index < length:
            if text[index] == '(':
                children.append(parse_tree())
            elif text[index] == ';':
                children.append(parse_node())
            else:
                raise ValueError("tree missing")

        if index >= length or text[index] != ')':
            raise ValueError("tree missing")
        index += 1  # consume ')'

        node.children = children
        return node

    def parse_node():
        nonlocal index
        if index >= length or text[index] != ';':
            raise ValueError("property must be in uppercase")
        index += 1  # consume ';'

        properties = {}
        while index < length:
            c = text[index]
            if c == ';' or c == '(' or c == ')':
                break

            key = parse_key()
            value = parse_value()

            if key in properties:
                properties[key].append(value)
            else:
                properties[key] = [value]

        return SgfTree(properties)

    def parse_key():
        nonlocal index
        if index >= length or not text[index].isupper():
            raise ValueError("property must be in uppercase")
        key = ''
        while index < length and text[index].isupper():
            key += text[index]
            index += 1
        return key

    def parse_value():
        nonlocal index
        if index >= length or text[index] != '[':
            raise ValueError("properties without delimiter")
        index += 1  # consume '['

        value = parse_text()

        if index >= length or text[index] != ']':
            raise ValueError("properties without delimiter")
        index += 1  # consume ']'

        return value

    def parse_text():
        nonlocal index
        result = ''
        while index < length and text[index] != ']':
            char = text[index]
            if char == '\\':
                index += 1  # consume the backslash
                if index >= length:
                    raise ValueError("properties without delimiter")
                nxt = text[index]
                if nxt == '\n':
                    # newline immediately after backslash is removed
                    index += 1
                elif nxt.isspace():
                    result += ' '
                    index += 1
                else:
                    result += nxt
                    index += 1
            else:
                if char == '\n':
                    result += char
                    index += 1
                elif char.isspace():
                    result += ' '
                    index += 1
                else:
                    result += char
                    index += 1
        return result

    return parse_tree()
```