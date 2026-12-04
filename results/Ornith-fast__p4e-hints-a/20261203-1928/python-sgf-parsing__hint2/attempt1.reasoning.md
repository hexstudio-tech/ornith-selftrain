Let me analyze the failures.

The issue is in `_parse_node`. Let me trace through the logic.

The problem: In `_parse_node`, I loop while `s[index] != ')' and s[index] != '('`. But this is wrong because within a node, after parsing properties, we might encounter another `;` which starts a new node. Actually, let me think about the SGF structure.

In SGF, a node is `;` followed by properties. The properties belong to that node. Then children follow. But actually, the issue is that multiple `;` can appear in sequence? No.

Wait, let me look at the failing test:

```
test_semicolon_in_property_value_doesn_t_need_to_be_escaped
input_string = "(;A[a;b][foo]B[bar];C[baz])"
expected = SgfTree(
    properties={"A": ["a;b", "foo"], "B": ["bar"]},
    children=[SgfTree({"C": ["baz"]})],
)
```

So the input is `(;A[a;b][foo]B[bar];C[baz])`. 

The root node has properties A (with values "a;b" and "foo") and B (with value "bar"). Then there's a child node with property C.

So the `;` after `B[bar]` starts a new node (child). So my loop in `_parse_node` needs to stop when it encounters `;` (which starts a new node).

Let me re-examine. The structure is:
- `(` - start group
- `;` - start root node
- `A[a;b]` - property A, value "a;b"
- `[foo]` - property A, value "foo"
- `B[bar]` - property B, value "bar"
- `;` - start new node (child)
- `C[baz]` - property C, value "baz"
- `)` - end group

So the root node's properties are A and B. Then the `;` indicates the start of a child node.

So in `_parse_node`, the loop should stop when it encounters `;` (start of next node), `)`, or `(` (start of child group).

Let me fix the loop condition in `_parse_node`:

```python
while index < len(s) and s[index] != ')' and s[index] != '(' and s[index] != ';':
```

Wait, but the reviewer says:
- sgf_parsing.py, lines 73-81: follow this loop on `(;A[b][c][d])`.

Let me trace `(;A[b][c][d])`:
- index 0: `(`
- index 1: `;`
- index 2: `A`
- ...

`_parse_node` starts at index 1 (the `;`). Consume `;`, index = 2.

Loop: index=2, s[2]='A', not `)`, `(`, so continue.
- `_parse_key`: start=2, scan until `[`. s[3]='[', so key = s[2:3] = "A". index=3.
- s[3]='[', good.
- `_parse_value`: index=3, consume `[`, index=4. Scan for `]`. s[4]='b', s[5]=']'. So value="b", index=6.
- properties["A"] = ["b"]

Loop: index=6, s[6]='[', not `)`, `(`, continue.
- `_parse_key`: start=6, scan until `[`. But s[6]='[' already. So key = s[6:6] = "". Then key == '' raises "property must be in uppercase".

That's the bug! When we have `A[b][c][d]`, after the first value `[b]`, the next `[c]` should be a continuation of property A (multiple values), NOT a new key.

So the loop in `_parse_node` needs to handle the case where after a value, the next character is `[` (another value for the same property). In that case, we should NOT parse a new key; instead, we should append to the last property's value list.

Let me reconsider the structure of `_parse_node`.

The loop should be:
- While we're not at `)`, `(`, or `;`:
  - If the current char is `[`, it's a continuation value for the previous property.
  - Otherwise, it's a new key.

Let me rewrite:

```python
def _parse_node(s, index):
    # s[index] must be ';'
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    while index < len(s) and s[index] not in ');(':
        if s[index] == '[':
            # continuation value for previous property
            key = list(properties.keys())[-1]
            value, index = _parse_value(s, index)
            properties[key].append(value)
        else:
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

Wait, but there's a subtlety. The `_parse_value` function consumes the `[` itself. Let me check.

In `_parse_value`, I start by checking `s[index] == '['` and consuming it. So when I call `_parse_value` for a continuation, index points at `[`, and it consumes it.

Let me re-trace `(;A[b][c][d])`:
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `[`
- index 4: `b`
- index 5: `]`
- index 6: `[`
- index 7: `c`
- index 8: `]`
- index 9: `[`
- index 10: `d`
- index 11: `]`

`_parse_node` at index 1. Consume `;`, index=2.

Loop: index=2, s[2]='A', not in `);(`. Not `[`. So parse key.
- `_parse_key`: start=2, scan until `[`. s[3]='['. key = "A". index=3.
- s[3]='[', good.
- `_parse_value`: index=3, consume `[`, index=4. Scan: s[4]='b', s[5]=']'. value="b", index=6.
- properties["A"] = ["b"]

Loop: index=6, s[6]='[', not in `);(`. It IS `[`. So continuation.
- key = last key = "A"
- `_parse_value`: index=6, consume `[`, index=7. Scan: s[7]='c', s[8]=']'. value="c", index=9.
- properties["A"].append("c") -> ["b", "c"]

Loop: index=9, s[9]='[', not in `);(`. It IS `[`. Continuation.
- key = "A"
- `_parse_value`: index=9, consume `[`, index=10. Scan: s[10]='d', s[11]=']'. value="d", index=12.
- properties["A"].append("d") -> ["b", "c", "d"]

Loop: index=12, index >= len(s) (len=12). Exit loop.

Return node with properties {"A": ["b", "c", "d"]}, index=12.

Then back in `_parse_group`, index=12, s[12]=')'. Good. Consume `)`, index=13.

Return node, index=13.

Then in `parse`, index=13 == len(s)=13. Good.

Now let me check the semicolon test:
`(;A[a;b][foo]B[bar];C[baz])`
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `[`
- index 4: `a`
- index 5: `;`
- index 6: `b`
- index 7: `]`
- index 8: `[`
- index 9: `f`
- index 10: `o`
- index 11: `o`
- index 12: `]`
- index 13: `B`
- index 14: `[`
- index 15: `b`
- index 16: `a`
- index 17: `r`
- index 18: `]`
- index 19: `;`
- index 20: `C`
- index 21: `[`
- index 22: `b`
- index 23: `a`
- index 24: `z`
- index 25: `]`
- index 26: `)`

`_parse_node` at index 1. Consume `;`, index=2.

Loop: index=2, s[2]='A', not in `);(`. Not `[`. Parse key.
- key="A", index=3.
- s[3]='[', good.
- `_parse_value`: index=3, consume `[`, index=4. Scan: s[4]='a', s[5]=';' (not special in value), s[6]='b', s[7]=']'. value="a;b", index=8.
- properties["A"] = ["a;b"]

Loop: index=8, s[8]='[', not in `);(`. It IS `[`. Continuation.
- key = "A"
- `_parse_value`: index=8, consume `[`, index=9. Scan: s[9]='f', s[10]='o', s[11]='o', s[12]=']'. value="foo", index=13.
- properties["A"].append("foo") -> ["a;b", "foo"]

Loop: index=13, s[13]='B', not in `);(`. Not `[`. Parse key.
- key="B", index=14.
- s[14]='[', good.
- `_parse_value`: index=14, consume `[`, index=15. Scan: s[15]='b', s[16]='a', s[17]='r', s[18]=']'. value="bar", index=19.
- properties["B"] = ["bar"]

Loop: index=19, s[19]=';', in `);(`. Exit loop.

Return node with properties {"A": ["a;b", "foo"], "B": ["bar"]}, index=19.

Back in `_parse_group`, index=19, s[19]=';'. Not `(`, so no children yet. Wait, let me check the loop in `_parse_group`:

```python
while index < len(s) and s[index] == '(':
    child, index = _parse_group(s, index)
    children.append(child)
```

s[19]=';', not '('. So no children added. Then check `)`:
```python
if index >= len(s) or s[index] != ')':
    raise ValueError("properties without delimiter")
```

s[19]=';', not ')'. So it raises "properties without delimiter". That's wrong!

The issue: the child node `;C[baz]` is a node, not a group. In SGF, a child is a node. Let me reconsider the structure.

Actually, in SGF, the structure is:
- A group is `(...)` containing a sequence of nodes and child groups.
- A node is `;` followed by properties.
- A child group is `(...)` containing a sequence of nodes.

Wait, actually the way SGF works:
- `( ;node1 ;node2 ( ;child1 ) ( ;child2 ) )`

Hmm, let me think again. The standard is:

```
(
  ;root node properties
  ;root node properties
  ( ;variation 1
    ;variation 1 properties
    ( ;variation 1.1 )
  )
  ( ;variation 2
    ;variation 2 properties
  )
)
```

So within a group `(...)`, after the first node, subsequent `;` nodes are children of the current node. And `(...)` are also children (variations).

Wait, that's the key insight. A `;` node directly inside a group (after the first) is a child of the previous node. And `(...)` groups are also children.

So in `_parse_group`, after parsing the first node, I need to handle both `;` (new child node) and `(` (new child group).

Let me reconsider. The structure within a group:
- First `;` node = the root of this group.
- Then a sequence of: either `;` nodes (children) or `(...)` groups (children).

So `_parse_group` should:
1. Parse `(`.
2. Parse first `;` node (root).
3. Loop: while next char is `;` or `(`:
   - If `;`, parse a child node.
   - If `(`, parse a child group.
4. Parse `)`.

Let me rewrite `_parse_group`:

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('

    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")

    node, index = _parse_node(s, index)

    children = []
    while index < len(s) and (s[index] == ';' or s[index] == '('):
        if s[index] == ';':
            child, index = _parse_node(s, index)
        else:
            child, index = _parse_group(s, index)
        children.append(child)

    if index >= len(s) or s[index] != ')':
        raise ValueError("properties without delimiter")
    index += 1  # consume ')'

    return node, index
```

Let me re-trace `(;A[a;b][foo]B[bar];C[baz])`:
- index 0: `(`
- index 1: `;`
- ...
- index 19: `;`
- index 20: `C`
- index 21: `[`
- index 22-24: `baz`
- index 25: `]`
- index 26: `)`

`_parse_group` at index 0. Consume `(`, index=1.
- s[1]=';', good.
- `_parse_node` at index 1. Returns node {"A": ["a;b", "foo"], "B": ["bar"]}, index=19.

Children loop: index=19, s[19]=';'. Parse child node.
- `_parse_node` at index 19. Consume `;`, index=20.
  - Loop: index=20, s[20]='C', not in `);(`. Not `[`. Parse key.
    - key="C", index=21.
    - s[21]='[', good.
    - `_parse_value`: index=21, consume `[`, index=22. Scan: s[22]='b', s[23]='a', s[24]='z', s[25]=']'. value="baz", index=26.
    - properties["C"] = ["baz"]
  - Loop: index=26, s[26]=')', in `);(`. Exit.
  - Return node {"C": ["baz"]}, index=26.
- children = [node {"C": ["baz"]}]

Children loop: index=26, s[26]=')', not `;` or `(`. Exit.

Check `)`: s[26]=')', good. Consume `)`, index=27.

Return node, index=27.

In `parse`, index=27 == len(s)=27. Good.

Now let me check `test_two_nodes`:
`(;A[B];B[C])`
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `[`
- index 4: `B`
- index 5: `]`
- index 6: `;`
- index 7: `B`
- index 8: `[`
- index 9: `C`
- index 10: `]`
- index 11: `)`

`_parse_group` at index 0. Consume `(`, index=1.
- s[1]=';', good.
- `_parse_node` at index 1. Consume `;`, index=2.
  - Loop: index=2, s[2]='A'. Parse key "A", index=3.
    - `_parse_value`: index=3, consume `[`, index=4. value="B", index=6.
    - properties["A"] = ["B"]
  - Loop: index=6, s[6]=';', in `);(`. Exit.
  - Return node {"A": ["B"]}, index=6.

Children loop: index=6, s[6]=';'. Parse child node.
- `_parse_node` at index 6. Consume `;`, index=7.
  - Loop: index=7, s[7]='B'. Parse key "B", index=8.
    - `_parse_value`: index=8, consume `[`, index=9. value="C", index=11.
    - properties["B"] = ["C"]
  - Loop: index=11, s[11]=')', exit.
  - Return node {"B": ["C"]}, index=11.
- children = [node {"B": ["C"]}]

Children loop: index=11, s[11]=')'. Exit.

Check `)`: good. Consume `)`, index=12.

Return node, index=12. len(s)=12. Good.

Now `test_two_child_trees`:
`;A[B](;B[C])(;C[D])`
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `[`
- index 4: `B`
- index 5: `]`
- index 6: `(`
- index 7: `;`
- index 8: `B`
- index 9: `[`
- index 10: `C`
- index 11: `]`
- index 12: `)`
- index 13: `(`
- index 14: `;`
- index 15: `C`
- index 16: `[`
- index 17: `D`
- index 18: `]`
- index 19: `)`

`_parse_group` at index 0. Consume `(`, index=1.
- s[1]=';', good.
- `_parse_node` at index 1. Consume `;`, index=2.
  - Parse key "A", index=3. `_parse_value`: value="B", index=6.
  - properties["A"] = ["B"]
  - Loop: index=6, s[6]='(', in the exit set `);(`. Exit.
  - Return node {"A": ["B"]}, index=6.

Children loop: index=6, s[6]='('. Parse child group.
- `_parse_group` at index 6. Consume `(`, index=7.
  - s[7]=';', good.
  - `_parse_node` at index 7. Consume `;`, index=8.
    - Parse key "B", index=9. `_parse_value`: value="C", index=12.
    - properties["B"] = ["C"]
    - Loop: index=12, s[12]=')'. Exit.
    - Return node {"B": ["C"]}, index=12.
  - Children loop: index=12, s[12]=')'. Exit.
  - Check `)`: good. Consume `)`, index=13.
  - Return node {"B": ["C"]}, index=13.
- children = [node {"B": ["C"]}]

Children loop: index=13, s[13]='('. Parse child group.
- `_parse_group` at index 13. Consume `(`, index=14.
  - s[14]=';', good.
  - `_parse_node` at index 14. Consume `;`, index=15.
    - Parse key "C", index=16. `_parse_value`: value="D", index=19.
    - properties["C"] = ["D"]
    - Loop: index=19, s[19]=')'. Exit.
    - Return node {"C": ["D"]}, index=19.
  - Children loop: index=19, s[19]=')'. Exit.
  - Check `)`: good. Consume `)`, index=20.
  - Return node {"C": ["D"]}, index=20.
- children = [node {"B": ["C"]}, node {"C": ["D"]}]

Children loop: index=20, index >= len(s)=20. Exit.

Check `)`: index=20 >= len(s)=20. raise ValueError("properties without delimiter").

Hmm, that's a problem. After the last `)`, index=20 which is at the end. But we haven't consumed the closing `)` of the outer group yet.

Wait, let me recount. The string is `(;A[B](;B[C])(;C[D]))`. Let me recount the length.

`(;A[B](;B[C])(;C[D]))`

Let me count character by character:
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

So len(s) = 21. Let me recount.

`(;A[B](;B[C])(;C[D]))`

Position 0: `(`
Position 1: `;`
Position 2: `A`
Position 3: `[`
Position 4: `B`
Position 5: `]`
Position 6: `(`
Position 7: `;`
Position 8: `B`
Position 9: `[`
Position 10: `C`
Position 11: `]`
Position 12: `)`
Position 13: `(`
Position 14: `;`
Position 15: `C`
Position 16: `[`
Position 17: `D`
Position 18: `]`
Position 19: `)`
Position 20: `)`

So len(s) = 21. I miscounted earlier. So after the last child group, index=20, s[20]=')'.

Children loop: index=20, s[20]=')'. Not `;` or `(`. Exit.

Check `)`: s[20]=')'. Good. Consume `)`, index=21.

Return node, index=21. len(s)=21. Good.

Great, that works.

Now let me check the other failing tests:
- test_multiple_property_values
- test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
- test_parentheses_in_property_value_don_t_need_to_be_escaped
- test_semicolon_in_property_value_doesn_t_need_to_be_escaped

Let me look at test_multiple_property_values. The input is probably `(;FF[4];AB[aa][ab][ba])`.

Let me trace `(;FF[4];AB[aa][ab][ba])`:
- index 0: `(`
- index 1: `;`
- index 2: `F`
- index 3: `F`
- index 4: `[`
- index 5: `4`
- index 6: `]`
- index 7: `;`
- index 8: `A`
- index 9: `B`
- index 10: `[`
- index 11: `a`
- index 12: `a`
- index 13: `]`
- index 14: `[`
- index 15: `a`
- index 16: `b`
- index 17: `]`
- index 18: `[`
- index 19: `b`
- index 20: `a`
- index 21: `]`
- index 22: `)`

`_parse_group` at index 0. Consume `(`, index=1.
- s[1]=';', good.
- `_parse_node` at index 1. Consume `;`, index=2.
  - Loop: index=2, s[2]='F'. Parse key.
    - `_parse_key`: start=2, scan until `[`. s[4]='['. key = s[2:4] = "FF". index=4.
    - s[4]='[', good.
    - `_parse_value`: index=4, consume `[`, index=5. value="4", index=6.
    - properties["FF"] = ["4"]
  - Loop: index=6, s[6]=']', not in `);(`. Not `[`. Parse key.
    - `_parse_key`: start=6, scan until `[`. s[10]='['. key = s[6:10] = "]AB". index=10.
    - key = "]AB", not upper. raise "property must be in uppercase".

Bug! After the value `]`, the loop continues but the next char is `]` (the closing bracket of the previous value). The loop condition `s[index] not in ');('` allows `]` through.

Hmm. So the issue is that after parsing a value, the next character is `]` (already consumed by `_parse_value`)? No wait. Let me re-check.

`_parse_value` consumes the closing `]`. So after `_parse_value` for FF[4], index=6. s[6]=']'? No.

Wait, let me recount. FF[4]:
- index 2: `F`
- index 3: `F`
- index 4: `[`
- index 5: `4`
- index 6: `]`

`_parse_value` at index 4: consume `[`, index=5. Scan: s[5]='4', s[6]=']'. value="4", index=7.

Oh I miscounted. `_parse_value` consumes the `]` and returns index=7. So after parsing FF[4], index=7.

Let me redo. `_parse_value`:
```python
def _parse_value(s, index):
    if index >= len(s) or s[index] != '[':
        raise ValueError("properties without delimiter")
    index += 1  # consume '['
    result = []
    while index < len(s):
        c = s[index]
        if c == ']':
            index += 1  # consume ']'
            return ''.join(result), index
        ...
```

So for FF[4], index starts at 4 (the `[`). Consume `[`, index=5. c=s[5]='4', not `]`. Append '4'. index=6. c=s[6]=']'. Consume `]`, index=7. Return "4", index=7.

OK so after FF[4], index=7. s[7]=';'. 

Loop: index=7, s[7]=';', in `);(`. Exit.

Return node {"FF": ["4"]}, index=7.

Children loop: index=7, s[7]=';'. Parse child node.
- `_parse_node` at index 7. Consume `;`, index=8.
  - Loop: index=8, s[8]='A'. Parse key.
    - `_parse_key`: start=8, scan until `[`. s[10]='['. key = s[8:10] = "AB". index=10.
    - s[10]='[', good.
    - `_parse_value`: index=10, consume `[`, index=11. Scan: s[11]='a', s[12]='a', s[13]=']'. value="aa", index=14.
    - properties["AB"] = ["aa"]
  - Loop: index=14, s[14]='[', not in `);(`. It IS `[`. Continuation.
    - key = "AB"
    - `_parse_value`: index=14, consume `[`, index=15. Scan: s[15]='a', s[16]='b', s[17]=']'. value="ab", index=18.
    - properties["AB"].append("ab") -> ["aa", "ab"]
  - Loop: index=18, s[18]='[', not in `);(`. It IS `[`. Continuation.
    - key = "AB"
    - `_parse_value`: index=18, consume `[`, index=19. Scan: s[19]='b', s[20]='a', s[21]=']'. value="ba", index=22.
    - properties["AB"].append("ba") -> ["aa", "ab", "ba"]
  - Loop: index=22, s[22]=')', exit.
  - Return node {"AB": ["aa", "ab", "ba"]}, index=22.
- children = [node {"AB": [...]}]

Children loop: index=22, s[22]=')'. Exit.

Check `)`: s[22]=')'. Good. Consume `)`, index=23.

Return node, index=23. len(s)=23. Good.

OK so my earlier concern was unfounded because `_parse_value` consumes the `]`. Good.

Now let me check the escape tests.

test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped:
Input probably `(;A[\[foo])` or similar. Let me think. The test name says "opening bracket within property value doesn't need to be escaped". So input might be `(;A[\[foo])`.

Hmm, actually let me think about what the input is. In the test file, the string literal would be `";A\\[foo"` which represents `;A\[foo`. So the input string is `(;A\[foo])`.

Let me trace `(;A\[foo])`:
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `\`
- index 4: `[`
- index 5: `f`
- index 6: `o`
- index 7: `o`
- index 8: `]`
- index 9: `)`

`_parse_node` at index 1. Consume `;`, index=2.
- Loop: index=2, s[2]='A'. Parse key.
  - `_parse_key`: start=2, scan until `[`. s[4]='['. key = s[2:4] = "A". index=4.
  - s[4]='[', good.
  - `_parse_value`: index=4, consume `[`, index=5. Scan:
    - c=s[5]='f'. Not `]`, not `\`, not `\n`, not space. Append 'f'. index=6.
    - c=s[6]='o'. Append. index=7.
    - c=s[7]='o'. Append. index=8.
    - c=s[8]=']'. Consume, index=9. Return "foo", index=9.
  - properties["A"] = ["foo"]

Hmm wait, but the input has `\` at index 3 and `[` at index 4. The key parsing scans from index 2 until `[`. It finds `[` at index 4. So key = s[2:4] = "A". Good. Then `_parse_value` at index 4 consumes `[`.

But wait, the `\` at index 3 is part of the key scanning? No. The key is "A" (indices 2-3). The `\` is at index 3. So key = s[2:4]... wait, s[2]='A', s[3]='\\', s[4]='['. So `_parse_key` scans from index 2. s[2]='A' != '[', index=3. s[3]='\\' != '[', index=4. s[4]='[', stop. key = s[2:4] = "A\\". 

Hmm, that's "A\" which includes the backslash. That's wrong.

Wait, let me reconsider. The key should be "A", but the scanning includes the backslash.

Hmm, this is a problem. Let me reconsider the test.

Actually, wait. Let me reconsider. The test is "opening bracket within property value doesn't need to be escaped". So the `[` is inside the value, not the key. Let me reconsider the input.

If the input is `(;A[\[foo])`, then:
- The key is "A".
- The value starts at the first `[` (index 3).
- The value is `\[foo`, where `\[` is an escaped `[`, so the value is "[foo".

Let me recount with input `(;A[\[foo])`:
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `[`
- index 4: `\`
- index 5: `[`
- index 6: `f`
- index 7: `o`
- index 8: `o`
- index 9: `]`
- index 10: `)`

`_parse_node` at index 1. Consume `;`, index=2.
- Loop: index=2, s[2]='A'. Parse key.
  - `_parse_key`: start=2, scan until `[`. s[3]='['. key = s[2:3] = "A". index=3.
  - s[3]='[', good.
  - `_parse_value`: index=3, consume `[`, index=4. Scan:
    - c=s[4]='\\'. It's `\`. index+=1 -> index=5. next_c=s[5]='['. Not `\n`, not space. Append '['. index=6.
    - c=s[6]='f'. Append. index=7.
    - c=s[7]='o'. Append. index=8.
    - c=s[8]='o'. Append. index=9.
    - c=s[9]=']'. Consume, index=10. Return "[foo", index=10.
  - properties["A"] = ["[foo"]
- Loop: index=10, s[10]=')'. Exit.
- Return node {"A": ["[foo"]}, index=10.

OK so the input must be `(;A[\[foo])` with the `[` at index 3 being the value delimiter. My earlier confusion was because I placed the `\` at index 3. Let me not worry about exact indices; the logic seems right.

Now test_parentheses_in_property_value_don_t_need_to_be_escaped:
Input probably `(;A[)])` or `(;A[)foo])`. The value contains `)`.

Let me trace `(;A[)foo])`:
- index 0: `(`
- index 1: `;`
- index 2: `A`
- index 3: `[`
- index 4: `)`
- index 5: `f`
- index 6: `o`
- index 7: `o`
- index 8: `]`
- index 9: `)`

`_parse_value` at index 3: consume `[`, index=4. Scan:
- c=s[4]=')'. Not `]`, not `\`, not `\n`, not space. Append ')'. index=5.
- c=s[5]='f'. Append. index=6.
- ... 
- c=s[8]=']'. Consume, index=9. Return ")foo", index=9.

Good.

Now, there's still the reviewer's note: "lines 52-56: what happens when a node is followed directly by another `;` node?"

This refers to the `_parse_group` children loop. In my original code, the loop only handled `(`. Now I've added handling for `;`. Let me make sure this is correct.

Actually wait, let me re-read the reviewer's note. "lines 52-56: what happens when a node is followed directly by another `;` node?" This is about the case where after a node, there's another `;` node directly. In SGF, this means the second `;` node is a child of the first. My updated `_parse_group` handles this.

Let me also double check the `_parse_node` loop now handles the case correctly. Let me re-read the reviewer's note about lines 73-81: "follow this loop on `(;A[b][c][d])`". This is about the continuation values. My updated `_parse_node` handles this with the `if s[index] == '['` branch.

Now let me also reconsider: what about the loop condition in `_parse_node`? I changed it to `s[index] not in ');('`. But now with the `[` handling, when we encounter `[` we treat it as a continuation. Let me make sure the loop condition is right.

Actually, let me reconsider. The loop condition should stop when we hit `)`, `(`, or `;`. Within the loop:
- If `[`, it's a continuation value.


Time is up. Stop thinking and write the final answer now.