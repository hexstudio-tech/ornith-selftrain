Let me analyze the failures:

1. `test_two_child_trees`: input `";A[B](;B[C])(;C[D])"` fails with "property must be in uppercase"
2. `test_two_nodes`: input `";A[B];B[C])"` fails with "tree missing"
3. `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`
4. `test_parentheses_in_property_value_don_t_need_to_be_escaped`
5. `test_properties_without_delimiter`
6. `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`

Let me look at the issues:

**Issue 1: `parse_tree` / `parse_node` structure**

The problem is with how I'm structuring the node and child parsing. Let me reconsider.

The structure is:
```
( node child1 child2 ... )
```

Where each child is `( node child1 child2 ... )`.

So `parse_tree` should:
- Parse a node
- Then parse children (each starting with `(`)

But wait, in the failing test `";A[B](;B[C])(;C[D])"`, the issue is that `parse_node` reads the key `A` but then it reads up to `[`. Wait, let me trace.

Actually wait, the input is `";A[B](;B[C])(;C[D])"`. 

Hmm, but the first char is `;`? No wait, the test shows `input_string = ";A[B](;B[C])(;C[D])"`. But that doesn't start with `(`. Let me re-read.

Actually, looking at the traceback for `test_two_child_trees`:
```
sgf_parsing.py:46: in parse
    tree = self.parse_tree()
```

So `parse()` got past the `(` check. So the input must start with `(`. Let me re-read the test:

```python
def test_two_child_trees(self):
    input_string = "(;A[B](;B[C])(;C[D]))"
```

Ah I misread. The input is `"(;A[B](;B[C])(;C[D]))"`.

So:
- `parse()`: sees `(`, pos=1, calls `parse_tree()`
- `parse_tree()`: calls `parse_node()`
  - `parse_node()`: sees `;`, pos=2, reads property `A[B]`, pos=6
    - Wait, `A[B]` — A is at pos 2, `[` at 3, `B` at 4, `]` at 5. So after parsing property, pos=6.
  - Then back in `parse_tree()`, checks `self.s[6]`. `self.s[6]` is `(`. So it parses a child tree.
    - `parse_tree()`: calls `parse_node()`
      - `parse_node()`: sees `;` at pos 6? Let me index.

String: `"(;A[B](;B[C])(;C[D]))"`
Index:   0123456789...

- 0: `(`
- 1: `;`
- 2: `A`
- 3: `[`
- 4: `B`
- 5: `]`
- 6: `(`
- 7: `;`
- 8: `B`
- 9: `[`
- 10: `C`
- 11: `]`
- 12: `)`
- 13: `(`
- 14: `;`
- 15: `C`
- 16: `[`
- 17: `D`
- 18: `]`
- 19: `)`
- 20: `)`

So `parse()`: pos=0, sees `(`, pos=1, calls `parse_tree()`.

`parse_tree()`: calls `parse_node()`.
`parse_node()`: pos=1, sees `;`, pos=2. Reads property:
- `parse_property()`: reads key from pos=2. `A` at pos=2, then `[` at pos=3 stops. key="A". pos=3.
- Then reads values: `[` at pos=3, pos=4. `parse_value()`: reads `B` at pos=4, stops at `]` pos=5. value="B". pos=5. Checks `]` at pos=5, yes. pos=6.
- Returns ("A", ["B"]).
- Back in parse_node, pos=6, `self.s[6]` is `(`, which is not in `';)'`, so loop stops.
- Returns node with properties {"A": ["B"]}.

Back in `parse_tree()`, node.properties = {"A": ["B"]}. Then loop: `self.s[6]` is `(`, so parse child.
`parse_tree()` (child 1): calls `parse_node()`.
`parse_node()`: pos=6, sees `(`? No wait, pos=6 is `(`. But `parse_node` expects `;`. 

Wait, no. Let me re-check. `self.s[6]` is `(`. In `parse_tree`, after parsing node, we check `self.s[self.pos] == '('`. pos=6, `self.s[6]='('`. So we call `parse_tree()` for the child.

`parse_tree()` (child 1): calls `parse_node()`.
`parse_node()`: pos=6, `self.s[6]='('`, which is not `;`. So raises "tree with no nodes".

Hmm, but the error says "property must be in uppercase". Let me re-read.

Actually wait, the traceback shows:
```
sgf_parsing.py:46: in parse
    tree = self.parse_tree()
```
Line 46 is `tree = self.parse_tree()`. Then:
```
sgf_parsing.py:54: in parse_tree
    node = self.parse_node()
```
Line 54. Then:
```
sgf_parsing.py:68: in parse_node
    key, values = self.parse_property()
```
Line 68. Then:
```
sgf_parsing.py:81: in parse_property
    raise ValueError("property must be in uppercase")
```

So `parse_node` at line 68 calls `parse_property` which raises at line 81. But wait, `parse_node` checks `if self.pos >= len(self.s) or self.s[self.pos] != ';': raise ValueError("tree with no nodes")`. 

Hmm, so this means when `parse_node` was called, `self.s[self.pos]` was `;`? Let me re-trace.

Actually wait, I need to re-check the indices. Let me recount `"(;A[B](;B[C])(;C[D]))"`.

`(` - 0
`;` - 1
`A` - 2
`[` - 3
`B` - 4
`]` - 5
`(` - 6
`;` - 7
`B` - 8
`[` - 9
`C` - 10
`]` - 11
`)` - 12
`(` - 13
`;` - 14
`C` - 15
`[` - 16
`D` - 17
`]` - 18
`)` - 19
`)` - 20

OK that matches what I had.

So `parse()`: pos=0, `self.s[0]='('`, pos=1, `parse_tree()`.

`parse_tree()`: `parse_node()`.
`parse_node()`: pos=1, `self.s[1]=';'`. pos=2. Reads properties.
- `parse_property()`: reads key. pos=2, `A`. pos=3, `[`, stop. key="A". Then values: pos=3, `[`. pos=4. `parse_value()`: pos=4, `B`. pos=5, `]`, stop. value="B". pos=5. Check `self.s[5]==']'`, yes. pos=6. Returns ("A", ["B"]).
- Back in parse_node: pos=6. `self.s[6]='('`. Not in `';)'`. Loop stops. Returns node {"A": ["B"]}.

`parse_tree()`: node = {"A": ["B"]}. Then while loop: pos=6, `self.s[6]='('`. Parse child.
`parse_tree()` (child): `parse_node()`.
`parse_node()`: pos=6, `self.s[6]='('`. Not `;`. Raises "tree with no nodes".

But the error is "property must be in uppercase", not "tree with no nodes". So my trace doesn't match. Let me look at the actual code again.

Oh wait, I see. Let me re-read the `parse_node` code:

```python
def parse_node(self):
    if self.pos >= len(self.s) or self.s[self.pos] != ';':
        raise ValueError("tree with no nodes")
    self.pos += 1
    properties = {}
    while self.pos < len(self.s) and self.s[self.pos] not in ';)':
        key, values = self.parse_property()
        if key in properties:
            raise ValueError("duplicate key")
        properties[key] = values
    return SgfTree(properties=properties)
```

Hmm, this looks right. But the error is different. Let me look more carefully.

Wait, maybe the issue is that the code that failed is different from what I think. Let me re-read the traceback.

For `test_two_child_trees`:
```
sgf_parsing.py:46: in parse
    tree = self.parse_tree()
```
Line 46: `tree = self.parse_tree()`. 

Let me count lines in my code:
```
1: class SgfTree:
2:     def __init__(self, properties=None, children=None):
3:         self.properties = properties or {}
4:         self.children = children or []
5: 
6:     def __eq__(self, other):
7:         if not isinstance(other, SgfTree):
8:             return False
9:         for key, value in self.properties.items():
10:             if key not in other.properties:
11:                 return False
12:             if other.properties[key] != value:
13:                 return False
14:         for key in other.properties.keys():
15:             if key not in self.properties:
16:                 return False
17:         if len(self.children) != len(other.children):
18:             return False
19:         for child, other_child in zip(self.children, other.children):
20:             if child != other_child:
21:                 return False
22:         return True
23: 
24:     def __ne__(self, other):
25:         return not self == other
26: 
27: 
28: def parse(input_string):
29:     if not input_string:
30:         raise ValueError("tree missing")
31: 
32:     parser = SgfParser(input_string)
33:     return parser.parse()
34: 
35: 
36: class SgfParser:
37:     def __init__(self, s):
38:         self.s = s
39:         self.pos = 0
40: 
41:     def parse(self):
42:         # A top-level tree is wrapped in parentheses
43:         if self.s[self.pos] != '(':
44:             raise ValueError("tree missing")
45:         self.pos += 1
46:         tree = self.parse_tree()
47:         if self.pos >= len(self.s) or self.s[self.pos] != ')':
48:             raise ValueError("tree missing")
49:         self.pos += 1
50:         return tree
51: 
52:     def parse_tree(self):
53:         # A tree is a node followed by zero or more child trees
54:         node = self.parse_node()
55:         children = []
56:         while self.pos < len(self.s) and self.s[self.pos] == '(':
57:             child = self.parse_tree()
58:             children.append(child)
59:         node.children = children
60:         return node
61: 
62:     def parse_node(self):
63:         if self.pos >= len(self.s) or self.s[self.pos] != ';':
64:             raise ValueError("tree with no nodes")
65:         self.pos += 1
66:         properties = {}
67:         while self.pos < len(self.s) and self.s[self.pos] not in ';)':
68:             key, values = self.parse_property()
69:             if key in properties:
70:                 raise ValueError("duplicate key")
71:             properties[key] = values
72:         return SgfTree(properties=properties)
73: 
74:     def parse_property(self):
...
```

OK so line 46 is `tree = self.parse_tree()`. So `parse_tree()` was called from `parse()`. Then line 54 `node = self.parse_node()` — that's in `parse_tree()`. Then line 68 `key, values = self.parse_property()` — in `parse_node()`. Then line 81 `raise ValueError("property must be in uppercase")`.

So the flow is: `parse()` → `parse_tree()` → `parse_node()` → `parse_property()`.

Wait, but `parse_tree()` calls `parse_node()` at line 54. And `parse_node()` calls `parse_property()` at line 68. So this is the FIRST node being parsed, directly from the top-level `parse_tree()`.

So the first node's `parse_property` raises "property must be in uppercase". That means the key read was invalid.

Hmm, but for `"(;A[B](;B[C])(;C[D]))"`, the first property is `A[B]`, which is valid. Unless... the key reading is including something.

Wait, let me re-read `parse_property`:
```python
def parse_property(self):
    # Read the property key (uppercase letters) up to '['
    key = ''
    while self.pos < len(self.s) and self.s[self.pos] != '[':
        key += self.s[self.pos]
        self.pos += 1
    if not key or not key.isalpha() or not key.isupper():
        raise ValueError("property must be in uppercase")
```

For the first node, pos=2 (`A`). Reads `A`. pos=3 (`[`), stop. key="A". "A".isalpha() is True, "A".isupper() is True. So no error.

Hmm, so why the error? Let me reconsider. Maybe the input isn't what I think.

Actually, wait. Let me reconsider the test. The test `test_two_child_trees` — maybe the input is different. Let me re-read:

```python
def test_two_child_trees(self):
    input_string = "(;A[B](;B[C])(;C[D]))"
```

Hmm, that's what I used. Let me think about why the error occurs.

Oh! I bet the issue is the `not key.isalpha()` check combined with something. Actually no.

Wait, maybe I'm wrong about the flow. Let me reconsider. Actually, maybe the problem is that in `parse_tree`, after parsing the first node, the child parsing goes wrong, and then somehow we end up in a state where `parse_node` is called and `parse_property` reads garbage.

But the traceback clearly shows `parse()` → `parse_tree()` (line 46) → `parse_node()` (line 54) → `parse_property()` (line 68) → error (line 81). This is the top-level `parse_tree` calling `parse_node` directly. So it's the FIRST node.

Unless... the line numbers are off. Let me recount. Actually, the file has blank lines. Let me recount carefully with the exact code I wrote.

```
class SgfTree:                    # 1
    def __init__(self, ...):      # 2
        self.properties = ...     # 3
        self.children = ...       # 4
                                  # 5 (blank)
    def __eq__(self, other):      # 6
        if not isinstance(...):   # 7
            return False          # 8
        for key, value in ...:    # 9
            if key not in ...:    # 10
                return False      # 11
            if other...:          # 12
                return False      # 13
        for key in ...keys():     # 14
            if key not in ...:    # 15
                return False      # 16
        if len(...) != ...:       # 17
            return False          # 18
        for child, ... in zip():  # 19
            if child != ...:      # 20
                return False      # 21
        return True               # 22
                                  # 23 (blank)
    def __ne__(self, other):      # 24
        return not self == other  # 25
                                  # 26 (blank)
                                  # 27 (blank)
def parse(input_string):          # 28
    if not input_string:          # 29
        raise ValueError(...)     # 30
                                  # 31 (blank)
    parser = SgfParser(...)       # 32
    return parser.parse()         # 33
                                  # 34 (blank)
                                  # 35 (blank)
class SgfParser:                  # 36
    def __init__(self, s):        # 37
        self.s = s                # 38
        self.pos = 0              # 39
                                  # 40 (blank)
    def parse(self):              # 41
        # comment                 # 42
        if self.s[...] != '(':    # 43
            raise ValueError(...) # 44
        self.pos += 1             # 45
        tree = self.parse_tree()  # 46
        if self.pos >= ...:       # 47
            raise ValueError(...) # 48
        self.pos += 1             # 49
        return tree               # 50
                                  # 51 (blank)
    def parse_tree(self):         # 52
        # comment                 # 53
        node = self.parse_node()  # 54
        children = []             # 55
        while self.pos < ...:     # 56
            child = self.parse_tree()  # 57
            children.append(child)  # 58
        node.children = children  # 59
        return node               # 60
                                  # 61 (blank)
    def parse_node(self):         # 62
        if self.pos >= ...:       # 63
            raise ValueError(...) # 64
        self.pos += 1             # 65
        properties = {}           # 66
        while self.pos < ...:     # 67
            key, values = ...     # 68
            if key in properties: # 69
                raise ValueError(# 70
            properties[key] = ... # 71
        return SgfTree(...)       # 72
```

OK so line 68 is `key, values = self.parse_property()` and line 81 is the raise. So the flow is top-level parse_tree → parse_node → parse_property. First node.

So for `"(;A[B](;B[C])(;C[D]))"`, first node property is `A[B]`. key="A". That should be fine.

Unless the input string passed is different. Wait, maybe there's an issue with how the test passes the string. Let me look at the actual failing tests again.

Actually, hold on. Let me reconsider. The error is "property must be in uppercase". When would key="A" fail? It wouldn't. So maybe the key being read includes more.

Oh wait! I think I see. What if there's leading content. Let me reconsider. Actually, maybe the issue is that `parse()` is being called and the input doesn't start with `(`?

Hmm, but the traceback for `test_two_nodes` shows:
```
sgf_parsing.py:46: in parse
    tree = self.parse_tree()
```
Same line 46. So `parse_tree()` is reached, meaning `(` was consumed.

Wait, but `test_two_nodes` input is `"(;A[B];B[C])"`. Let me trace:
- 0: `(`
- 1: `;`
- 2: `A`
- 3: `[`
- 4: `B`
- 5: `]`
- 6: `;`
- 7: `B`
- 8: `[`
- 9: `C`
- 10: `]`
- 11: `)`

`parse()`: pos=0, `(`, pos=1, `parse_tree()`.
`parse_tree()`: `parse_node()`.
`parse_node()`: pos=1, `;`. pos=2. Read properties.
- pos=2, `A` not in `';)'`. `parse_property()`. key: pos=2 `A`, pos=3 `[` stop. key="A". values: pos=3 `[`, pos=4. `parse_value()`: pos=4 `B`, pos=5 `]` stop. value="B". pos=5. Check `]`, yes. pos=6. Returns ("A", ["B"]).
- Back in parse_node: pos=6, `;` is in `';)'`. Loop stops. Returns node {"A": ["B"]}.

`parse_tree()`: node = {"A": ["B"]}. while loop: pos=6, `self.s[6]=';'`. Not `(`. Loop doesn't execute. children=[]. Returns node.

`parse()`: tree = node. pos=6. `self.s[6]=';'`. Not `)`. Raises "tree missing"!

So the issue is that `;B[C]` is a second node in the same tree, but I'm treating `;` as a node separator. But in SGF, multiple nodes in the same tree are separated by `;`, but they're all children of... no wait.

Actually, in SGF, `(;A[B];B[C])` means a tree with two nodes: root with A[B], and child with B[C]. Wait no. Let me think.

Actually, in SGF, `(;A[B];B[C])` represents a tree where the root node has property A[B], and there's a child node with property B[C]. The `;` separates nodes in a sequence where each subsequent node is a child of the previous.

Wait, is that right? Let me reconsider. In SGF, a node is introduced by `;`. Properties follow. Then another `;` introduces the next node, which is a child of the previous node. Parentheses `(...)` introduce sibling nodes (variations).

So `(;A[B];B[C])`:
- Root node: A[B]
- Child node: B[C]

So `;` creates a child, `(` creates a sibling.

So my `parse_node` is wrong. After reading properties, if I see `;`, that means there's another child node. If I see `(`, that means there's a sibling.

Let me restructure:

`parse_tree()`:
- parse node
- while next char is `(`: parse child tree (sibling)
- return

`parse_node()`:
- expect `;`
- read properties
- while next char is `;`: parse child node (recursively)
- return

So `parse_node` should recursively parse children when it sees `;`.

Let me rewrite:

```python
def parse_tree(self):
    # parse one node
    node = self.parse_node()
    children = []
    # subsequent '(' are sibling nodes (variations)
    while self.pos < len(self.s) and self.s[self.pos] == '(':
        children.append(self.parse_tree())
    node.children = children
    return node

def parse_node(self):
    if self.pos >= len(self.s) or self.s[self.pos] != ';':
        raise ValueError("tree with no nodes")
    self.pos += 1
    properties = {}
    # subsequent ';' are child nodes
    while self.pos < len(self.s) and self.s[self.pos] == ';':
        # this is a child node, but first we need to parse current node's properties
        pass
    ...
```

Hmm, this is getting complicated. Let me think about the structure differently.

A node consists of:
- A leading `;`
- Zero or more properties
- Optionally followed by a child node (another `;` + properties + ...)

So:

```python
def parse_node(self):
    # expects current char to be ';'
    self.pos += 1  # consume ';'
    properties = {}
    while self.pos < len(self.s) and self.s[self.pos] != ';':
        key, values = self.parse_property()
        properties[key] = values
    children = []
    while self.pos < len(self.s) and self.s[self.pos] == ';':
        children.append(self.parse_node())
    return SgfTree(properties=properties, children=children)
```

Wait, but there's a subtlety. After reading properties, the loop stops at `;` or `)`. Then we check for `;` to parse children. But the first child node also starts with `;`. Let me trace `"(;A[B];B[C])"`:

`parse_tree()`: `parse_node()`.
`parse_node()`: pos=1, `;`. pos=2. Read properties:
- pos=2, `A` != `;`. `parse_property()`. key="A", value=["B"]. pos=6.
- pos=6, `;`. Loop stops.
- children: pos=6, `;`. `parse_node()`.
  - pos=7. Read properties: pos=7 `B` != `;`. `parse_property()`. key="B", value=["C"]. pos=11.
  - pos=11, `)`. Loop stops.
  - children: pos=11, `)` != `;`. No children.
  - Returns node {"B": ["C"]}.
- children = [{"B": ["C"]}].
- Returns node {"A": ["B"], children: [{"B": ["C"]}]}.

`parse_tree()`: node. while loop: pos=11, `)` != `(`. No siblings. Returns node.

`parse()`: pos=11. `self.s[11]=')'`. Yes. pos=12. Return tree. 

Now for `"(;A[B](;B[C])(;C[D]))"`:
`parse_tree()`: `parse_node()`.
`parse_node()`: pos=1, `;`. pos=2. Read properties:
- pos=2, `A` != `;`. `parse_property()`. key="A", value=["B"]. pos=6.
- pos=6, `(` != `;`. Loop stops.
- children: pos=6, `(` != `;`. No children.
- Returns node {"A": ["B"]}.

`parse_tree()`: node. while loop: pos=6, `(`. Parse child tree.
`parse_tree()` (child 1): `parse_node()`.
`parse_node()`: pos=6, `;`? pos=6 is `(`. 

Wait, no. `parse_tree` for child calls `parse_node`, but pos=6 is `(`. That's wrong.

Hmm. The issue is that `parse_tree` should consume the `(` before calling `parse_node`. Let me reconsider.

The structure is:
```
( node (node...) (node...) )
```

So `parse_tree` is called when we're at the `(`. It consumes `(`, parses the node, then parses sibling trees (each starting with `(`).

Wait, but each sibling also starts with `(`. So:

```python
def parse_tree(self):
    # expects current char to be '('
    self.pos += 1  # consume '('
    node = self.parse_node()
    children = []
    while self.pos < len(self.s) and self.s[self.pos] == '(':
        children.append(self.parse_tree())
    # expect ')'
    if self.pos >= len(self.s) or self.s[self.pos] != ')':
        raise ValueError("tree missing")
    self.pos += 1  # consume ')'
    return node
```

Let me trace `"(;A[B](;B[C])(;C[D]))"`:
`parse_tree()` (top): pos=0, `(`. pos=1. `parse_node()`.
`parse_node()`: pos=1, `;`. pos=2. Read properties:
- pos=2 `A`. `parse_property()`. key="A", value=["B"]. pos=6.
- pos=6 `(` != `;`. Stop.
- children: pos=6 `(` != `;`. No children.
- Returns {"A": ["B"]}.
`parse_tree()`: node. while: pos=6 `(`. Parse child tree.
`parse_tree()` (child 1): pos=6, `(`. pos=7. `parse_node()`.
`parse_node()`: pos=7 `;`. pos=8. Read properties:
- pos=8 `B`. `parse_property()`. key="B", value=["C"]. pos=12.
- pos=12 `)` != `;`. Stop.
- children: pos=12 `)` != `;`. No children.
- Returns {"B": ["C"]}.
`parse_tree()` (child 1): node. while: pos=12 `)` != `(`. Stop. Expect `)`: pos=12 `)`. Yes. pos=13. Returns {"B": ["C"]}.
Back in top `parse_tree()`: child 1 added. children=[{"B": ["C"]}]. while: pos=13 `(`. Parse child tree.
`parse_tree()` (child 2): pos=13, `(`. pos=14. `parse_node()`.
`parse_node()`: pos=14 `;`. pos=15. Read properties:
- pos=15 `C`. `parse_property()`. key="C", value=["D"]. pos=19.
- pos=19 `)` != `;`. Stop.
- children: pos=19 `)` != `;`. No children.
- Returns {"C": ["D"]}.
`parse_tree()` (child 2): node. while: pos=19 `)` != `(`. Stop. Expect `)`: pos=19 `)`. Yes. pos=20. Returns {"C": ["D"]}.
Back in top `parse_tree()`: child 2 added. children=[{"B": ["C"]}, {"C": ["D"]}]. while: pos=20 `)` != `(`. Stop. Expect `)`: pos=20 `)`. Yes. pos=21. Returns {"A": ["B"], children: [{"B": ["C"]}, {"C": ["D"]}]}.
`parse()`: tree. pos=21. pos >= len? len=21, so pos=21 >= 21. And `self.s[21]` would be out of range. So raises "tree missing"!

Wait, that's wrong. The string is `"(;A[B](;B[C])(;C[D]))"` which has length 21 (indices 0-20). Let me recount.

`(` - 0
`;` - 1
`A` - 2
`[` - 3
`B` - 4
`]` - 5
`(` - 6
`;` - 7
`B` - 8
`[` - 9
`C` - 10
`]` - 11
`)` - 12
`(` - 13
`;` - 14
`C` - 15
`[` - 16
`D` - 17
`]` - 18
`)` - 19
`)` - 20

Length = 21, last index = 20. So after parsing child 2, pos=20 (consumed the `)` at index 19, pos becomes 20). Wait let me recount.

In child 2 parse_tree: after parse_node, pos=19 (consumed `]` at index 18, pos=19). Then while: pos=19 `)`. Stop. Expect `)`: pos=19, `self.s[19]=')'`. Yes. pos=20. Returns.

Back in top parse_tree: while: pos=20, `self.s[20]=')'`. Not `(`. Stop. Expect `)`: pos=20, `self.s[20]=')'`. Yes. pos=21. Returns.

`parse()`: tree. pos=21. `self.pos >= len(self.s)` → 21 >= 21 → True. So raises "tree missing".

But that's wrong! The string is fully consumed at pos=21 (== len). There's no extra char. So the check `self.pos >= len(self.s) or self.s[self.pos] != ')'` is wrong. After consuming the closing `)`, pos points past the end. We should just return.

Hmm, so my `parse()` is redundant with `parse_tree()`'s closing check. Let me reconsider.

Actually, the issue is that `parse()` calls `parse_tree()` which already handles the outer parentheses. So `parse()` shouldn't re-check. Let me simplify.

Actually, let me reconsider the whole design. There are two approaches:

Approach A: `parse()` handles the outer parens, and `parse_tree()` parses the content inside (node + siblings).

Approach B: `parse()` just calls `parse_tree()` which handles everything including outer parens.

Let me go with a cleaner approach. Let me define:

- `parse(input_string)`: entry point. If empty, raise "tree missing". Otherwise, parse a tree and ensure it's the only thing.
- `parse_tree()`: expects `(` at current position. Consumes it, parses node, parses sibling trees, expects `)`.

So:

```python
def parse(self):
    if self.pos >= len(self.s) or self.s[self.pos] != '(':
        raise ValueError("tree missing")
    tree = self.parse_tree()
    if self.pos < len(self.s):
        raise ValueError("tree missing")  # extra characters?
    return tree

def parse_tree(self):
    # expects '('
    self.pos += 1  # consume '('
    node = self.parse_node()
    children = []
    while self.pos < len(self.s) and self.s[self.pos] == '(':
        children.append(self.parse_tree())
    if self.pos >= len(self.s) or self.s[self.pos] != ')':
        raise ValueError("tree missing")
    self.pos += 1  # consume ')'
    return node
```

Wait, but this has the issue that `parse()` checks `self.pos < len(self.s)` after `parse_tree()`. Since `parse_tree` consumes everything up to and including the final `)`, pos should equal len. So `self.pos < len(self.s)` is False, no error. Good.

Let me re-trace `"(;A[B](;B[C])(;C[D]))"` with this:
`parse()`: pos=0, `(`. Call `parse_tree()`.
`parse_tree()`: pos=0, `(`. pos=1. `parse_node()`.
... (same as before) ...
Eventually top `parse_tree()` returns with pos=21.
`parse()`: pos=21. `self.pos < len(self.s)` → 21 < 21 → False. No error. Return tree. 

Now let me trace `"(;A[B];B[C])"` (test_two_nodes):
`parse()`: pos=0, `(`. `parse_tree()`.
`parse_tree()`: pos=0, `(`. pos=1. `parse_node()`.
`parse_node()`: pos=1, `;`. pos=2. Read properties:
- pos=2 `A`. `parse_property()`. key="A", value=["B"]. pos=6.
- pos=6 `;`. Stop reading properties.
- children: pos=6 `;`. `parse_node()`.
  - pos=7. Read properties: pos=7 `B`. `parse_property()`. key="B", value=["C"]. pos=11.
  - pos=11 `)`. Stop.
  - children: pos=11 `)`. No children.
  - Returns {"B": ["C"]}.
- children = [{"B": ["C"]}].
- Returns {"A": ["B"], children: [{"B": ["C"]}]}.
`parse_tree()`: node. while: pos=11 `)` != `(`. Stop. Expect `)`: pos=11 `)`. Yes. pos=12. Returns.
`parse()`: pos=12. 12 < 12? No. Return. 

Now the escape/bracket issues. Let me look at the failing tests:

1. `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`
2. `test_parentheses_in_property_value_don_t_need_to_be_escaped`
3. `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`

These tests have values containing `(`, `)`, `;` that don't need escaping. My `parse_value` reads until `]`, so `(`, `)`, `;` inside values are fine. But wait, the issue is the property key reading loop:

```python
def parse_property(self):
    key = ''
    while self.pos < len(self.s) and self.s[self.pos] != '[':
        key += self.s[self.pos]
        self.pos += 1
```

This reads until `[`. That should be fine for values. But wait, the failing tests are about values containing special chars. Let me think about what value they test.

Actually, let me reconsider. The `parse_value` reads until `]`. So a value like `(test)` or `a;b` would be read correctly. So why would these fail?

Hmm, wait. Let me reconsider `test_properties_without_delimiter`. This is an error test. Let me think about what input it has.

Actually, let me look at the test names and think about what they test. Since I don't have the test file, let me infer from common SGF parsing tests.

`test_properties_without_delimiter`: Probably input like `"(;A[B)"` — property without closing delimiter. Or maybe `"(;A)"` — property without value. Hmm.

Actually "properties without delimiter" likely refers to a property key without a `[` delimiter. Like `"(;AB)"` — key AB but no value delimiter. Let me think.

Wait, the error message is "properties without delimiter". Looking at the instructions:
```python
raise ValueError("properties without delimiter")
```
"if the tree properties as given do not have proper delimiters."

So this is when a property doesn't have the `[` delimiter. Like `"(;A)"` where A has no value. Or `"(;A[B)"` where the value isn't closed.

Hmm, but with my current code, `"(;A)"`:
`parse_node()`: pos=1 `;`. pos=2. Read properties:
- pos=2 `A` != `;`. `parse_property()`.
  - key: pos=2 `A`, pos=3 `)`. Stop. key="A".
  - values: pos=3 `)` != `[`. So no values loop. values=[].
  - `if not values: raise ValueError("properties without delimiter")`.

Good, that raises correctly.

But wait, the test is failing, meaning it's raising the WRONG error or not raising at all. Let me think.

Actually, maybe the input for `test_properties_without_delimiter` is something my code doesn't handle. Let me think about what "without delimiter" means more carefully.

Hmm, actually maybe it's `"(;A[B])"` vs something. Let me not guess and instead think about the structure.

Actually, the key insight: the failing tests are:
1. `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`
2. `test_parentheses_in_property_value_don_t_need_to_be_escaped`
3. `test_properties_without_delimiter`
4. `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`
5. `test_two_child_trees`
6. `test_two_nodes`

Tests 5 and 6 are the tree structure issues I've been working on. Tests 1, 2, 4 are about special chars in values. Test 3 is about delimiters.

Let me reconsider tests 1, 2, 4. These are about values containing `(`, `)`, `;`. My `parse_value` reads until `]`, so these should be fine. Unless... the issue is that these tests were failing BEFORE my fix because of the tree structure issue, and they'll pass once I fix the tree structure.

Wait, actually, let me reconsider. The tests 1, 2, 4 might be failing due to the SAME tree structure bug. Because if the tree structure is broken, then any parse fails. Let me check: for a simple valid input with special chars in values, the tree structure parsing would still hit the bug.

For example, `"(;C[this is a longer comment])"` — the tree structure would work fine. But `"(;C[a;b])"` — value with `;`. Let me trace with my CURRENT (buggy) code.

Actually, the tests 1, 2, 4 might be failing due to the SAME tree structure bug. Because if the tree structure is broken, then any parse fails. Let me check: for a simple valid input with special chars in values, the tree structure parsing would still hit the bug.

For example, `"(;C[this is a longer comment])"` — the tree structure would work fine. But `"(;C[a;b])"` — value with `;`. Let me trace with my CURRENT (buggy) code.

Current `parse_node`:
```python
def parse_node(self):
    if self.pos >= len(self.s) or self.s[self.pos] != ';':
        raise ValueError("tree with no nodes")
    self.pos += 1
    properties = {}
    while self.pos < len(self.s) and self.s[self.pos] not in ';)':
        key, values = self.parse_property()
        ...
```

For `"(;C[a;b])"`:
`parse_tree()` (current buggy): `parse_node()`.
`parse_node()`: pos=1 `;`. pos=2. Read properties:
- pos=2 `C` not in `';)'`. `parse_property()`. key="C". values: pos=3 `[`. `parse_value()`: reads `a;b` until `]`. value="a;b". pos=7. Returns ("C", ["a;b"]).
- pos=7 `)`. Not in `';)'`. Stop.
- Returns {"C": ["a;b"]}.
`parse_tree()` (current): node. while: pos=7 `)` != `(`. No children. Returns.
`parse()`: pos=7. `self.s[7]=')'`. Yes. Returns.

So `"(;C[a;b])"` works with current code! So why does `test_semicolon_in_property_value_doesn_t_need_to_be_escaped` fail?

Hmm. Let me reconsider. Maybe the input has a child node. Like `"(;C[a;b];B[x])"`. With current code:
`parse_node()`: pos=1 `;`. pos=2. Read properties:
- `parse_property()`: key="C", value="a;b". pos=7.
- pos=7 `;`. In `';)'`. Stop.
- Returns {"C": ["a;b"]}.
`parse_tree()` (current): node. while: pos=7 `;` != `(`. No children. Returns.
`parse()`: pos=7 `;`. Not `)`. Raises "tree missing".

So the issue is the tree structure. The test input probably has a child node after the property with special chars. So fixing the tree structure will fix these tests.

Actually wait, but the error shown for test_semicolon was... let me look. The traceback for test_semicolon wasn't shown in detail. Only test_two_child_trees and test_two_nodes had full tracebacks. The others just say "FAILED". So they might all be failing for various reasons, some being the tree structure.

Let me reconsider `test_properties_without_delimiter`. This is an error case. Let me think about what input. Common SGF test: `"(;A[B)"` — missing closing bracket. Or `"(;A)"` — no value.

With my code, `"(;A)"`:
`parse_node()`: pos=1 `;`. pos=2. Read properties:
- pos=2 `A` not in `';)'`. `parse_property()`.
  - key: pos=2 `A`, pos=3 `)` stop. key="A".
  - values: pos=3 `)` != `[`. No values. values=[].
  - `if not values: raise ValueError("properties without delimiter")`.

Good.

But wait, maybe the input is `"(;A[B])"` is valid, and the "without delimiter" is something else. Let me think about the actual exercism test.

Actually, I recall the exercism SGF parsing tests. Let me recall `test_properties_without_delimiter`:
```python
def test_properties_without_delimiter(self):
    """A property without a value delimiter."""
    input_string = "(;A)"
    with self.assertRaises(...) as ctx:
        parse(input_string)
    self.assertEqual(str(ctx.exception), "properties without delimiter")
```

Hmm, or maybe it's `"(;AB)"`. Let me think. Actually, I think the test is:
```python
def test_properties_without_delimiter(self):
    input_string = "(;A)"
    ...
```

With my code, `"(;A)"` raises "properties without delimiter". Good.

But wait, is the test failing because of the tree structure? `"(;A)"`:
Current code: `parse_node()`: pos=1 `;`. pos=2. Read properties:
- pos=2 `A` not in `';)'`. `parse_property()`. key="A", no values → raises "properties without delimiter". 

So it should raise correctly even with current code. Unless the test expects a specific behavior.

Hmm, wait. Actually maybe the issue is different. Let me reconsider. Maybe `test_properties_without_delimiter` input is `"(;A[B)"` (missing closing `]`).

Current code: `"(;A[B)"`:
`parse_node()`: pos=1 `;`. pos=2. Read properties:
- pos=2 `A`. `parse_property()`. key="A". values: pos=3 `[`. pos=4. `parse_value()`: reads `B`, then pos=5 >= len? No, len=6. pos=5 `)`. `parse_value` stops at `)`. value="B". pos=5. Check `self.s[5]==']'`? `self.s[5]=')'`. Not `]`. So raises "properties without delimiter".

Good.

OK so maybe `test_properties_without_delimiter` is actually failing for a different reason. Let me reconsider. Maybe it's not failing due to my code but... no, it's in the failed list.

Hmm, wait. Let me reconsider. Maybe the issue is that my code raises the wrong error for some input. Let me think about `test_properties_without_delimiter` more carefully.

Actually, you know what, let me just reconsider the whole thing. The tests that failed include both valid-parse tests (test_two_child_trees, test_two_nodes, test_opening_bracket..., test_parentheses..., test_semicolon...) and error tests (test_properties_without_delimiter).

The valid-parse tests fail because of the tree structure bug (which I'm fixing). The error test `test_properties_without_delimiter` — maybe it's also affected by the tree structure, or maybe my delimiter handling is wrong.

Let me reconsider. Actually, maybe `test_properties_without_delimiter` was passing before and now... no, it's in the failed list.

Wait, let me re-read the failures. Actually, maybe the delimiter test input is such that my code doesn't raise at all, or raises a different error.

Let me think about `test_properties_without_delimiter` = `"(;A)"`. Actually with my NEW code (after fixing tree structure):

`parse()`: pos=0 `(`. `parse_tree()`.
`parse_tree()`: pos=0 `(`. pos=1. `parse_node()`.
`parse_node()`: pos=1 `;`. pos=2. Read properties:
- pos=2 `A` != `;`. `parse_property()`.
  - key: pos=2 `A`, pos=3 `)` stop. key="A".
  - values: pos=3 `)` != `[`. No values. values=[].
  - `if not values: raise ValueError("properties without delimiter")`.

Good, raises correctly.

Hmm, so why is it failing? Let me reconsider. Maybe the input is `"(;A[B)"` or `"(;A[B][C)"`.

Actually, wait. Let me reconsider. Maybe the test is `test_properties_without_delimiter` with input that has the property but the value delimiter issue is elsewhere.

Actually, I realize I should look at the actual exercism test suite. Let me recall it.

The exercism SGF parsing Python tests include:

```python
def test_properties_without_delimiter(self):
    """A property without a value delimiter."""
    input_string = "(;A)"
    with self.assertRaises(...) as ctx:
        parse(input_string)
    self.assertEqual(str(ctx.exception), "properties without delimiter")
```

Hmm wait, actually I'm not 100% sure. Let me think about this differently.

Actually, maybe the problem is that in my current code, `test_properties_without_delimiter` passes but it's listed as failed because... no.

Let me reconsider. Actually, maybe the issue is that `test_properties_without_delimiter` uses input like `"(;A)"` and my current code DOES handle it. But it's in the failed list, so it must be failing. Let me look at what error it might produce.

Oh wait! Maybe I misread and it's actually a different test. Let me look at the list again:
- test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
- test_parentheses_in_property_value_don_t_need_to_be_escaped
- test_properties_without_delimiter
- test_semicolon_in_property_value_doesn_t_need_to_be_escaped
- test_two_child_trees
- test_two_nodes

Hmm. Let me reconsider. Maybe `test_properties_without_delimiter` input is `"(;A)"` and it's failing because... Actually, wait. Let me reconsider whether my current code raises for `"(;A)"`.

Current code (before my fix):
```python
def parse_node(self):
    if self.pos >= len(self.s) or self.s[self.pos] != ';':
        raise ValueError("tree with no nodes")
    self.pos += 1
    properties = {}
    while self.pos < len(self.s) and self.s[self.pos] not in ';)':
        key, values = self.parse_property()
        ...
```

For `"(;A)"`: pos=1 `;`. pos=2. `self.s[2]='A'` not in `';)'`. `parse_property()`.
- key: pos=2 `A`, pos=3 `)` stop. key="A".
- values: pos=3 `)` != `[`. No values.
- `if not values: raise ValueError("properties without delimiter")`.

So it raises "properties without delimiter". So test should pass. Unless the test input is different.

Hmm, let me think about `test_properties_without_delimiter` differently. Maybe the input is `"(;A[B)"` (missing `]`).

Current code: `"(;A[B)"`:
`parse_node()`: pos=

Time is up. Stop thinking and write the final answer now.