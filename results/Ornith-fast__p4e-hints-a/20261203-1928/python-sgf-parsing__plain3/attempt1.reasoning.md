Let me analyze the failures.

The issue is in `_parse_node`. After parsing a property (key + value), the next thing should be either another property (starting with uppercase key), a child group `(`, or the closing `)`. But my loop condition is `while index < len(s) and s[index] != ')' and s[index] != '('`. 

The problem: after parsing a value like `[a;b]`, the index points at `B` (the next key). But wait, let me trace through.

For input `(;A[a;b][foo]B[bar];C[baz])`:
- index 0: `(`, consume → index 1
- index 1: `;`, consume → index 2
- Parse node:
  - index 2: `A`, parse key → reads until `[`, key = "A", index now at 3 (position of `[`)
  - Wait, `_parse_key` reads until `[` but doesn't consume it. So after `_parse_key`, index points at `[`.
  - Then check `s[index] == '['`, yes. Parse value.
  - `_parse_value` reads `a;b`, consumes `]`, index now at position of next `[` (for `foo`).
  - Back in loop: `s[index]` is `[`, which is not `)` and not `(`, so loop continues.
  - Parse key: reads from `[`... wait no. `_parse_key` starts at index which points at `[`. It reads until `[`, but the first char is `[`, so it immediately stops. key = "" → empty → raises "property must be in uppercase".

That's the bug! After parsing a value, the index points at `[` (the next property's opening bracket). But my loop condition allows `[` through, then `_parse_key` fails because it starts at `[`.

So I need to fix the loop. After parsing a value, the next property starts with an uppercase key letter, not `[`. The loop should continue only if we're at a letter (uppercase). Actually, the standard approach: after a value, we expect either another key (uppercase letter) or `)` or `(`.

Let me restructure. The loop condition should be: continue while we're at an uppercase letter (start of a new property key). Actually, let me think about what characters can appear.

After a value `]`, the next thing is either:
- `[` — no, that doesn't happen directly
- An uppercase letter starting a new key
- `)` closing
- `(` child

So the loop should continue while `s[index]` is an uppercase letter. But actually the cleanest fix: change the loop condition to check for the start of a property. A property key starts with an uppercase letter.

Hmm, but actually let me reconsider. The issue is the loop condition. Let me change it so that after parsing a property, we check if the next char starts a new property.

Actually, the simplest fix: the loop should continue while `s[index]` is an uppercase ASCII letter. Let me use that.

Wait, but keys must be uppercase. Let me check: `s[index].isupper()` — but that could match unicode uppercase too. For safety, let me check `s[index].isupper() and s[index].isascii()`. Actually, let me just check if it's an uppercase letter.

Actually, let me reconsider the whole approach. Let me look at the failing tests:

1. `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`: `(;A[a;b][foo]B[bar];C[baz])` — the issue is after parsing `A[a;b]`, index points at `[` (start of `foo`), then loop continues (since `[` is not `)` or `(`), then `_parse_key` starts at `[` and fails.

2. `test_two_child_trees`: `(;A[B](;B[C])(;C[D]))` — let me trace.
   - index 0: `(`, consume → 1
   - index 1: `;`, consume → 2
   - Parse node:
     - Parse key "A", index at `[` (position 3)
     - Parse value "B", index at `(` (position 6)
     - Loop condition: `s[6] == '('` → loop doesn't execute. Good.
   - Back in `_parse_group`: children loop:
     - index 6: `(`, parse child group → `(;B[C])`
     - index 10: `(`, parse child group → `(;C[D])`
     - index 14: `)`, stop
   - Consume `)`, index 15.
   - Return node, 15.
   
   Wait, that should work. Let me count indices.
   
   `(;A[B](;B[C])(;C[D]))`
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
   
   So after parsing node at index 2-5, index is 6. Loop in `_parse_group` at index 6: `(`, parse child → returns at index 12. Then index 12: `(`, parse child → returns at index 20. Then index 20: `)`, stop. Consume → 21. Return.
   
   That seems fine. Why does it fail? Let me check the `__eq__`. 
   
   Hmm, the assertion says `<SgfTree object> != <SgfTree object>`. Let me check the `__eq__` method.
   
   ```python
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
   ```
   
   This looks correct. So why the failure?
   
   Wait, maybe the issue is that `parse` returns something unexpected. Let me re-trace `test_two_nodes`: `(;A[B];B[C])`.
   - index 0: `(`, consume → 1
   - index 1: `;`, consume → 2
   - Parse node:
     - Parse key "A", index at `[` (3)
     - Parse value "B", index at `;` (6)
     - Loop condition: `s[6] == ';'` → not `)` and not `(`, so loop continues!
     - Parse key: starts at `;`... reads until `[`. `;B[C]` — reads `;B` as key? No wait. `_parse_key` reads from index 6 (`;`) until `[`. So key = ";B". That's not uppercase → raises error.
   
   Ah, so the issue is the `;` between nodes. In SGF, a `;` starts a new node within the same group. So `(;A[B];B[C])` is a tree with root `A[B]` and child `B[C]`.
   
   So my loop needs to handle `;` as a node separator. When we see `;`, we should parse a new child node.

So the real structure: A group contains a sequence of nodes separated by `;`. The first node is the root, subsequent nodes (after `;`) are children. Child groups `(...)` are also children (variations).

Let me restructure `_parse_group`:
- Consume `(`
- Parse first node (root) — must start with `;`
- Then loop: 
  - If `;`, parse a new child node
  - If `(`, parse a new child group
  - If `)`, stop
- Consume `)`

Let me rewrite:

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('

    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")

    node, index = _parse_node(s, index)
    children = [node]

    while index < len(s) and s[index] != ')':
        if s[index] == ';':
            index += 1  # consume ';'
            child, index = _parse_node(s, index)
            children.append(child)
        elif s[index] == '(':
            child, index = _parse_group(s, index)
            children.append(child)
        else:
            raise ValueError("properties without delimiter")

    if index >= len(s) or s[index] != ')':
        raise ValueError("tree missing")
    index += 1  # consume ')'

    return SgfTree(properties=node.properties, children=children), index
```

Wait, but the root node should be the parent, and the subsequent nodes/groups are its children. So `children = [node]` is wrong — the root node IS the tree, and children are appended to it.

Let me reconsider. The root node is `node`. Its children are the subsequent nodes and groups. So:

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('

    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")

    node, index = _parse_node(s, index)

    children = []
    while index < len(s) and s[index] != ')':
        if s[index] == ';':
            index += 1  # consume ';'
            child, index = _parse_node(s, index)
            children.append(child)
        elif s[index] == '(':
            child, index = _parse_group(s, index)
            children.append(child)
        else:
            raise ValueError("properties without delimiter")

    if index >= len(s) or s[index] != ')':
        raise ValueError("tree missing")
    index += 1  # consume ')'

    node.children = children
    return node, index
```

Now for `_parse_node`, the loop should parse properties until we hit `;`, `(`, or `)`.

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    while index < len(s) and s[index] != ';' and s[index] != ')' and s[index] != '(':
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        value, index = _parse_value(s, index)
        if key in properties:
            properties[key].append(value)
        else:
            properties[key] = [value]

    return SgfTree(properties=properties, children=[]), index
```

Now `_parse_key` reads until `[`. After parsing a value, index points at `[` of next property OR `;` OR `(` OR `)`. So the loop condition `s[index] != ';' and s[index] != ')' and s[index] != '('` correctly stops.

Wait, but there's still the issue: after `_parse_value`, index points at `[` (next property's bracket). The loop condition checks `s[index] != ';' and s[index] != ')' and s[index] != '('`. Since `s[index] == '['`, the loop continues. Then `_parse_key` is called with index at `[`. It reads until `[`, but the first char is `[`, so key = "" → error.

Hmm, that's the same problem as before. The issue is `_parse_key` starts at `[`.

Wait, no. Let me re-trace. After `_parse_value` for `A[a;b]`, index points at `[` (the `[` of `foo`). Then loop continues because `[` is not `;`, `)`, or `(`. Then `_parse_key` is called with index at `[`.

So I need `_parse_key` to handle starting at `[`? No. The real issue is the loop should not continue when we're at `[`.

Actually, the cleaner approach: `_parse_key` should be called and it reads the key which comes BEFORE `[`. So after a value, the next key (if any) starts with an uppercase letter, not `[`. So the loop should continue only if `s[index]` is an uppercase letter.

Let me change the loop condition in `_parse_node` to check for uppercase letter:

Actually, the standard SGF structure: properties are `KEY[VALUE]`. After a value, either another KEY or a node separator `;` or closing `)`. So the loop should continue while `s[index]` is an uppercase letter.

But wait, what about the case where after a value we're at `;`? Then we stop. At `(`? Stop. At `)`? Stop. At uppercase letter? Continue.

Let me use: `while index < len(s) and s[index].isupper()`. But `isupper()` on a non-letter returns False, and on a digit returns False. Good. But `isupper()` returns True for unicode uppercase too. Let me be safe and check `s[index].isascii() and s[index].isupper()`. Actually for the key parsing, keys are ASCII uppercase letters. Let me just check `s[index].isupper()`.

Hmm, but actually there might be an edge case. Let me think about whether keys can contain digits. In SGF, property keys are 2-4 uppercase ASCII letters. So checking `isupper()` should be fine.

Actually, let me reconsider. The cleanest and most robust approach: parse the key, and the key consists of uppercase letters. Let me keep `_parse_key` reading until `[`, but change the loop condition.

Let me use the loop condition: continue while we're at an uppercase letter.

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    while index < len(s) and s[index].isupper():
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        value, index = _parse_value(s, index)
        if key in properties:
            properties[key].append(value)
        else:
            properties[key] = [value]

    return SgfTree(properties=properties, children=[]), index
```

Now `_parse_key` reads from an uppercase letter until `[`. Good.

Let me verify with `(;A[a;b][foo]B[bar];C[baz])`:
- index 0: `(`, consume → 1
- index 1: `;`, consume → 2
- `_parse_node`:
  - index 2: `A` is uppercase, loop
    - `_parse_key`: reads "A", index at `[` (3)
    - `s[3] == '['`, parse value "a;b", index at `[` (7, the `[` of foo)
    - index 7: `foo`'s `[`... `s[7].isupper()`? `[` is not uppercase, loop stops.
  
  Wait, that's wrong. After parsing `A[a;b]`, index points at `[` of `foo`. `[` is not uppercase, so loop stops. But we haven't parsed `foo` yet!

Hmm. The problem is that after a value, the next property starts with `[`, not an uppercase letter. So checking `isupper()` doesn't work because the next thing after a value is `[`.

OK so I think the issue is fundamental. Let me reconsider.

The structure is: `KEY[VALUE]KEY[VALUE]...`. After each VALUE's `]`, either another KEY (uppercase letter) or a separator.

Wait no. After `A[a;b]`, the next is `[foo]`. So it's `A[a;b]` then `[foo]`? No! That's not right SGF.

Let me re-read the test: `(;A[a;b][foo]B[bar];C[baz])`. 

So `A` has two values: `a;b` and `foo`. The structure is `A[a;b][foo]`. So after `A[a;b]`, the next is `[foo]` which is another value for `A` (no key before it). Then `B[bar]`.

So the pattern is: KEY[VALUE][VALUE]... where multiple values can follow a key. So after a value, the next thing is either:
- `[` — another value for the same key
- an uppercase letter — a new key
- `;` — new node
- `)` — end
- `(` — child

So the loop should continue while `s[index]` is `[` or uppercase letter.

Let me reconsider. After parsing a value, index points at either `[` (next value) or uppercase letter (new key) or separator.

So loop condition: `while index < len(s) and (s[index].isupper() or s[index] == '[')`.

But then `_parse_key` needs to handle being called when index is at `[`? No. Let me restructure.

Actually, the cleanest: parse the key once, then parse values in a loop.

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    while index < len(s) and s[index].isupper():
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        properties[key] = values

    return SgfTree(properties=properties, children=[]), index
```

Now let me trace `(;A[a;b][foo]B[bar];C[baz])`:
- index 0: `(`, consume → 1
- index 1: `;`, consume → 2
- `_parse_node`:
  - index 2: `A` uppercase, loop
    - `_parse_key`: reads "A", index at `[` (3)
    - inner value loop: index 3 is `[`, parse value "a;b", index at `[` (7)
      - index 7 is `[`, parse value "foo", index at `B` (11)
      - index 11 is `B`, not `[`, stop
    - properties["A"] = ["a;b", "foo"]
  - index 11: `B` uppercase, loop
    - `_parse_key`: reads "B", index at `[` (12)
    - inner value loop: index 12 is `[`, parse value "bar", index at `;` (16)
    - properties["B"] = ["bar"]
  - index 16: `;`, not uppercase, stop
  - return node with properties {A: [a;b, foo], B: [bar]}, index 16
- Back in `_parse_group`:
  - index 16: `;`, so consume → 17, parse child node
    - `_parse_node`: index 17 is `;`? No wait. After consuming `;` at index 16, index is 17. `s[17]` is `C`. But `_parse_node` expects `s[index] == ';'`. 

Hmm, that's a problem. After the `;` separator, the next node starts with `;` again? No. Let me re-read.

`(;A[a;b][foo]B[bar];C[baz])`
- 0: `(`
- 1: `;`
- 2: `A`
- 3: `[`
- 4: `a`
- 5: `;`
- 6: `b`
- 7: `]`
- 8: `[`
- 9: `f`
- 10: `o`
- 11: `o`
- 12: `]`
- 13: `B`
- 14: `[`
- 15: `b`
- 16: `a`
- 17: `r`
- 18: `]`
- 19: `;`
- 20: `C`
- 21: `[`
- 22: `b`
- 23: `a`
- 24: `z`
- 25: `]`
- 26: `)`

So after parsing the root node, index is at 19 (`;`). In `_parse_group`, the loop:
- index 19: `;`, consume → 20, parse child node
  - `_parse_node`: index 20 is `C`. But `_parse_node` expects `s[index] == ';'`. Error!

So the issue is: after a `;` separator, the next node does NOT have a `;` prefix. The `;` is the separator. So `_parse_node` should consume the leading `;`, but when called as a child (after we already consumed the `;`), it shouldn't expect another `;`.

Let me reconsider the design. There are two cases:
1. First node in a group: starts with `;` (the `(` is followed by `;`).
2. Subsequent nodes: preceded by `;` separator which we consume before calling.

So `_parse_node` should NOT consume the leading `;`. The caller consumes it. Let me redesign.

Actually, let me make `_parse_node` assume the `;` has already been consumed. Then:

```python
def _parse_node(s, index):
    # index should point at the first property key (uppercase letter)
    # or we handle it appropriately
    properties = {}
    while index < len(s) and s[index].isupper():
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        properties[key] = values
    return SgfTree(properties=properties, children=[]), index
```

And `_parse_group`:

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('

    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    node = _parse_node(s, index)  # returns (SgfTree, index)
    node, index = node

    children = []
    while index < len(s) and s[index] != ')':
        if s[index] == ';':
            index += 1  # consume ';'
            child, index = _parse_node(s, index)
            children.append(child)
        elif s[index] == '(':
            child, index = _parse_group(s, index)
            children.append(child)
        else:
            raise ValueError("properties without delimiter")

    if index >= len(s) or s[index] != ')':
        raise ValueError("tree missing")
    index += 1  # consume ')'

    node.children = children
    return node, index
```

Wait, but there's a subtlety. After parsing the root node, the loop checks `s[index] != ')'`. If `s[index]` is `;` or `(`, we handle it. But what if `s[index]` is an uppercase letter? That shouldn't happen because `_parse_node` consumes all properties. But to be safe, the `else` clause raises an error.

Hmm, but actually, what if after the root node, we're at an uppercase letter? That would mean malformed input. The `else` raises "properties without delimiter". That's probably fine.

Let me also reconsider: the loop condition `while index < len(s) and s[index] != ')'`. If `s[index]` is `;`, we handle. If `(`, we handle. Otherwise (uppercase letter or other), the `else` raises. Actually, let me keep it clean.

Now let me re-trace `(;A[a;b][foo]B[bar];C[baz])`:
- index 0: `(`, consume → 1
- index 1: `;`, consume → 2
- `_parse_node` at index 2:
  - index 2: `A` uppercase
    - `_parse_key`: "A", index at `[` (3)
    - value loop: `[`, parse "a;b", index at `[` (8)
      - `[`, parse "foo", index at `B` (13)
      - `B` not `[`, stop
    - properties["A"] = ["a;b", "foo"]
  - index 13: `B` uppercase
    - `_parse_key`: "B", index at `[` (14)
    - value loop: `[`, parse "bar", index at `;` (19)
    - properties["B"] = ["bar"]
  - index 19: `;`, not uppercase, stop
  - return (node{A:[a;b,foo], B:[bar]}, 19)
- Back in `_parse_group` loop:
  - index 19: `;`, consume → 20, `_parse_node` at 20
    - index 20: `C` uppercase
      - `_parse_key`: "C", index at `[` (21)
      - value loop: `[`, parse "baz", index at `)` (26)
      - properties["C"] = ["baz"]
    - index 26: `)`, not uppercase, stop
    - return (node{C:[baz]}, 26)
  - children = [node{C:[baz]}]
  - index 26: `)`, stop loop
- Consume `)`, index 27
- node.children = [node{C:[baz]}]
- return (node, 27)

That matches the expected:
```python
SgfTree(
    properties={"A": ["a;b", "foo"], "B": ["bar"]},
    children=[SgfTree({"C": ["baz"]})],
)
```

Now let me trace `(;A[B];B[C])`:
- index 0: `(`, consume → 1
- index 1: `;`, consume → 2
- `_parse_node` at 2:
  - index 2: `A` uppercase
    - `_parse_key`: "A", index at `[` (3)
    - value loop: `[`, parse "B", index at `;` (6)
    - properties["A"] = ["B"]
  - index 6: `;`, not uppercase, stop
  - return (node{A:[B]}, 6)
- Back in `_parse_group` loop:
  - index 6: `;`, consume → 7, `_parse_node` at 7
    - index 7: `B` uppercase
      - `_parse_key`: "B", index at `[` (8)
      - value loop: `[`, parse "C", index at `)` (11)
      - properties["B"] = ["C"]
    - index 11: `)`, stop
    - return (node{B:[C]}, 11)
  - children = [node{B:[C]}]
  - index 11: `)`, stop
- Consume `)`, index 12
- return (node{A:[B]}, 12) with children=[node{B:[C]}]

Expected: `SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])`. 

Now `(;A[B](;B[C])(;C[D]))`:
- index 0: `(`, consume → 1
- index 1: `;`, consume → 2
- `_parse_node` at 2:
  - index 2: `A` uppercase
    - `_parse_key`: "A", index at `[` (3)
    - value loop: `[`, parse "B", index at `(` (6)
    - properties["A"] = ["B"]
  - index 6: `(`, not uppercase, stop
  - return (node{A:[B]}, 6)
- Back in `_parse_group` loop:
  - index 6: `(`, parse child group at 6
    - index 6: `(`, consume → 7
    - index 7: `;`, consume → 8
    - `_parse_node` at 8:
      - index 8: `B` uppercase
        - `_parse_key`: "B", index at `[` (9)
        - value loop: `[`, parse "C", index at `)` (12)
        - properties["B"] = ["C"]
      - index 12: `)`, stop
      - return (node{B:[C]}, 12)
    - loop: index 12: `)`, stop
    - consume `)`, index 13
    - return (node{B:[C]}, 13)
  - children = [node{B:[C]}]
  - index 13: `(`, parse child group at 13
    - similar, returns (node{C:[D]}, 20)
  - children = [node{B:[C]}, node{C:[D]}]
  - index 20: `)`, stop
- consume `)`, index 21
- return (node{A:[B]}, 21) with children=[node{B:[C]}, node{C:[D]}]

Expected: `SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]}), SgfTree({"C": ["D"]})])`. 

Now let me also handle the escape-related tests. Let me check `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`. That's probably `(;A[[][foo]B[bar])` or similar. My `_parse_value` handles `[` as a regular char (appends it). Let me verify.

In `_parse_value`, when `c == '['`, it's not `]`, not `\`, not `\n`, not whitespace, so it goes to else: append `[`, index += 1. Good.

`test_parentheses_in_property_value_don_t_need_to_be_escaped`: `(;A[()]...`. `(` and `)` are regular chars. Good.

`test_semicolon_in_property_value_doesn_t_need_to_be_escaped`: already traced, works.

Now let me also double check the `_parse_key` uppercase validation. The test `test_property_must_be_in_uppercase` or similar. Let me make sure my validation is right.

Actually wait, I removed the uppercase check from `_parse_key` in my new design? Let me re-add it. In `_parse_node`, the loop condition is `s[index].isupper()`. But that's just checking the first char. Let me keep the validation in `_parse_key`.

Hmm, actually the loop condition `s[index].isupper()` ensures we only enter the loop for uppercase first chars. But what about a key like `aB`? The loop enters because `a`... no wait, `a` is not uppercase, so the loop wouldn't enter. But then if we're at `a` and it's not `;`, `(`, `)`, we'd hit the `else` in `_parse_group` and raise. Hmm.

Actually, let me reconsider. The loop condition in `_parse_node` is `s[index].isupper()`. If the first char is not uppercase (e.g., lowercase), the loop doesn't enter, and we return. Then in `_parse_group`, if we're at a lowercase letter, the `else` raises "properties without delimiter". That's not the right error message for a lowercase key.

But actually, the test for lowercase keys — let me think. The test is probably `test_property_must_be_in_uppercase` with input like `(;a[b])`. Let me trace:
- index 0: `(`, consume → 1
- index 1: `;`, consume → 2
- `_parse_node` at 2:
  - index 2: `a`, `a.isupper()` is False, loop doesn't enter
  - return (node{}, 2)
- Back in `_parse_group` loop:
  - index 2: `a`, not `;`, not `(`, not `)`, so `else` raises "properties without delimiter"

Hmm, that gives the wrong error message. The expected is "property must be in uppercase".

Let me reconsider. Maybe I should not use `isupper()` in the loop condition, but instead use a broader condition and let `_parse_key` validate.

Let me use the loop condition: `while index < len(s) and s[index] != ';' and s[index] != ')' and s[index] != '('`. Then `_parse_key` validates uppercase.

But then the problem I had before: after a value, index points at `[` (next value) or uppercase letter (new key) or separator. If I loop while not separator/paren, then after a value at `[`, the loop continues, and `_parse_key` is called at `[`.

Hmm. So I need `_parse_key` to be called only at the start of a key (uppercase letter), and values handled separately.

Let me go with my earlier design where `_parse_node` has an outer loop for keys and inner loop for values:

```python
def _parse_node(s, index):
    properties = {}
    while index < len(s) and s[index].isupper():
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        properties[key] = values
    return SgfTree(properties=properties, children=[]), index
```

The issue is the loop condition `s[index].isupper()`. For a lowercase key `a`, this doesn't enter, and we return, then `_parse_group` raises the wrong error.

Hmm. Let me think about how to handle this. 

Option: Change the loop condition to check for any "property-like" start, then let `_parse_key` validate.

Actually, the cleanest: loop while `s[index]` is not a separator/paren, and inside, call `_parse_key` which validates. But `_parse_key` needs to start at an uppercase letter (or wherever the key is).

Wait, the issue is distinguishing between "start of key" and "start of value". A value starts with `[`. A key starts with an uppercase letter. So:

```python
def _parse_node(s, index):
    properties = {}
    while index < len(s) and s[index] != ';' and s[index] != ')' and s[index] != '(':
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        properties[key] = values
    return SgfTree(properties=properties, children=[]), index
```

Now, after a value, index points at `[` (next value) or uppercase letter (new key) or separator. The loop condition `s[index] != ';' and s[index] != ')' and s[index] != '('`:
- If `[`, loop continues → `_parse_key` called at `[` → reads until `[`, key = "" → error "property must be in uppercase" (because key == "").

Hmm, that gives "property must be in uppercase" for an empty key. Is that acceptable? Let me check the test for multiple values.

For `(;A[a;b][foo]B[bar])`:
- After parsing `A[a;b]`, index at `[` (of foo).
- Loop: `[` is not separator/paren, continue.
- `_parse_key` at `[`: reads until `[`, but first char is `[`, so key = "". Then `key == ''` → raise "property must be in uppercase".

But the test expects this to parse successfully! So this is wrong.

OK so the fundamental issue: after a value, the next thing could be another value (starting with `[`) or a new key (starting with uppercase letter). I need to handle these differently.

So the design with outer loop for keys and inner loop for values is correct:

```python
def _parse_node(s, index):
    properties = {}
    while index < len(s) and s[index].isupper():
        key, index = _parse_key(s, index)
        if index >= len(s) or s[index] != '[':
            raise ValueError("properties without delimiter")
        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        properties[key] = values
    return SgfTree(properties=properties, children=[]), index
```

The only issue is the lowercase key case. Let me handle that. When the loop condition `s[index].isupper()` is False but we're not at a separator/paren, it means we have a malformed key (lowercase or invalid). 

Hmm, but what error should we raise? Let me look at what tests exist. The failing tests don't include a lowercase key test in the list (17 passed). Let me check which tests pass. Actually, the test `test_property_must_be_in_uppercase` — is it in the passing 17 or failing 6? The failing 6 are:
- test_multiple_property_values
- test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
- test_parentheses_in_property_value_don_t_need_to_be_escaped
- test_semicolon_in_property_value_doesn_t_need_to_be_escaped
- test_two_child_trees
- test_two_nodes

So `test_property_must_be_in_uppercase` is among the 17 passing. So my current code handles it? Let me check. Actually, my current code (before this fix) has `_

Time is up. Stop thinking and write the final answer now.