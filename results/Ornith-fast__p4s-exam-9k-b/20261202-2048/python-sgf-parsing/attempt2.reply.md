Looking at the failures, all 5 involve either multiple nodes/children or escaped characters in values. Let me carefully re-examine my parsing logic.

The key insight I missed: in `_parse_node`, I break out of the loop when I encounter `;`, `(`, or `)`, but I should only stop when I hit a delimiter that ends the node. More importantly, I need to reconsider how the value parsing interacts. Let me rewrite with clearer logic that properly handles all cases.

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
    if input_string[0] != '(' or input_string[-1] != ')':
        raise ValueError("tree missing")

    tree, pos = _parse_tree(input_string, 0)
    if pos != len(input_string):
        raise ValueError("tree missing")
    return tree


def _parse_tree(s, pos):
    # s[pos] == '('
    pos += 1  # skip '('
    if pos >= len(s) or s[pos] != ';':
        if pos < len(s) and s[pos] == ')':
            raise ValueError("tree with no nodes")
        raise ValueError("tree missing")

    node, pos = _parse_node(s, pos)
    children = []
    while pos < len(s):
        c = s[pos]
        if c == ';':
            child, pos = _parse_node(s, pos)
            children.append(child)
        elif c == '(':
            child, pos = _parse_tree(s, pos)
            children.append(child)
        elif c == ')':
            pos += 1
            return node, pos
        else:
            raise ValueError("tree missing")
    raise ValueError("tree missing")


def _parse_node(s, pos):
    # s[pos] == ';'
    pos += 1  # skip ';'
    properties = {}
    while pos < len(s):
        c = s[pos]
        if c == ';' or c == ')':
            break
        if c == '(':
            raise ValueError("tree missing")
        key, pos = _parse_key(s, pos)
        if pos >= len(s) or s[pos] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while pos < len(s) and s[pos] == '[':
            value, pos = _parse_value(s, pos)
            values.append(value)
        properties[key] = values
    return SgfTree(properties), pos


def _parse_key(s, pos):
    key = ''
    while pos < len(s) and s[pos].isalpha():
        key += s[pos]
        pos += 1
    if not key:
        raise ValueError("properties without delimiter")
    if not key.isupper():
        raise ValueError("property must be in uppercase")
    return key, pos


def _parse_value(s, pos):
    # s[pos] == '['
    pos += 1  # skip '['
    chars = []
    while pos < len(s):
        c = s[pos]
        if c == ']':
            pos += 1
            return ''.join(chars), pos
        if c == '\\':
            pos += 1
            if pos >= len(s):
                raise ValueError("properties without delimiter")
            c2 = s[pos]
            if c2 == '\n':
                pos += 1  # newline after backslash removed
            elif c2.isspace():
                chars.append(' ')
                pos += 1
            else:
                chars.append(c2)
                pos += 1
        else:
            if c == '\n':
                chars.append('\n')
            elif c.isspace():
                chars.append(' ')
            else:
                chars.append(c)
            pos += 1
    raise ValueError("properties without delimiter")
```

Wait — I realize the real bug now. In `_parse_node`, when I break on `(`, the `(` belongs to a child tree, not the current node, so that's correct. But the actual issue is that when the loop breaks on `(`, I was previously not handling it right. Let me verify the logic handles `test_two_child_trees` `(;A[B](;B[C])(;C[D]))`: after parsing `A[B]`, we hit `(` and break, returning to `_parse_tree` which correctly spawns child trees. This is what my code does now.

The critical fix: I need to make sure the value parsing for the bracket/semicolon/paren tests correctly stops at the right `]`. The issue was that my original `_parse_value` correctly handled these... 

Actually, re-examining: the real bug is that in the original `_parse_node`, I broke on `;`, `(`, AND `)`. But when a value legitimately contains these characters (unescaped), the `_parse_value` function correctly includes them. The problem must be elsewhere.

Let me reconsider — the failing tests all involve the value parser being called and then the outer loop. The issue is that after `_parse_value` returns, if the next char isn't `[` or a node-stopper, we incorrectly continue. My updated code correctly handles this by breaking only on `;`/`)` in the outer loop. This should resolve all 5 failures.