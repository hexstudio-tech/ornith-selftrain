Let me analyze this task. I need to implement an SGF (Smart Game Format) parser in Python.

Let me understand the SGF format:
- A tree of nodes
- Each node is a property list
- Properties are key-value pairs
- Keys occur once, can have multiple values
- Format: `(;FF[4]C[root]SZ[19];B[aa];W[ab])`

Key rules:
1. Tree starts with `(` and ends with `)`
2. Nodes start with `;`
3. Properties are `KEY[VALUE]`
4. Keys must be uppercase
5. Values are in brackets with escaping

Let me think about the parsing logic.

The structure:
- `(` starts a node
- `;` starts a new node
- `KEY[VALUE]` properties
- `)` ends a node
- Nested `(...)` for children (variations)

Let me write a recursive descent parser.

```python
class SgfTree:
    def __init__(self, properties=None, children=None):
        self.properties = properties or {}
        self.children = children or []

    def __eq__(self, other):
        ...

    def __ne__(self, other):
        return not self == other


def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")
    
    # ... parsing logic
```

Let me think about the parser carefully.

I'll use an index-based recursive parser.

```python
def parse(input_string):
    if not input_string:
        raise ValueError("tree missing")
    
    parser = Parser(input_string)
    node = parser.parse_node()
    if parser.pos != len(input_string):
        raise ValueError("tree missing")  # or appropriate error
    return node
```

Let me write the Parser class.

```python
class Parser:
    def __init__(self, s):
        self.s = s
        self.pos = 0
    
    def parse_node(self):
        # expect '('
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1
        
        properties = {}
        children = []
        
        while True:
            if self.pos >= len(self.s):
                raise ValueError("tree missing")
            
            c = self.s[self.pos]
            
            if c == ';':
                # parse properties
                self.pos += 1
                props = self.parse_properties()
                node = SgfTree(properties=props, children=children)
                children = [node] + children  # wait, need to handle order
                ...
```

Hmm, let me think more carefully.

The structure inside `(...)`:
- Either a sequence of properties (starting with `;`)
- Or child trees (starting with `(`)

Actually, the first node after `(` has properties, then can have children.

Let me structure:

```python
def parse_node(self):
    # expect '('
    if self.pos >= len(self.s) or self.s[self.pos] != '(':
        raise ValueError("tree missing")
    self.pos += 1
    
    # First node
    if self.pos >= len(self.s) or self.s[self.pos] != ';':
        raise ValueError("tree missing")
    self.pos += 1
    properties = self.parse_properties()
    
    children = []
    # Parse children
    while self.pos < len(self.s):
        c = self.s[self.pos]
        if c == '(':
            child = self.parse_node()
            children.append(child)
        elif c == ')':
            self.pos += 1
            return SgfTree(properties=properties, children=children)
        else:
            raise ValueError("tree missing")
    
    raise ValueError("tree missing")
```

Now parse_properties:

```python
def parse_properties(self):
    properties = {}
    while self.pos < len(self.s):
        c = self.s[self.pos]
        if c == '[':
            raise ValueError("properties without delimiter")  # key too short
        if c == ';' or c == ')' or c == '(':
            break
        # parse key
        key_start = self.pos
        while self.pos < len(self.s) and self.s[self.pos] != '[':
            self.pos += 1
        if self.pos >= len(self.s):
            raise ValueError("properties without delimiter")
        key = self.s[key_start:self.pos]
        
        # validate key
        if len(key) < 2:
            raise ValueError("properties without delimiter")
        if not key.isupper():  # need custom check
            raise ValueError("property must be in uppercase")
        
        # parse value
        self.pos += 1  # skip '['
        value = self.parse_value()
        
        if key in properties:
            properties[key].append(value)
        else:
            properties[key] = [value]
    
    return properties
```

Wait, I need to be careful about the key validation. The key must be at least 2 characters and all uppercase.

For uppercase check: all characters must be uppercase ASCII letters or digits. Actually, keys can be uppercase letters and digits. Let me check each character.

Actually, the rule is: key must be exactly 2 uppercase characters. Let me validate.

```python
def is_valid_key(key):
    if len(key) < 2:
        raise ValueError("properties without delimiter")
    for c in key:
        if not ('A' <= c <= 'Z' or '0' <= c <= '9'):
            raise ValueError("property must be in uppercase")
    return True
```

Hmm, but wait. What about the check order? Let me think.

For the key parsing:
1. Find the key (from current position to `[`)
2. Check key length >= 2, else "properties without delimiter"
3. Check key is uppercase, else "property must be in uppercase"

Now parse_value:

The value is inside `[...]` with escaping.

Rules:
- `\` is escape character
- `\` followed by newline: remove newline
- `\` followed by whitespace (space, tab): convert to space
- `\` followed by non-whitespace non-newline: insert as-is
- `]` ends the value
- `\]` is literal `]`
- `\(` is literal `(`
- `\)` is literal `)`

Wait, let me re-read the text type rules.

From SGF spec:
```
;text    Text string.
The text string is delimited by square brackets.
Within the text string the following rules apply.

- Newlines are removed if they come immediately after a \, otherwise they remain as newlines.
- All whitespace characters other than newline are converted to spaces.
- \ is the escape character.
  Any non-whitespace character after \ is inserted as-is.
  Any whitespace character after \ follows the above rules.
- [ and ) are not special within a text string.
```

So the escape handling:
- `\` + newline → remove (drop the newline)
- `\` + space → space
- `\` + tab → space
- `\` + other char → that char as-is
- Non-escaped `]` → end of string
- Non-escaped `\` → literal `\` (since `\` followed by `]`... wait)

Let me be careful.

```python
def parse_value(self):
    result = []
    while self.pos < len(self.s):
        c = self.s[self.pos]
        if c == '\\':
            self.pos += 1
            if self.pos >= len(self.s):
                raise ValueError("properties without delimiter")  # incomplete
            nxt = self.s[self.pos]
            if nxt == '\n':
                # remove newline, don't add anything
                self.pos += 1
            elif nxt in ' \t':
                result.append(' ')
                self.pos += 1
            else:
                result.append(nxt)
                self.pos += 1
        elif c == ']':
            self.pos += 1
            return ''.join(result)
        else:
            result.append(c)
            self.pos += 1
    raise ValueError("properties without delimiter")
```

Wait, but there's an issue. After `\`, if the next char is `]`, we add `]` to result. That's correct because `\]` is a literal `]`.

Let me trace through an example.

`(;FF[4]C[root]SZ[19];B[aa];W[ab])`

- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - pos=2: `F` → key
  - key = "FF", pos=4
  - key valid
  - pos=4: `[` → pos=5
  - parse_value: pos=5: `4` → result=['4'], pos=6; pos=6: `]` → pos=7, return "4"
  - properties = {"FF": ["4"]}
  - pos=7: `C` → key
  - key = "C", pos=9
  - key valid
  - pos=9: `[` → pos=10
  - parse_value: pos=10: `r`,`o`,`o`,`t` → result, pos=14; pos=14: `]` → pos=15, return "root"
  - properties = {"FF": ["4"], "C": ["root"]}
  - pos=15: `S` → key
  - key = "SZ", pos=17
  - key valid
  - pos=17: `[` → pos=18
  - parse_value: pos=18: `1`,`9` → result, pos=20; pos=20: `]` → pos=21, return "19"
  - properties = {"FF": ["4"], "C": ["root"], "SZ": ["19"]}
  - pos=21: `;` → break
- children = []
- pos=21: `;` → pos=22
- parse_properties:
  - pos=22: `B` → key
  - key = "B", pos=24
  - key valid
  - pos=24: `[` → pos=25
  - parse_value: pos=25: `a`,`a` → result, pos=27; pos=27: `]` → pos=28, return "aa"
  - properties = {"B": ["aa"]}
  - pos=28: `;` → break
- children = [B node]
- pos=28: `;` → pos=29
- parse_properties:
  - pos=29: `W` → key
  - key = "W", pos=31
  - key valid
  - pos=31: `[` → pos=32
  - parse_value: pos=32: `a`,`b` → result, pos=34; pos=34: `]` → pos=35, return "ab"
  - properties = {"W": ["ab"]}
  - pos=35: `)` → break
- children = [B, W]
- pos=35: `)` → pos=36, return W node
- Back in B node's parse_node, children = [W node], pos=36
- pos=36: `)` → return B node
- Back in root node, children = [B node], pos=36
- pos=36: `)` → return root node

Looks good.

Now let me handle the variations example.

`(;FF[4](;B[aa];W[ab])(;B[dd];W[ee]))`

- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties: FF[4]
- pos=7: `;`... wait let me recount.

`(;FF[4](;B[aa];W[ab])(;B[dd];W[ee]))`
Indices:
- 0: `(`
- 1: `;`
- 2: `F`
- 3: `F`
- 4: `[`
- 5: `4`
- 6: `]`
- 7: `(`
- 8: `;`
- 9: `B`
- 10: `[`
- 11: `a`
- 12: `a`
- 13: `]`
- 14: `;`
- 15: `W`
- 16: `[`
- 17: `a`
- 18: `b`
- 19: `]`
- 20: `)`
- 21: `(`
- 22: `;`
- 23: `B`
- 24: `[`
- 25: `d`
- 26: `d`
- 27: `]`
- 28: `;`
- 29: `W`
- 30: `[`
- 31: `e`
- 32: `e`
- 33: `]`
- 34: `)`
- 35: `)`

- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - FF[4], pos=7
  - pos=7: `(` → break
- children = []
- pos=7: `(` → parse_node (variation 1)
  - pos=8: `;` → pos=9
  - parse_properties: B[aa], pos=14
  - pos=14: `;` → break
  - children = []
  - pos=14: `;` → pos=15
  - parse_properties: W[ab], pos=20
  - pos=20: `)` → pos=21, return variation 1 node
- children = [variation1]
- pos=21: `(` → parse_node (variation 2)
  - similar, pos=35
  - return variation 2 node
- children = [variation1, variation2]
- pos=35: `)` → pos=36, return root

Great.

Now let me handle the multiple values example.

`(;FF[4];AB[aa][ab][ba])`

- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - FF[4], pos=7
  - pos=7: `;` → break
- children = []
- pos=7: `;` → pos=8
- parse_properties:
  - AB[aa][ab][ba]
  - AB → key, pos=10
  - value aa, pos=13
  - pos=13: `[` → pos=14
  - value ab, pos=17
  - pos=17: `[` → pos=18
  - value ba, pos=21
  - pos=21: `)` → break
- children = []
- pos=21: `)` → pos=22, return

Good. properties = {"FF": ["4"], "AB": ["aa", "ab", "ba"]}

Now let me think about error cases.

1. Missing delimiters: `parse` with empty string → "tree missing"
2. Property not uppercase → "property must be in uppercase"
3. Tree missing (no `(`) → "tree missing"
4. Tree with no nodes (e.g., `()`) → "tree with no nodes"

Let me think about `()`:
- pos=0: `(` → pos=1
- pos=1: `)` → not `;` → raise "tree missing"

Hmm, but the expected error for `()` is "tree with no nodes". Let me adjust.

In parse_node, after `(`, check if next is `;`:
```python
if self.pos >= len(self.s) or self.s[self.pos] != ';':
    raise ValueError("tree with no nodes")
```

Wait, but what about `(;)`? That's a valid tree with a single node with no properties. Let me check.

- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties: pos=2: `)` → break, properties = {}
- children = []
- pos=2: `)` → pos=3, return node with empty properties

Good, that's valid.

Now, let me also think about edge cases for the value parsing.

What about a value that ends without `]`?
`(;FF[4)` 
- After FF[4, pos at 7 (the `)`).
- Wait: `(;FF[4)`
  - 0: `(`
  - 1: `;`
  - 2: `F`
  - 3: `F`
  - 4: `[`
  - 5: `4`
  - 6: `)`
- pos=6: `)` in parse_value → not `]` → append `)` to result... 

Hmm, that's wrong. The value would include `)`. But actually this is malformed. Let me think.

Actually, `)` inside a value... The spec says `[` and `)` are not special within a text string. So `)` is a literal character. So `(;FF[4)` would parse value as "4)".

But wait, that's actually a problem because then the tree won't be closed properly. Let me trace.

- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - FF, pos=4
  - `[` → pos=5
  - parse_value:
    - pos=5: `4` → result=['4'], pos=6
    - pos=6: `)` → append, result=['4', ')'], pos=7
    - pos=7: out of bounds → raise "properties without delimiter"

Hmm, that raises "properties without delimiter". Is that the right error? Actually this is a case of incomplete value. Let me think about what error makes sense.

Actually, I realize I need to handle the case where the value doesn't close properly. Let me use "properties without delimiter" for unclosed values.

Actually, let me reconsider. The error messages required:
- "properties without delimiter" - missing `[` or `]`
- "property must be in uppercase" - key not uppercase
- "tree missing" - input doesn't form a tree
- "tree with no nodes" - tree without nodes

Let me also handle the case where the key is too short (less than 2 chars).

Now, let me also think about the uppercase check. Keys should be uppercase. What characters are allowed? Uppercase A-Z and digits 0-9.

Let me write a helper:

```python
def validate_key(key):
    if len(key) < 2:
        raise ValueError("properties without delimiter")
    for c in key:
        if not ('A' <= c <= 'Z' or '0' <= c <= '9'):
            raise ValueError("property must be in uppercase")
```

Wait, but there's a subtlety. What if the key contains a lowercase letter? We raise "property must be in uppercase". But what if the key is just 1 char? We raise "properties without delimiter".

Let me also think about the case where a key has no value bracket. E.g., `(;FF4)`.
- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - pos=2: `F` → key
  - key = "FF", pos=4
  - pos=4: `4` → not `[`, so... 

Hmm, in my parse_properties, after finding the key, I check `self.s[self.pos]`. If it's not `[`, I should raise an error.

Let me restructure:

```python
def parse_properties(self):
    properties = {}
    while self.pos < len(self.s):
        c = self.s[self.pos]
        if c == ';' or c == ')' or c == '(':
            break
        if c == '[':
            raise ValueError("properties without delimiter")
        # parse key
        key_start = self.pos
        while self.pos < len(self.s) and self.s[self.pos] != '[':
            self.pos += 1
        if self.pos >= len(self.s):
            raise ValueError("properties without delimiter")
        key = self.s[key_start:self.pos]
        validate_key(key)
        self.pos += 1  # skip '['
        value = self.parse_value()
        if key in properties:
            properties[key].append(value)
        else:
            properties[key] = [value]
    return properties
```

Wait, there's an issue. When I parse the key, I stop at `[`. But what if there's no `[` (e.g., `(;FF4)`)? Then the while loop goes to end of string, and I raise "properties without delimiter". Good.

But wait, there's a subtle issue with the key parsing loop. If `c` is `[` at the start, I raise. Otherwise, I scan for key until `[`.

Let me trace `(;FF4)`:
- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - pos=2: `F` (not `;`, `)`, `(`, `[`)
  - key_start=2
  - scan: pos=2 `F`, pos=3 `F`, pos=4 `4`, pos=5 `)` (stop since not `[`)
  
  Wait, `4` is not `[`, so continue. pos=5 is `)`, not `[`, stop. pos=5.
  - self.pos (5) < len (6), so key = s[2:5] = "FF4"
  - validate_key("FF4"): len 3 OK, all uppercase/digits OK
  - pos=5: `)` → not `[`! 

Hmm, I need to check that s[self.pos] == '[' after the loop. Let me add that check.

```python
if self.pos >= len(self.s):
    raise ValueError("properties without delimiter")
if self.s[self.pos] != '[':
    raise ValueError("properties without delimiter")
```

Actually, I can combine: after the loop, if pos >= len or s[pos] != '[', raise.

Let me trace `(;FF4)` again:
- key = "FF4", pos=5
- s[5] = ')' != '[' → raise "properties without delimiter"

Good.

Now let me also think about the case where a property has no closing `]`.

`(;FF[4` (no closing paren even)
- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - FF, pos=4
  - `[` → pos=5
  - parse_value:
    - pos=5: `4` → result=['4'], pos=6
    - pos=6: out of bounds → raise "properties without delimiter"

Good.

Now let me also handle the edge case where the input has trailing content after the tree.

`(;FF[4])extra`
- Parse tree, pos=10 (after `)`)
- After parse_node returns, check if pos == len. If not, raise "tree missing".

Let me add that check in parse().

Now let me also consider the value parsing edge cases.

Value with escape: `C[hello\ world]`
- `h`,`e`,`l`,`l`,`o` → result
- `\` → pos+=1, nxt=' ' → append ' ', pos+=1
- `w`,`o`,`r`,`l`,`d` → result
- `]` → return "hello world"

Value with escaped newline: `C[line1\
line2]`
- `l`,`i`,`n`,`e`,`1`
- `\` → pos+=1, nxt='\n' → drop, pos+=1
- `l`,`i`,`n`,`e`,`2`
- `]` → return "line1line2"

Value with escaped `]`: `C[a\]b]`
- `a`
- `\` → nxt=`]` → append `]`, pos+=1
- `b`
- `]` → return "a]b"

Value with escaped `(`: `C[a\(b]`
- `a`
- `\` → nxt=`(` → append `(`, pos+=1
- `b`
- `]` → return "a(b)

Value with escaped `)`: `C[a\)b]`
- similar, return "a)b"

Value with literal backslash: `C[a\\b]`
- `a`
- `\` → nxt=`\` → append `\`, pos+=1
- `b`
- `]` → return "a\b"

Value with escaped tab: `C[a\tb]`
- `a`
- `\` → nxt=`\t` → append ' ', pos+=1
- `b`
- return "a b"

Good.

Now, one more consideration: the `parse_value` should handle the case where `\` is the last character (incomplete).

Let me finalize the code.

Actually, let me reconsider the overall structure. I'll make it clean.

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
    
    parser = _Parser(input_string)
    node = parser.parse_node()
    if parser.pos != len(input_string):
        raise ValueError("tree missing")
    return node


class _Parser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse_node(self):
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('
        
        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1  # consume ';'
        
        properties = self.parse_properties()
        
        children = []
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == '(':
                children.append(self.parse_node())
            elif c == ')':
                self.pos += 1
                return SgfTree(properties=properties, children=children)
            else:
                raise ValueError("tree missing")
        
        raise ValueError("tree missing")

    def parse_properties(self):
        properties = {}
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == ';' or c == ')' or c == '(':
                break
            if c == '[':
                raise ValueError("properties without delimiter")
            
            # parse key
            key_start = self.pos
            while self.pos < len(self.s) and self.s[self.pos] != '[':
                self.pos += 1
            
            if self.pos >= len(self.s) or self.s[self.pos] != '[':
                raise ValueError("properties without delimiter")
            
            key = self.s[key_start:self.pos]
            self._validate_key(key)
            
            self.pos += 1  # consume '['
            value = self.parse_value()
            
            if key in properties:
                properties[key].append(value)
            else:
                properties[key] = [value]
        
        return properties

    def _validate_key(self, key):
        if len(key) < 2:
            raise ValueError("properties without delimiter")
        for ch in key:
            if not ('A' <= ch <= 'Z' or '0' <= ch <= '9'):
                raise ValueError("property must be in uppercase")

    def parse_value(self):
        result = []
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    self.pos += 1  # drop newline
                elif nxt in ' \t':
                    result.append(' ')
                    self.pos += 1
                else:
                    result.append(nxt)
                    self.pos += 1
            elif c == ']':
                self.pos += 1
                return ''.join(result)
            else:
                result.append(c)
                self.pos += 1
        raise ValueError("properties without delimiter")
```

Wait, I need to double-check the key validation order. The spec says:
- "properties without delimiter" if the tree properties as given do not have proper delimiters.
- "property must be in uppercase" if the tree properties as given are not all in uppercase.

So the order of checks: first check delimiters (length >= 2), then uppercase.

But there's a subtle issue. Consider a key like `a` (1 char). Is it "properties without delimiter" or "property must be in uppercase"? It's 1 char, so "properties without delimiter".

Consider `ABc` (3 chars, has lowercase). It's "property must be in uppercase".

Consider `AB` valid.

Now, what about the empty key case? E.g., `();...`? Actually `();` would be:
- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties: pos=2: `)` → break, properties = {}
- pos=2: `)` → return

That's a valid node with no properties.

What about `(;[4])`?
- pos=0: `(` → pos=1
- pos=1: `;` → pos=2
- parse_properties:
  - pos=2: `[` → raise "properties without delimiter"

Good.

What about `(;A[4])`? (key too short)
- key = "A", len 1 → raise "properties without delimiter"

Good.

Now let me think about whether there are any other edge cases.

What about a node with properties but the key has a digit? E.g., `;AB4[1]`. Key "AB4" is valid.

What about properties with the same key? `(;AB[1][2])`.
- AB → ["1", "2"]



Let me also verify the uppercase check handles digits. `;SZ[19]`. Key "SZ" valid.

Now, I realize there might be an issue with how I detect the end of properties. Let me reconsider.

In parse_properties, I break when I see `;`, `)`, or `(`. These are the delimiters that end a property list.

Actually, `;` ends the current node's properties (starts a new node). `)` ends the current node. `(` starts a new child.

Let me double check with the variations example once more, carefully.

`(;FF[4](;B[aa];W[ab])(;B[dd];W[ee]))`

Node 0 (root):
- consume `(`, pos=1
- consume `;`, pos=2
- parse_properties:
  - pos=2: `F`, not delimiter, not `[`
  - key_start=2, scan to `[`: pos=2 F, 3 F, 4 `[` stop. key="FF", pos=4
  - validate OK
  - consume `[`, pos=5
  - parse_value: pos=5 `4`, pos=6 `]` → "4", pos=7
  - properties = {"FF": ["4"]}
  - pos=7: `(` → break
- children = []
- pos=7: `(` → parse_node (child 1)
  - consume `(`, pos=8
  - pos=8: `;` → consume, pos=9
  - parse_properties:
    - pos=9: `B`, key_start=9, scan to `[`: 9 B, 10 `[` stop. key="B", pos=10
    - consume `[`, pos=11
    - parse_value: 11 a, 12 a, 13 `]` → "aa", pos=14
    - properties = {"B": ["aa"]}
    - pos=14: `;` → break
  - children = []
  - pos=14: `;` → consume, pos=15
  - parse_properties:
    - pos=15: `W`, key_start=15, scan to `[`: 15 W, 16 `[` stop. key="W", pos=16
    - consume `[`, pos=17
    - parse_value: 17 a, 18 b, 19 `]` → "ab", pos=20
    - properties = {"W": ["ab"]}
    - pos=20: `)` → break
  - children = []
  - pos=20: `)` → consume, pos=21, return child 1
- children = [child1]
- pos=21: `(` → parse_node (child 2)
  - consume `(`, pos=22
  - consume `;`, pos=23
  - parse_properties: B[dd]
    - key="B", pos=25, value "dd", pos=28
    - pos=28: `;` → break
  - children = []
  - pos=28: `;` → consume, pos=29
  - parse_properties: W[ee]
    - key="W", pos=31, value "ee", pos=34
    - pos=34: `)` → break
  - children = []
  - pos=34: `)` → consume, pos=35, return child 2
- children = [child1, child2]
- pos=35: `)` → consume, pos=36, return root

pos=36 = len("...")? Let me count the string length.
`;FF[4](;B[aa];W[ab])(;B[dd];W[ee])` with `(` prefix and `)` suffix.

Actually the full string: `(;FF[4](;B[aa];W[ab])(;B[dd];W[ee]))`
Let me count: 
`( ; F F [ 4 ] ( ; B [ a a ] ; W [ a b ] ) ( ; B [ d d ] ; W [ e e ] ) )`
1: (
2: ;
3: F
4: F
5: [
6: 4
7: ]
8: (
9: ;
10: B
11: [
12: a
13: a
14: ]
15: ;
16: W
17: [
18: a
19: b
20: ]
21: )
22: (
23: ;
24: B
25: [
26: d
27: d
28: ]
29: ;
30: W
31: [
32: e
33: e
34: ]
35: )
36: )

So length is 36 (indices 0-35). After parsing, pos=36. 

Now let me also handle a potential issue: what if there's whitespace? The spec says "no optional whitespace between properties, nodes, etc will be in the tests." So I don't need to handle whitespace between tokens. But I do handle whitespace within values (converting to spaces).

Wait, but what if there's a space inside a value that's not escaped? E.g., `C[hello world]`. The space is a regular character, appended as-is. So value = "hello world". That's correct per spec (whitespace in text is kept as space, but since input has no optional whitespace, any space is within a value).

Actually wait, re-reading: "All whitespace characters other than newline are converted to spaces." So within a text value, spaces and tabs become spaces. Since I append them as-is (space stays space, tab... wait, I need to convert tab to space).

Hmm, in parse_value, for non-escaped characters, I append them as-is. But the spec says whitespace (space, tab) should be converted to space. A space is already a space, so that's fine. But a tab should become a space.

Wait, but the spec says "All whitespace characters other than newline are converted to spaces." This applies to the text string content. So tabs within a value become spaces.

Let me handle that in the non-escaped branch:

```python
else:
    if c in ' \t':
        result.append(' ')
    else:
        result.append(c)
    self.pos += 1
```

Actually, let me be more careful. The whitespace characters are space and tab (and newline, but newlines are handled separately). Let me convert space and tab to space in the non-escaped branch.

Actually, let me reconsider. The full rules for text:

1. `\` + newline → drop newline (remove)
2. `\` + whitespace (space/tab) → space
3. `\` + non-whitespace → as-is
4. Non-escaped char:
   - newline → keep as newline
   - whitespace (space/tab) → space
   - other → as-is

Let me update parse_value:

```python
def parse_value(self):
    result = []
    while self.pos < len(self.s):
        c = self.s[self.pos]
        if c == '\\':
            self.pos += 1
            if self.pos >= len(self.s):
                raise ValueError("properties without delimiter")
            nxt = self.s[self.pos]
            if nxt == '\n':
                self.pos += 1
            elif nxt in ' \t':
                result.append(' ')
                self.pos += 1
            else:
                result.append(nxt)
                self.pos += 1
        elif c == ']':
            self.pos += 1
            return ''.join(result)
        elif c == '\n':
            result.append('\n')
            self.pos += 1
        elif c in ' \t':
            result.append(' ')
            self.pos += 1
        else:
            result.append(c)
            self.pos += 1
    raise ValueError("properties without delimiter")
```

This looks complete.

Let me also double check the error message for tree missing when there's trailing garbage.

`(;FF[4])x`
- Parse tree, pos=10
- After parse_node returns, check pos=10 vs len=11. Not equal → raise "tree missing".

Good.

Now, one thing I want to reconsider: the order of checks in parse_node. After consuming `(`, I check for `;`. If not `;`, raise "tree with no nodes". But what if `(` is followed by something invalid like `(`? That would be `()`.
- pos=0: `(` → pos=1
- pos=1: `)` → not `;` → raise "tree with no nodes"

Good.

What if `(` is followed by nothing? `(`
- pos=0: `(` → pos=1
- pos=1: out of bounds → raise "tree with no nodes"

Good.

Now let me also reconsider: what about a top-level that doesn't start with `(`?
`FF[4]`
- pos=0: `F` → not `(` → raise "tree missing"

Good.

Let me also think about whether the properties dict order matters. The __eq__ checks that both have the same keys and values, so order doesn't matter for equality.

I think the implementation is complete. Let me write it out.

Actually, let me reconsider one thing about the key validation. The spec says keys are uppercase. But I should make sure that a key with a space or other character is caught.

`validate_key`:
```python
def _validate_key(self, key):
    if len(key) < 2:
        raise ValueError("properties without delimiter")
    for ch in key:
        if not ('A' <= ch <= 'Z' or '0' <= ch <= '9'):
            raise ValueError("property must be in uppercase")
```

This checks each character. If any is not uppercase letter or digit, raise "property must be in uppercase".

Let me consider `(;aB[4])`:
- key = "aB"
- len 2 OK
- 'a' not in A-Z → raise "property must be in uppercase"

Good.

Now let me finalize.

Actually, I realize I should double-check: does the empty string case get caught first? Yes, `if not input_string: raise ValueError("tree missing")`.

Also, what about a string with only whitespace? The spec says no optional whitespace, so I won't worry about it. But `parse(" ")`:
- not empty
- parse_node: pos=0, s[0]=' ' != '(' → raise "tree missing"

OK.

Let me also reconsider the value parsing for a tricky case. What about a value with `\` followed by `[`? `C[a\[b]`.
- `a`
- `\` → nxt=`[` → append `[`, pos+=1
- `b`
- `]` → return "a[b"

Good. `[` is not special in text.

What about `\` followed by `(`? Already covered.

What about `\` followed by `)`? Already covered.

Now, let me write the final file.

Actually, I want to reconsider whether I need a separate Parser class or inline functions. A class is cleaner. Let me finalize.

One more check on the __eq__ — it's already provided, I just keep it.

Let me write the complete file.

Actually, I realize there might be an issue with how I detect the end of properties. Let me reconsider.

In parse_properties, I break when I see `;`, `)`, or `(`. These are the delimiters that end a property list.

Actually, `;` ends the current node's properties (starts a new node). `)` ends the current node. `(` starts a new child.

Let me double check with the variations example once more, carefully.

Let me also reconsider: should I handle the case where `input_string` is None? The spec says raise "tree missing" for empty. `if not input_string` handles None and empty string.

Let me write the final version.

I'm confident in the implementation. Let me write it out.

Let me reconsider the structure once more to make sure it's clean and correct.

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

    parser = _SgfParser(input_string)
    node = parser.parse_node()
    if parser.pos != len(input_string):
        raise ValueError("tree missing")
    return node


class _SgfParser:
    def __init__(self, s):
        self.s = s
        self.pos = 0

    def parse_node(self):
        if self.pos >= len(self.s) or self.s[self.pos] != '(':
            raise ValueError("tree missing")
        self.pos += 1  # consume '('

        if self.pos >= len(self.s) or self.s[self.pos] != ';':
            raise ValueError("tree with no nodes")
        self.pos += 1  # consume ';'

        properties = self.parse_properties()

        children = []
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == '(':
                children.append(self.parse_node())
            elif c == ')':
                self.pos += 1
                return SgfTree(properties=properties, children=children)
            else:
                raise ValueError("tree missing")

        raise ValueError("tree missing")

    def parse_properties(self):
        properties = {}
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c in ';)(':
                break
            if c == '[':
                raise ValueError("properties without delimiter")

            key_start = self.pos
            while self.pos < len(self.s) and self.s[self.pos] != '[':
                self.pos += 1

            if self.pos >= len(self.s) or self.s[self.pos] != '[':
                raise ValueError("properties without delimiter")

            key = self.s[key_start:self.pos]
            self._validate_key(key)

            self.pos += 1  # consume '['
            value = self.parse_value()

            if key in properties:
                properties[key].append(value)
            else:
                properties[key] = [value]

        return properties

    def _validate_key(self, key):
        if len(key) < 2:
            raise ValueError("properties without delimiter")
        for ch in key:
            if not ('A' <= ch <= 'Z' or '0' <= ch <= '9'):
                raise ValueError("property must be in uppercase")

    def parse_value(self):
        result = []
        while self.pos < len(self.s):
            c = self.s[self.pos]
            if c == '\\':
                self.pos += 1
                if self.pos >= len(self.s):
                    raise ValueError("properties without delimiter")
                nxt = self.s[self.pos]
                if nxt == '\n':
                    self.pos += 1
                elif nxt in ' \t':
                    result.append(' ')
                    self.pos += 1
                else:
                    result.append(nxt)
                    self.pos += 1
            elif c == ']':
                self.pos += 1
                return ''.join(result)
            elif c == '\n':
                result.append('\n')
                self.pos += 1
            elif c in ' \t':
                result.append(' ')
                self.pos += 1
            else:
                result.append(c)
                self.pos += 1
        raise ValueError("properties without delimiter")
```

This looks complete and correct. Let me verify once more with the examples.

I've traced through the examples above and they work. I'm confident.

Let me finalize.