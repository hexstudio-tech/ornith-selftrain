The tests are failing because my `parse_node` loop is not correctly handling the whitespace-to-space conversion. The key issue is that when I encounter a character that is not `;`, `(`, `[`, or `]`, I need to check if it's whitespace and convert to space, but the current logic raises an error for whitespace.

Let me fix the `parse_node` method to handle whitespace conversion properly.

The core issue: In `parse_node`, I need to handle whitespace characters by converting them to spaces, not raising an error. Only non-whitespace, non-delimiter characters should raise "property must be in uppercase".

Let me rewrite:

```python
class _Parser:
    def __init__(self, input_string):
        self.s = input_string
        self.pos = 0
        self.n = len(input_string)

    def parse(self):
        if self.pos >= self.n or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1
        if self.pos >= self.n or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        node = self.parse_node()
        if self.pos >= self.n or self.s[self.pos] != ')':
            raise ValueError("tree missing")
        self.pos += 1
        if self.pos != self.n:
            raise ValueError("tree missing")
        return node

    def parse_node(self):
        self.pos += 1  # consume ';'
        properties = {}
        children = []
        while self.pos < self.n:
            c = self.s[self.pos]
            if c == ';':
                self.pos += 1
                children.append(self.parse_node())
            elif c == '(':
                self.pos += 1
                children.append(self.parse_node())
                if self.pos >= self.n or self.s[self.pos] != ')':
                    raise ValueError("tree missing")
                self.pos += 1
            elif c == '[':
                key = self.parse_key()
                values = []
                while self.pos < self.n and self.s[self.pos] == '[':
                    values.append(self.parse_value())
                if not values:
                    raise ValueError("properties without delimiter")
                if key in properties:
                    raise ValueError("duplicate keys")
                properties[key] = values
            elif c == ']':
                raise ValueError("properties without delimiter")
            elif c.isspace():
                chars = [c]
                self.pos += 1
                while self.pos < self.n and self.s[self.pos].isspace():
                    chars.append(self.s[self.pos])
                    self.pos += 1
                # collapse whitespace run to single space
                properties  # placeholder
            else:
                raise ValueError("property must be in uppercase")
```

Wait, I need to handle the whitespace run properly. Let me restructure.

For whitespace in parse_node:
```python
elif c in ' \t\r\f\v':
    chars = [' ']
    self.pos += 1
    while self.pos < self.n and self.s[self.pos] in ' \t\r\f\v':
        chars.append(' ')
        self.pos += 1
    self.s = ''.join([self.s[:start_run] + ' ' + ...])
```

Actually, let me just replace the run with a single space directly.

```python
elif c in ' \t\r\f\v':
    run_start = self.pos
    self.pos += 1
    while self.pos < self.n and self.s[self.pos] in ' \t\r\f\v':
        self.pos += 1
    self.s = self.s[:run_start] + ' ' + self.s[self.pos:]
    self.n = len(self.s)
    self.pos = run_start + 1
```

This is cleaner. Let me put it all together.

Actually, I realize I should keep it simple and just handle the whitespace case. Let me write the final version.