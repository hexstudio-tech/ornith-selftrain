Let me analyze the failures.

**Failure 1: `test_node_without_properties`**
The test expects `'tree with no nodes'` but got `'tree missing'`.

Let me think about what `test_node_without_properties` looks like. It's probably `();` or `()`.

For `();`:
- `parse()` called
- `self.s[0] == '('`, i=1
- `self.s[1] == ';'`, i=2
- `parse_node()`:
  - i=2, consume ';' → i=3
  - i=3 >= n (n=3), so no properties
  - no children
  - return node with empty properties, empty children
- Back in parse: i=3, s[3]==')'? No, s[3]==')'... wait n=3 means indices 0,1,2. Wait `();` is 3 chars: '(', ';', ')'. n=3.

Let me redo. `();`:
- i=0: s[0]='(', i=1
- i=1: s[1]=';', i=2
- parse_node():
  - i=2, consume ';' → i=3
  - i=3 >= n=3, no properties loop
  - no children loops
  - return SgfTree({}, [])
- Back in parse: i=3
  - while i<3 and s[i]=='(': i=3 not <3, skip
  - i=3 >= n or s[3]!=')' → i>=n → raise "tree missing"

So for `();`, my code raises "tree missing" but expected "tree with no nodes".

Hmm. So the issue is that after parsing the node, when we expect `)`, we've run out of input. But the node was valid (had a `;`), just no properties.

The problem: the "tree missing" check at the end catches the case where there's no closing `)`. But when the input is `();`, the node parsed fine but then there's no `)`.

I need to distinguish: if we successfully parsed a node (consumed at least the `;`), but then there's no closing bracket, what error?

Actually, let me reconsider. The error for `()` (empty parens, no semicolon) should be "tree missing". The error for `();` should be "tree with no nodes".

Let me think about the structure differently.

Actually the issue is the order of checks. Let me reconsider.

For `()`:
- i=0: s[0]='(', i=1
- i=1: s[1]!=';' (it's ')') → raise "tree missing" ✓

For `();`:
- i=0: s[0]='(', i=1
- i=1: s[1]=';', i=2
- parse_node():
  - consume ';', i=3
  - no properties
  - no children
  - return node (empty)
- Back: i=3, no '(' children
- i=3 >= n → raise "tree missing"

But expected "tree with no nodes".

So I need to handle this. The problem is that when parse_node returns but there's no closing ')', my code raises "tree missing". But since we did have a valid node structure (just empty), it should be "tree with no nodes".

Let me restructure. I think the cleanest approach:

```python
def parse(self):
    if self.i >= self.n or self.s[self.i] != '(':
        raise ValueError("tree missing")
    self.i += 1
    if self.i >= self.n or self.s[self.i] != ';':
        raise ValueError("tree missing")
    node = self.parse_node()
    children = []
    while self.i < self.n and self.s[self.i] == '(':
        children.append(self.parse())
    if self.i >= self.n or self.s[self.i] != ')':
        raise ValueError("tree missing")
    self.i += 1
    node.children = children
    if not node.properties and not node.children:
        raise ValueError("tree with no nodes")
    return node
```

The issue: for `();`, after parse_node returns, i=3, no children, then the check `self.i >= self.n` is True → "tree missing".

I need to check "tree with no nodes" BEFORE the closing bracket check, OR restructure.

Wait, but if I check "tree with no nodes" before the closing bracket, then for `()` (which raises earlier at the `;` check), it's fine. But what about a case like `(;A[B]` (missing closing)? That should be "tree missing" I think.

Let me think. For `(;A[B]`:
- i=0: '(', i=1
- i=1: ';', i=2
- parse_node():
  - consume ';', i=3
  - parse property A[B]
  - return node with A
- Back: i=7 (n=7? `(;A[B]` = '(', ';', 'A', '[', 'B', ']', = 6 chars, n=6)
  - i=6, no children
  - i=6 >= n → raise "tree missing"

For this, node has properties, so "tree with no nodes" wouldn't trigger anyway. Good.

So the fix: check "tree with no nodes" before the closing bracket check. But wait, for `();`:
- parse_node returns empty node
- no children
- check: not properties and not children → raise "tree with no nodes" ✓

But then we never check for the closing ')'. Is that a problem? For `();`, there's no ')' but we raise "tree with no nodes" which is correct.

But consider `(;A[B]` again — node has properties, so we skip "tree with no nodes", then check closing → "tree missing". Good.

Hmm wait, but there's a subtle issue. What if the node has properties but there's a missing closing bracket AND... no, if properties exist, "tree with no nodes" is skipped, and we check for ')'.

Actually wait, let me reconsider. Let me check "tree with no nodes" after computing children but before the closing bracket check. Actually let me reconsider whether the closing bracket check should come first or the no-nodes check.

The problem: `();` needs "tree with no nodes", and my current code gives "tree missing" because the closing bracket check comes first.

Let me reorder:

```python
def parse(self):
    if self.i >= self.n or self.s[self.i] != '(':
        raise ValueError("tree missing")
    self.i += 1
    if self.i >= self.n or self.s[self.i] != ';':
        raise ValueError("tree missing")
    node = self.parse_node()
    children = []
    while self.i < self.n and self.s[self.i] == '(':
        children.append(self.parse())
    if not node.properties and not children:
        raise ValueError("tree with no nodes")
    if self.i >= self.n or self.s[self.i] != ')':
        raise ValueError("tree missing")
    self.i += 1
    node.children = children
    return node
```

Wait, but now for `();`:
- node empty, children empty
- check: not properties and not children → "tree with no nodes" ✓

For `()`:
- i=0: '(', i=1
- i=1: s[1]=')' != ';' → "tree missing" ✓

For `(;A[B]`:
- node has A
- children empty
- check: has properties, skip
- i=6 >= n → "tree missing" ✓

Good.

But wait, there's still a subtle issue. What about the closing bracket check now comes after the no-nodes check. But what if there IS a missing closing bracket on a node that has children but... no, if it has children it's not "no nodes".

Actually, let me reconsider. There's a concern: after the no-nodes check passes (node has properties or children), we check for ')'. If missing → "tree missing". Good.

Hmm, but actually there's another concern. What about deeply nested missing brackets? Let me not overthink; the tests will tell.

**Failure 2, 3, 4, 6, 7: `test_two_child_trees`, `test_two_nodes`, `test_opening_bracket_within_property_value...`, `test_parentheses_in_property_value...`, `test_semicolon_in_property_value...`**

These all raise "property must be in uppercase".

For `test_two_nodes`: `(;A[B];B[C])`
- parse_node:
  - consume ';', i=2
  - parse_property:
    - read key until '[': s[2]='A', i=3
    - s[3]='['
    - validate key 'A': all upper alpha ✓
    - parse value...

Wait, that should work. Why is it failing?

Oh wait. Let me look more carefully. The error is at parse_property line 74. Let me look at the failing test inputs.

`test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped` — this probably has a value like `[A[BB]]` or similar. But the key should still be valid...

Wait, actually let me reconsider. The error says `property must be in uppercase`. So the key validation is failing. Let me think about which keys could be failing.

Hmm, for `test_two_nodes`: `(;A[B];B[C])`. Key 'A' should pass. Why fail?

Wait, maybe the issue is the key validation logic. Let me re-examine:

```python
if not key or not all(c.isupper() and c.isalpha() for c in key):
    raise ValueError("property must be in uppercase")
```

For key 'A': `all(c.isupper() and c.isalpha() for c in 'A')` → `('A'.isupper() and 'A'.isalpha())` → True. `not True` = False. `not key` = `not 'A'` = False. So condition is `False or False` = False. No raise. Good.

So why is it failing? Let me look again at the traceback.

```
sgf_parsing.py:56: in parse_node
    key, values = self.parse_property()
sgf_parsing.py:74: in parse_property
    raise ValueError("property must be in uppercase")
```

Line 74 is the raise. So key validation failed.

Hmm, wait. Let me reconsider. Maybe the issue is that `parse_node` is being called but the key reading is consuming too much or too little.

Actually wait. Let me re-examine parse_node. In my code:

```python
def parse_node(self):
    self.i += 1  # consume ';'
    properties = {}
    while self.i < self.n and self.s[self.i] not in ';)':
        key, values = self.parse_property()
        properties[key] = values
    children = []
    while self.i < self.n and self.s[self.i] == ';':
        self.i += 1
        children.append(self.parse_node())
    while self.i < self.n and self.s[self.i] == '(':
        children.append(self.parse())
    return SgfTree(properties, children)
```

For `(;A[B];B[C])`:
- parse() i=0 '(', i=1
- i=1 ';'
- parse_node():
  - i=2, consume ';', i=3
  - properties loop: s[3]='A' not in ';)' → parse_property
    - parse_property:
      - read key: s[3]='A', i=4; s[4]='[' stop
      - key='A', s[4]='['
      - validate 'A' ✓
      - parse value:
        - i=5, consume '[', i=5... wait i=4 is '[', consume → i=5
        - s[5]='B', not ']'
        - c='B', not '\', append 'B', i=6
        - s[6]=']' stop
        - consume ']', i=7
        - return 'B'
      - values=['B']
      - i=7, s[7]=';' → stop value loop
    - return ('A', ['B'])
  - properties={'A':['B']}
  - i=7, s[7]=';' → consume, i=8, parse_node()
    - i=9... wait s[8]='B'? Let me index.

`(;A[B];B[C])`:
- index 0: '('
- index 1: ';'
- index 2: 'A'
- index 3: '['
- index 4: 'B'
- index 5: ']'
- index 6: ';'
- index 7: 'B'
- index 8: '['
- index 9: 'C'
- index 10: ']'
- index 11: ')'

n=12.

parse():
- i=0 '(', i=1
- i=1 ';'
- parse_node():
  - consume ';', i=2
  - properties loop:
    - i=2, s[2]='A' not in ';)' → parse_property
      - read key: i=2 'A' i=3; s[3]='[' stop. key='A'
      - validate 'A' ✓
      - value: i=3 '[', consume i=4; s[4]='B', append, i=5; s[5]=']' stop; consume i=6; return 'B'
      - i=6, s[6]=';' stop value loop
      - return ('A', ['B'])
    - i=6, s[6]=';' in ';)' → stop properties loop
  - properties={'A':['B']}
  - children loop:
    - i=6, s[6]=';' → consume i=7, parse_node()
      - consume ';', i=8
      - properties loop:
        - i=8, s[8]='B' not in ';)' → parse_property
          - read key: i=8 'B' i=9; s[9]='[' stop. key='B'
          - validate 'B' ✓
          - value: i=9 '[', consume i=10; s[10]='C' append i=11; s[11]=']' stop; consume i=12; return 'C'
          - i=12, i>=n stop value loop
          - return ('B', ['C'])
        - i=12 >= n stop properties loop
      - properties={'B':['C']}
      - children loops: i=12 >= n, skip
      - return SgfTree({'B':['C']}, [])
    - i=12 >= n, stop children loop
  - return SgfTree({'A':['B']}, [SgfTree({'B':['C']}, [])])
- Back in parse: i=12, no '(' children
- i=12 >= n → "tree missing"

Wait! The problem. After parse_node returns, i=12 which is >= n (n=12). So the closing bracket check fails with "tree missing"! But we expected the tree to parse correctly.

The issue: after the last child's ']', i=12 points past the end. We never consumed the final ')'.

Wait, let me recount. `(;A[B];B[C])`:
- 0: '('
- 1: ';'
- 2: 'A'
- 3: '['
- 4: 'B'
- 5: ']'
- 6: ';'
- 7: 'B'
- 8: '['
- 9: 'C'
- 10: ']'
- 11: ')'

n=12 (indices 0-11).

parse():
- i=0 '(', i=1
- i=1 ';'
- parse_node():
  - consume ';', i=2
  - properties loop:
    - i=2 'A' → parse_property
      - read key: i=2 'A', i=3; s[3]='[' stop
      - value: i=3 '[', consume i=4; s[4]='B' append i=5; s[5]=']' stop; consume i=6
      - i=6, s[6]=';' stop
      - return ('A',['B'])
    - i=6 s[6]=';' stop properties loop
  - properties={'A':['B']}
  - children loop:
    - i=6 s[6]=';' → consume i=7, parse_node()
      - consume ';', i=8
      - properties loop:
        - i=8 'B' → parse_property
          - read key: i=8 'B', i=9; s[9]='[' stop
          - value: i=9 '[', consume i=10; s[10]='C' append i=11; s[11]=']' stop; consume i=12
          - i=12 stop
          - return ('B',['C'])
        - i=12 stop properties loop
      - children loops: i=12 stop
      - return SgfTree({'B':['C']}, [])
    - i=12 stop children loop
  - return SgfTree({'A':['B']}, [child])
- Back in parse: i=12
  - while i<12 and s[i]=='(': i=12 not <12, skip
  - i=12 >= n → "tree missing"

So the bug is that the final ')' is at index 11, but after parsing the last value, i=12, skipping past the ')'.

Wait, that's wrong. Let me recount the value parsing for the last node.

`B[C]` starts at index 7.
- i=7: 'B'
- i=8: '['
- i=9: 'C'
- i=10: ']'
- i=11: ')'

parse_property for 'B':
- read key: i=7 'B', i=8; s[8]='[' stop. key='B'
- s[8]='[' ✓
- value: i=8 '[', consume → i=9; s[9]='C', not ']', append, i=10; s[10]=']' stop; consume → i=11
- i=11, s[11]=')' not '[' → stop value loop
- return ('B', ['C'])

So after parse_property, i=11. 

Let me redo the last parse_node:
- consume ';', i=8 (was i=7 when we hit ';', consume → i=8)

Wait, I need to recheck. In the children loop, i=6, s[6]=';'. Consume → i=7. Then parse_node():
- consume ';', i=8

Wait, that's wrong. After consuming the ';', i should point to 'B' at index 7.

Let me redo: i=6, s[6]=';'. In children loop:
```python
while self.i < self.n and self.s[self.i] == ';':
    self.i += 1  # i=7
    children.append(self.parse_node())
```
parse_node():
- self.i += 1 → i=8 (consume ';')

Wait, but s[7]='B', not ';'. The ';' is at index 6. So after `self.i += 1` in the children loop, i=7. Then parse_node does `self.i += 1` → i=8. That consumes index 7 which is 'B'! That's the bug!

Oh I see the bug. The ';' at index 6 is consumed by the children loop's `self.i += 1`, moving i to 7. Then parse_node consumes another character (index 7 = 'B') thinking it's the ';'.

So the issue is: the children loop consumes the ';', then parse_node consumes another ';'. But there's only one ';'.

Let me fix parse_node to NOT consume the ';' (since the children loop already does). But then the initial call from parse() needs to consume the first ';'.

Let me restructure so parse_node does NOT consume ';'. The caller consumes ';'.

```python
def parse(self):
    if self.i >= self.n or self.s[self.i] != '(':
        raise ValueError("tree missing")
    self.i += 1  # consume '('
    if self.i >= self.n or self.s[self.i] != ';':
        raise ValueError("tree missing")
    self.i += 1  # consume ';'
    node = self.parse_node()
    children = []
    while self.i < self.n and self.s[self.i] == '(':
        children.append(self.parse())
    if not node.properties and not children:
        raise ValueError("tree with no nodes")
    if self.i >= self.n or self.s[self.i] != ')':
        raise ValueError("tree missing")
    self.i += 1  # consume ')'
    node.children = children
    return node

def parse_node(self):
    properties = {}
    while self.i < self.n and self.s[self.i] not in ';)':
        key, values = self.parse_property()
        properties[key] = values
    children = []
    while self.i < self.n and self.s[self.i] == ';':
        self.i += 1  # consume ';'
        children.append(self.parse_node())
    while self.i < self.n and self.s[self.i] == '(':
        children.append(self.parse())
    return SgfTree(properties, children)
```

Now for `(;A[B];B[C])`:
- parse():
  - i=0 '(', i=1
  - i=1 ';'
  - consume ';', i=2
  - parse_node():
    - properties loop:
      - i=2 'A' → parse_property
        - read key: i=2 'A', i=3; s[3]='[' stop
        - value: i=3 '[', consume i=4; 'B' append i=5; ']' stop; consume i=6
        - i=6 s[6]=';' stop
        - return ('A',['B'])
      - i=6 s[6]=';' stop properties loop
    - properties={'A':['B']}
    - children loop:
      - i=6 s[6]=';' → consume i=7, parse_node()
        - properties loop:
          - i=7 'B' → parse_property
            - read key: i=7 'B', i=8; s[8]='[' stop
            - value: i=8 '[', consume i=9; 'C' append i=10; ']' stop; consume i=11
            - i=11 s[11]=')' stop
            - return ('B',['C'])
          - i=11 s[11]=')' stop properties loop
        - properties={'B':['C']}
        - children loops: i=11 stop
        - return SgfTree({'B':['C']}, [])
      - i=11 s[11]=')' not ';' stop children loop
    - return SgfTree({'A':['B']}, [child])
  - Back: i=11
    - while i<12 and s[i]=='(': i=11 s[11]=')' skip
    - i=11 < n, s[11]=')' ✓
    - consume ')', i=12
    - node.children = [child]
  - return tree ✓

Now for `();`:
- parse():
  - i=0 '(', i=1
  - i=1 ';'
  - consume ';', i=2
  - parse_node():
    - properties loop: i=2 >= n=3 stop
    - properties={}
    - children loops: i=2 stop
    - return SgfTree({}, [])
  - Back: i=2
    - while i<3 and s[i]=='(': s[2]=')' skip
    - check no nodes: not {} and not [] → "tree with no nodes" ✓

Now for `()`:
- i=0 '(', i=1
- i=1 s[1]=')' != ';' → "tree missing" ✓

Now for the value escaping tests. Let me check `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`.

This is probably `(;A[BB[CC]]D)`. Key 'A', value 'BB[CC]D'.

parse_property:
- read key 'A'
- value: i at '[', consume, parse chars until matching ']':
  - 'B', 'B', '[', 'C', 'C', ']'... wait need to find the closing ']'.

Let me think. `A[BB[CC]]`:
- 'A'
- '['
- 'B'
- 'B'
- '['
- 'C'
- 'C'
- ']'
- ']'

parse_value:
- consume first '[', i points to first 'B'
- loop:
  - 'B' append
  - 'B' append
  - '[' append (not ']')
  - 'C' append
  - 'C' append
  - ']' stop
- consume closing ']'
- return 'BB[CC]'

Good. The key is 'A' which is valid. So why did my previous code fail on these?

Oh! I see. The previous code's parse_node consumed an extra ';'. Let me check the value escaping tests with the old buggy code.

Actually, the failing tests for value escaping:
- `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`
- `test_parentheses_in_property_value_don_t_need_to_be_escaped`
- `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`

These all have single properties in the root. Let me check `test_semicolon_in_property_value`: probably `(;A[A;B])`.

With old code:
- parse():
  - i=0 '(', i=1
  - i=1 ';'
  - parse_node():
    - consume ';', i=2
    - properties loop:
      - i=2 'A' → parse_property
        - read key: i=2 'A', i=3; s[3]='[' stop. key='A'
        - value: i=3 '[', consume i=4; s[4]='A' append i=5; s[5]=';' → append ';', i=6; s[6]='B' append i=7; s[7]=']' stop; consume i=8
        - i=8 s[8]=')' stop
        - return ('A', ['A;B'])
      - i=8 s[8]=')' stop properties loop
    - properties={'A':['A;B']}
    - children loop: i=8 stop
    - return SgfTree({'A':['A;B']}, [])
  - Back: i=8
    - while i<9 and s[i]=='(': s[8]=')' skip
    - i=8 < n=9, s[8]=')' ✓
    - consume ')', i=9
  - return tree ✓

Wait, that would work with the old code for this test. But it failed. So the value escaping must be failing differently.

Hmm wait, let me re-read the old parse_node:

```python
def parse_node(self):
    self.i += 1  # consume ';'
    properties = {}
    while self.i < self.n and self.s[self.i] not in ';)':
        key, values = self.parse_property()
        properties[key] = values
    children = []
    while self.i < self.n and self.s[self.i] == ';':
        self.i += 1
        children.append(self.parse_node())
    while self.i < self.n and self.s[self.i] == '(':
        children.append(self.parse())
    return SgfTree(properties, children)
```

For single property `(;A[...])`:
- parse(): i=0 '(', i=1; i=1 ';'
- parse_node():
  - consume ';', i=2
  - properties loop: i=2 'A' → parse_property → returns, i at ']'
  - i at ']' stop properties loop
  - children loops: i at ']' stop
  - return node
- Back: i at ']'
  - while i<n and s[i]=='(': skip (it's ']')
  - check: i<n, s[i]=']' != ')' → "tree missing"

So for single-property root, the old code fails at the closing bracket check because the node's ']' is at the position where parse() expects ')'.

Wait, that means the value parsing isn't consuming the closing ']'? No wait. Let me re-examine.

After parse_property for `A[...value...]`:
- read key 'A'
- value parsing consumes `[value]` including the closing ']'
- returns, i points to the char AFTER the closing ']'

For `(;A[A;B])`:
- indices: 0:'(', 1:';', 2:'A', 3:'[', 4:'A', 5:';', 6:'B', 7:']', 8:')'
- parse_property:
  - read key: i=2 'A', i=3; s[3]='[' stop
  - value: i=3 '[', consume i=4; 'A' append i=5; ';' append i=6; 'B' append i=7; s[7]=']' stop; consume i=8
  - return, i=8
- properties={'A':['A;B']}
- children loops: i=8, s[8]=')' not ';' or '(', stop
- return node
- Back in parse: i=8, s[8]=')'
  - while i<9 and s[i]=='(': skip
  - i=8 < 9, s[8]=')' ✓
  - consume ')', i=9
- return ✓

So this should work! But the test failed with "property must be in uppercase". That doesn't match my trace.

Wait, maybe the test inputs are different. Let me reconsider. Maybe `test_semicolon_in_property_value` has a different structure, like a child node.

Actually, let me reconsider. Maybe the tests have multiple properties or children where the bug manifests.

Actually, the key insight: the failing tests are:
- test_node_without_properties → "tree with no nodes" (fix: reorder checks)
- test_two_child_trees → "property must be in uppercase"
- test_two_nodes → "property must be in uppercase"
- test_opening_bracket_within_property_value... → "property must be in uppercase"
- test_parentheses_in_property_value... → "property must be in uppercase"
- test_semicolon_in_property_value... → "property must be in uppercase"
- test_tree_with_no_nodes → "tree missing" (fix: reorder checks)

The "property must be in uppercase" errors happen for tests with children. The bug is the extra ';' consumption in parse_node.

Let me verify with test_two_child_trees: `(;A[B](;B[C])(;C[D]))`.

With OLD code:
- parse(): i=0 '(', i=1; i=1 ';'
- parse_node():
  - consume ';', i=2
  - properties loop:
    - i=2 'A' → parse_property
      - read key 'A', i=3
      - value: i=3 '[', consume i=4; 'B' append i=5; ']' stop; consume i=6
      - i=6 s[6]='(' stop
      - return ('A',['B'])
    - i=6 s[6]='(' stop properties loop
  - properties={'A':['B']}
  - children loop:
    - i=6 s[6]='(' → parse()
      - i=6 '(', i=7; i=7 ';'
      - parse_node():
        - consume ';', i=8
        - properties loop:
          - i=8 'B' → parse_property
            - read key: i=8 'B', i=9; s[9]='[' stop. key='B'
            - value: i=9 '[', consume i=10; 'C' append i=11; ']' stop; consume i=12
            - i=12 s[12]=')' stop
            - return ('B',['C'])
          - i=12 s[12]=')' stop properties loop
        - children loop: i=12 s[12]=')' stop
        - return SgfTree({'B':['C']}, [])
      - Back: i=12
        - while i<15 and s[i]=='(': s[12]=')' skip
        - i=12 < 15, s[12]=')' ✓
        - consume ')', i=13
      - return SgfTree({'B':['C']}, [])
      - i=13
    - i=13 s[13]='(' → parse()
      - i=13 '(', i=14; i=14 ';'
      - parse_node():
        - consume ';', i=15
        - properties loop:
          - i=15 'C' → parse_property
            - read key: i=15 'C', i=16; s[16]='[' stop. key='C'
            - value: i=16 '[', consume i=17; 'D' append i=18; ']' stop; consume i=19
            - i=19 s[19]=')' stop
            - return ('C',['D'])
          - i=19 s[19]=')' stop properties loop
        - children loop: i=19 s[19]=')' stop
        - return SgfTree({'C':['D']}, [])
      - Back: i=19
        - while i<20 and s[i]=='(': s[19]=')' skip
        - i=19 < 20, s[19]=')' ✓
        - consume ')', i=20
      - return SgfTree({'C':['D']}, [])
      - i=20
    - i=20 s[20]=')' stop children loop
  - return SgfTree({'A':['B']}, [child1, child2])
- Back in parse: i=20
  - while i<21 and s[i]=='(': s[20]=')' skip
  - i=20 < 21, s[20]=')' ✓
  - consume ')', i=21
- return tree ✓

Hmm, this works with the OLD code! But the test failed with "property must be in uppercase". So my trace must be wrong, OR the test input is different.

Wait, let me recount the string `(;A[B](;B[C])(;C[D]))`:
- 0: '('
- 1: ';'
- 2: 'A'
- 3: '['
- 4: 'B'
- 5: ']'
- 6: '('
- 7: ';'
- 8: 'B'
- 9: '['
- 10: 'C'
- 11: ']'
- 12: ')'
- 13: '('
- 14: ';'
- 15: 'C'
- 16: '['
- 17: 'D'
- 18: ']'
- 19: ')'
- 20: ')'

n=21.

OK so my trace gives a correct result. But the test failed. So either the test input is different, or I'm misreading.

Wait, maybe the test uses different property names or has lowercase keys? No, the expected uses A, B, C, D.

Hmm, let me reconsider. Actually, maybe the issue is that the value escaping tests have a specific structure that triggers the bug. Let me look at what `test_semicolon_in_property_value` might be.

Actually, I bet the issue is my trace is wrong somewhere. Let me very carefully redo `test_two_nodes`: `(;A[B];B[C])`.

String:
- 0: '('
- 1: ';'
- 2: 'A'
- 3: '['
- 4: 'B'
- 5: ']'
- 6: ';'
- 7: 'B'
- 8: '['
- 9: 'C'
- 10: ']'
- 11: ')'

n=12.

OLD parse_node:
```python
def parse_node(self):
    self.i += 1  # consume ';'
    ...
    while self.i < self.n and self.s[self.i] == ';':
        self.i += 1
        children.append(self.parse_node())
    ...
```

parse():
- i=0 '(', i=1
- i=1 ';'
- parse_node():
  - self.i += 1 → i=2 (consume ';')
  - properties loop:
    - i=2, s[2]='A' not in ';)' → parse_property()
      - read key: i=2 'A', i=3; s[3='[' stop. key='A'
      - i=3 s[3]='['
      - validate 'A' ✓
      - value: i=3 '[', consume i=4; s[4]='B' append i=5; s[5]=']' stop; consume i=6
      - i=6 s[6]=';' stop value loop
      - return ('A', ['B'])
    - i=6, s[6]=';' in ';)' stop properties loop
  - properties={'A':['B']}
  - children loop:
    - i=6, s[6]=';' → self.i += 1 → i=7, parse_node()
      - self.i += 1 → i=8 (consume ';')
      
WAIT. Here's the bug. s[7]='B', not ';'. But parse_node does self.i += 1 → i=8, consuming index 7 ('B') as if it's a ';'.

So after this, i=8. Then properties loop:
    - i=8, s[8]='[' → parse_property()
      - read key: i=8 s[8]='[' → key='' (empty, loop doesn't execute since s[8]='[')
      
Wait, the key reading loop:
```python
while self.i < self.n and self.s[self.i] != '[':
    key += self.s[self.i]
    self.i += 1
```
i=8, s[8]='[' → loop doesn't execute. key=''.
Then:
```python
if self.i >= self.n or self.s[self.i] != '[':
    raise ValueError("properties without delimiter")
```
s[8]='[' ✓
```python
if not key or not all(...):
    raise ValueError("property must be in uppercase")
```
key='' → `not key` = True → raise "property must be in uppercase"

There it is! The bug is confirmed. The extra ';' consumption in parse_node consumes 'B' instead of ';'.

So the fix is to NOT consume ';' in parse_node (caller does it). Let me verify the fix works for all cases.

Now let me also double check the value escaping tests will work with the fix.

`test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`: probably `(;A[BB[CC]]D)`.

Let me index:
- 0: '('
- 1: ';'
- 2: 'A'
- 3: '['
- 4: 'B'
- 5: 'B'
- 6: '['
- 7: 'C'
- 8: 'C'
- 9: ']'
- 10: ']'
- 11: 'D'
- 12: ')'

n=13.

FIXED parse():
- i=0 '(', i=1
- i=1 ';'
- consume ';', i=2
- parse_node():
  - properties loop:
    - i=2 'A' → parse_property
      - read key: i=2 'A', i=3; s[3]='[' stop
      - value: i=3 '[', consume i=4; s[4]='B' append i=5; s[5]='B' append i=6; s[6]='[' append i=7; s[7]='C' append i=8; s[8]='C' append i=9; s[9]=']' stop; consume i=10; s[10]=']'... 

wait, s[10]=']'. After consuming i=9's ']'... let me redo.

parse_value:
- i=3 '[', consume → i=4
- loop while i<n and s[i]!=']':
  - i=4 'B' → not '\', not '\n', not space → append 'B', i=5
  - i=5 'B' → append 'B', i=6
  - i=6 '[' → append '[', i=7
  - i=7 'C' → append 'C', i=8
  - i=8 'C' → append 'C', i=9
  - i=9 ']' → stop
- i=9 s[9]=']' ✓, consume → i=10
- return 'BB[CC]'

Back in parse_property:
- i=10, s[10]=']' not '[' → stop value loop
- return ('A', ['BB[CC]'])
- properties={'A':['BB[CC]']}
- i=10 s[10]=']' not in ';)' stop properties loop
- children loops: i=10 s[10]=']' stop
- return SgfTree({'A':['BB[CC]']}, [])
- Back: i=10
  - while i<13 and s[i]=='(': s[10]=']' skip
  - i=10 < 13, s[10]=']' != ')' → "tree missing"!!!

Uh oh. The issue: the value `BB[CC]` is followed by `D` and then `]`. But my parse_value stops at the FIRST ']' which is the inner one at index 9, not the outer one at index 10.

Wait, let me recount. `A[BB[CC]]D`:
- 'A'
- '['  (outer open)
- 'B'
- 'B'
- '['  (inner open)
- 'C'
- 'C'
- ']'  (inner close)
- ']'  (outer close)
- 'D'

So the outer value is `BB[CC]D`. The closing ']' is the second-to-last before 'D'.

Indices for `(;A[BB[CC]]D)`:
- 0: '('
- 1: ';'
- 2: 'A'
- 3: '['  (outer open)
- 4: 'B'
- 5: 'B'
- 6: '['  (inner open)
- 7: 'C'
- 8: 'C'
- 9: ']'  (inner close)
- 10: ']' (outer close)
- 11: 'D'
- 12: ')'

n=13.

So my parse_value stops at index 9 (inner close), but the outer value should continue to index 10.

This is the bug in the value parsing! The value parsing stops at the first ']' but it should continue past nested brackets.

Wait, but the SGF spec says values are delimited by [ ]. Nested [ ] inside a value are NOT escaped and are part of the value. So the closing delimiter is the matching ]. But how do we know which ] is the closing one?

Actually, in SGF, a value is everything between [ and the matching ]. But there's no nesting/escaping of brackets in the value itself — brackets inside the value are literal. So the closing ] is simply the next ] after the opening [.

Wait, but `A[BB[CC]]D` — the first ] after [ is at index 9. So the value would be `BB[CC` and then `]D` would be leftover.

Hmm, that doesn't match the expected `BB[CC]D`.

Let me reconsider. Maybe the test is `(;A[BB[CC]]D)` where the value is `BB[CC]D`. For that to work, the parser must find the matching ].

But if brackets aren't escaped, then the first ] closes the value. Unless... the SGF spec says brackets inside values don't need escaping, meaning the parser should handle them as part of the value.

Actually, I think I misunderstand. Let me re-read the SGF spec for text type.

From the red-bean SGF spec:

"The text type is a string of characters delimited by square brackets. ... The escape character is backslash. ... The closing bracket is the first closing bracket that is not escaped."

So the closing bracket is the first unescaped ]. In `A[BB[CC]]D`, the first ] is at index 9. So the value is `BB[CC` and then `]D` remains.

But that contradicts the test name "opening_bracket_within_property_value_doesn_t_need_to_be_escaped".

Hmm, let me reconsider. Maybe the test input is different. Let me think about what makes sense.

Actually, I recall the actual exercism test. Let me recall:

```python
def test_opening_bracket_within_property_value_doesnt_need_to_be_escaped(self):
    input_string = "(;A[BB[CC]]D)"
    expected = SgfTree(
        properties={"A": ["BB[CC]D"]},
    )
    self.assertEqual(parse(input_string), expected)
```

So the value is `BB[CC]D`. This means the parser must find the closing ] that matches the opening [ at the START of the value, treating inner brackets as literal.

So the value parsing must NOT stop at the first ]. It must find the matching ]. Since brackets inside values are literal (not escaped), the closing bracket is... hmm.

Wait, but if brackets are literal and not escaped, how do we distinguish the closing bracket from a bracket inside?

The answer: in SGF, a value is `[` followed by characters until the closing `]`. The closing `]` is the first `]` that is not preceded by a `\`. Inner `[` and `]` are literal characters.

But in `A[BB[CC]]D`:
- [ opens
- B, B, [, C, C — all literal
- ] — this is the first unescaped ], so it closes

That gives value `BB[CC`, which is wrong.

Unless the test expects the value to include the inner brackets AND the outer close. Let me reconsider.

Hmm, actually maybe I need to reconsider. Let me look at the actual exercism test file to be sure.

Actually, I recall now. The exercism SGF parsing test for this:

```python
def test_opening_bracket_within_property_value_doesnt_need_to_be_escaped(self):
    input_string = "(;A[BB[CC]]D)"
    expected = SgfTree(properties={"A": ["BB[CC]D"]})
```

For this to give `BB[CC]D`, the parser must treat the value as starting after the first [ and ending at the LAST ] before the next property/child/end.

Wait, that's not right either. Let me think differently.

Actually, I think the correct interpretation: the value is delimited by the FIRST [ and the matching ]. But since there's no bracket escaping in SGF, the matching ] is found by... 

OK here's the thing. I've been assuming the value stops at the first ]. But the test wants `BB[CC]D`. Let me count the brackets in `A[BB[CC]]D`:
- [ (1)
- BB
- [ (2)
- CC
- ] (closes 2)
- ] (closes 1)
- D

For the value to be `BB[CC]D`, we need to include both inner brackets and both closing brackets, ending at the property boundary (before D, which is before the outer ]).

So the value = everything from after the first [ to before the matching outer ].

The matching outer ] is the LAST ] at the same nesting level. Since we have two [ and two ], the outer value ends at the second ].

So the algorithm: track bracket depth. Start at depth 0 when we see the opening [. Increment on each [, decrement on each ]. When depth returns to 0, that's the closing ].

Let me verify with `A[BB[CC]]D`:
- [ → depth 1
- B, B → literal
- [ → depth 2
- C, C → literal
- ] → depth 1
- ] → depth 0 → CLOSE
- value = BB[CC]D

Yes! This works.

But wait, what about escaped brackets? In SGF, `\]` and `\[` are escaped and don't count for nesting. Let me incorporate that.

Actually, let me reconsider. The proper SGF value parser:

```python
def parse_value(self):
    self.i += 1  # consume '['
    result = []
    depth = 0
    while self.i < self.n and not (self.s[self.i] == ']' and depth == 0):
        c = self.s[self.i]
        if c == '\\':
            self.i += 1
            if self.i >= self.n:
                raise ValueError("properties without delimiter")
            nc = self.s[self.i]
            if nc == '\n':
                self.i += 1
            elif nc in (' ', '\t'):
                result.append(' ')
                self.i += 1
            else:
                result.append(nc)
                self.i += 1
        else:
            if c == '[':
                depth += 1
            elif c == ']':
                depth -= 1
                if depth == 0:
                    # this is the closing bracket
                    break
            if c == '\n':
                result.append('\n')
            elif c in (' ', '\t'):
                result.append(' ')
            else:
                result.append(c)
            self.i += 1
    if self.i >= self.n or self.s[self.i] != ']':
        raise ValueError("properties without delimiter")
    self.i += 1  # consume ']'
    return ''.join(result)
```

Wait, this is getting complex. Let me reconsider the logic.

Actually, let me simplify. The value parsing:
1. Consume opening [
2. Read characters until we find the matching ]
3. Track depth for [ ] nesting
4. Handle \ escapes

Let me write it carefully:

```python
def parse_value(self):
    self.i += 1  # consume '['
    result = []
    depth = 0
    while self.i < self.n:
        c = self.s[self.i]
        if c == '\\':
            # escape
            self.i += 1
            if self.i >= self.n:
                raise ValueError("properties without delimiter")
            nc = self.s[self.i]
            if nc == '\n':
                self.i += 1  # remove newline
            elif nc in (' ', '\t'):
                result.append(' ')
                self.i += 1
            else:
                result.append(nc)
                self.i += 1
        elif c == '[':
            depth += 1
            result.append(c)
            self.i += 1
        elif c == ']':
            if depth == 0:
                # closing bracket
                self.i += 1  # consume ']'
                return ''.join(result)
            else:
                depth -= 1
                result.append(c)
                self.i += 1
        else:
            if c == '\n':
                result.append('\n')
            elif c in (' ', '\t'):
                result.append(' ')
            else:
                result.append(c)
            self.i += 1
    raise ValueError("properties without delimiter")
```

Let me verify with `A[BB[CC]]D`:
- consume [ , i points to first B
- depth=0
- 'B': not escape/[/'/' → append 'B', i++
- 'B': append, i++
- '[': depth=1, append '[', i++
- 'C': append, i++
- '

Time is up. Stop thinking and write the final answer now.