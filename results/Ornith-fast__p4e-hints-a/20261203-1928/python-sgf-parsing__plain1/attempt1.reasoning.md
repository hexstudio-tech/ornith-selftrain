Let me analyze the failures.

The issue is in `_parse_node`. The current logic parses properties until it hits `)` or `(`. But the problem is that a node can contain multiple properties, and after a property's value is parsed, the next thing could be another property key (starting with uppercase letters) OR a child group `(`.

Wait, let me look at the failing tests.

Test `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`:
```
input_string = "(;A[a;b][foo]B[bar];C[baz])"
expected = SgfTree(
    properties={"A": ["a;b", "foo"], "B": ["bar"]},
    children=[SgfTree({"C": ["baz"]})],
)
```

So the root node has properties A (with two values), B. Then there's a child node with property C.

The issue: In `_parse_node`, I loop while `s[index] != ')' and s[index] != '('`. But when parsing `A[a;b][foo]B[bar]`, after parsing `A[a;b]` and `A[foo]`, the next char is `B`, which is not `)` or `(`, so we continue parsing. We parse key `B`, then value `[bar]`. Then next char is `;`... wait no.

Wait, let me re-read. The input is `(;A[a;b][foo]B[bar];C[baz])`.

After `(`, we have `;A[a;b][foo]B[bar];C[baz]`.

In `_parse_node`, index starts at 1 (after `;`). We parse key `A`, value `a;b`. Then index points at `[`. We parse key... wait, let me re-trace.

Actually the loop in `_parse_node`:
```python
while index < len(s) and s[index] != ')' and s[index] != '(':
    key, index = _parse_key(s, index)
    ...
```

After parsing `A[a;b]`, index points at `[` (the second `[`). The loop condition checks `s[index] != ')' and s[index] != '('`. `[` is neither, so we continue. We call `_parse_key` at index pointing at `[`. 

`_parse_key` scans from `[` until it finds `[`... but the first char is already `[`, so `start = index`, and the while loop `s[index] != '['` immediately stops. So `key = s[start:index]` = empty string. Then `key == ''` raises "property must be in uppercase".

That's the bug. The loop condition should stop when we encounter `[` (start of a new property value) too, because a property value starts with `[`.

Let me reconsider. The structure of a node is:
```
;prop[value]prop[value]...
```

So after a value `]`, the next thing is either another property (uppercase key followed by `[`) or a child group `(` or the end `)`.

So the loop should continue while we're not at `)`, `(`, or `[`.

Let me fix the loop condition:
```python
while index < len(s) and s[index] not in ')][':
```

Wait, but that would stop at `[` which is correct because after a value we either have another property key or a child. Actually, let me think again.

After parsing a value, index points right after `]`. The next char could be:
- `[` — hmm, no. After a value `]`, the next property starts with an uppercase key, not directly with `[`. So the next char would be the first letter of the next key.
- `(` — child group
- `)` — end of node

Wait, but actually can there be consecutive values like `A[a][b]`? Yes! In the test `test_multiple_property_values`, we have `A[a;b][foo]` — two values for A. So after `A[a;b]`, index points at `[`, and we need to parse another value for the same key A.

So the loop needs to handle: after a value, we might see `[` (another value for the same key) or an uppercase key (new property) or `(` (child) or `)` (end).

So the loop condition should be: continue while `s[index]` is not `)` and not `(`. But we need to detect whether the next is a new property key or another value.

Hmm, let me reconsider. The issue is distinguishing between:
- Another value for the same key: starts with `[`
- A new property: starts with uppercase letter

Actually, the cleanest approach: after parsing a value, check the next char. If it's `[`, parse another value for the current key. If it's an uppercase letter, parse a new property. If it's `(` or `)`, stop.

Let me restructure `_parse_node`:

```python
def _parse_node(s, index):
    # s[index] must be ';'
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    current_key = None
    while index < len(s) and s[index] not in '(':
        if s[index] == '[':
            # another value for current key
            if current_key is None:
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key].append(value)
        else:
            # new property key
            key, index = _parse_key(s, index)
            current_key = key
            if index >= len(s) or s[index] != '[':
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key] = [value]

    return SgfTree(properties=properties, children=[]), index
```

Wait, but the loop condition `s[index] not in '('` — we also need to stop at `)`. But `)` should only appear at the end. Let me think.

Actually, after the last property value, the next char is `)`. So the loop should stop at `)` too. Let me use `s[index] not in '(['`. But wait, we also need to handle the case where after a value we hit `)`.

Hmm, let me reconsider. Let me use a cleaner approach.

Actually, let me reconsider the whole thing. The loop should continue as long as there's more to parse in this node. A node ends when we hit `)` (end of node) or `(` (start of child). Within a node, properties and values alternate.

Let me think about what characters can appear:
- `;` — start of node (consumed before loop)
- Uppercase letters — property keys
- `[` — start of value
- `]` — end of value
- `(` — start of child
- `)` — end of node

So the loop:
```python
while index < len(s) and s[index] not in '([':
```

This stops at `(` or `)`. Inside the loop:
- If `s[index] == '['`, it's another value for the current key.
- Otherwise, it's a new property key.

But wait, there's a subtlety. What if we're at the start and the first char isn't an uppercase letter? That would be caught by `_parse_key` returning empty or non-uppercase.

Let me trace through `(;A[a;b][foo]B[bar];C[baz])`:
- index 0: `(`, consumed in `_parse_group`
- index 1: `;`, consumed in `_parse_node`
- index 2: `A` — new property. Parse key `A` (index now at `[`). Parse value `a;b` (index now at `[`). properties = {A: ["a;b"]}, current_key = A.
- index at second `[`: it's `[`, so another value. Parse value `foo` (index now at `B`). properties = {A: ["a;b", "foo"]}.
- index at `B`: not `[`, so new property. Parse key `B` (index at `[`). Parse value `bar` (index at `;`). properties = {A: [...], B: ["bar"]}.
- index at `;`: not `[`, not `(`, not `)`. So we try to parse a new property key starting at `;`. `_parse_key` scans from `;` until `[`. It finds `[` after `C`. key = `C`. Wait, `;` is not uppercase...

Hmm, the `;` between `B[bar]` and `C[baz]`. In the input `(;A[a;b][foo]B[bar];C[baz])`, there's a `;` before `C`. 

Wait, is that `;` a node separator? In SGF, `;` separates nodes. But within a single node, properties don't have `;` separators. Let me re-read the test.

```
input_string = "(;A[a;b][foo]B[bar];C[baz])"
expected = SgfTree(
    properties={"A": ["a;b", "foo"], "B": ["bar"]},
    children=[SgfTree({"C": ["baz"]})],
)
```

So the `;` before `C` starts a new child node! So `C[baz]` is in a child node, not in the root node.

So the structure is:
- Root node: properties A (two values), B.
- Child node (started by `;`): property C.

So my `_parse_node` loop should stop at `;` too! Because `;` starts a new node (child).

Let me reconsider. The loop condition should stop at `;`, `(`, or `)`.

```python
while index < len(s) and s[index] not in ';([':
```

Let me re-trace:
- index at `;` (after `B[bar]`): loop stops. Return node with properties {A: [...], B: [...]}.
- Back in `_parse_group`, index points at `;`. But the child loop checks `s[index] == '('`. It's `;`, not `(`. So no child parsed!

That's wrong. The `;` needs to be handled as a new child node.

Hmm, so `_parse_group` needs to handle `;` as well. Let me reconsider the structure.

In SGF:
```
( ;node1 ;node2 ... (;child1)(;child2) )
```

Actually the structure is:
```
( ;rootnode (;variation1)(variation2) ... )
```

Wait, let me look at the SGF spec structure. A tree is:
```
tree = "(" node group* ")"
group = ";" node group*  |  "(" tree ")"
```

Hmm, actually let me think about this differently.

The root is `(` then `;` then node properties, then children.

Children can be either:
- `;` followed by node properties (a sibling node / new variation at same level)
- `(` followed by a tree (a child tree)

So in `_parse_group`, after parsing the root node, we parse children. Each child is either:
- `;node` — a new node at this level
- `(tree)` — a nested tree

Let me reconsider. Let me look at the test cases:

`test_two_nodes`:
```
input_string = "(;A[B];B[C])"
expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
```

So `(;A[B];B[C])` — root has A, then `;B[C]` is a child node with B.

`test_semicolon...`:
```
input_string = "(;A[a;b][foo]B[bar];C[baz])"
expected = SgfTree(
    properties={"A": ["a;b", "foo"], "B": ["bar"]},
    children=[SgfTree({"C": ["baz"]})],
)
```

So `;C[baz]` is a child node.

So in `_parse_group`, after the root node, we need to parse children which can start with `;` or `(`.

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
    while index < len(s) and s[index] in ';(':
        if s[index] == ';':
            index += 1  # consume ';'
            child, index = _parse_node(s, index)
            children.append(child)
        else:  # s[index] == '('
            child, index = _parse_group(s, index)
            children.append(child)

    if index >= len(s) or s[index] != ')':
        raise ValueError("properties without delimiter")
    index += 1  # consume ')'

    return node, index
```

Wait, but there's an issue. When we parse a child with `;`, we call `_parse_node`. But `_parse_node` expects the current char to be `;`. Let me make `_parse_node` handle that.

Actually, let me reconsider. Let me have `_parse_node` consume the leading `;`.

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'
    ...
```

And in `_parse_group`, when we see `;`, we call `_parse_node` directly (which consumes the `;`).

Let me rewrite:

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('

    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")

    node, index = _parse_node(s, index)  # _parse_node consumes ';'

    children = []
    while index < len(s) and s[index] in ';(':
        if s[index] == ';':
            child, index = _parse_node(s, index)
            children.append(child)
        else:  # s[index] == '('
            child, index = _parse_group(s, index)
            children.append(child)

    if index >= len(s) or s[index] != ')':
        raise ValueError("properties without delimiter")
    index += 1  # consume ')'

    return node, index
```

Now `_parse_node`:

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    current_key = None
    while index < len(s) and s[index] not in ';([':
        if s[index] == '[':
            if current_key is None:
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key].append(value)
        else:
            key, index = _parse_key(s, index)
            current_key = key
            if index >= len(s) or s[index] != '[':
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key] = [value]

    return SgfTree(properties=properties, children=[]), index
```

Wait, there's still an issue. The loop condition `s[index] not in ';(['` — but what about when we're parsing a value and we hit `;`? No, `_parse_value` consumes until `]`. So after a value, index points after `]`.

Let me trace `(;A[a;b][foo]B[bar];C[baz])`:
- `_parse_group`: index 0 `(`, consume → index 1.
- index 1 `;`, ok.
- `_parse_node`: index 1 `;`, consume → index 2.
  - Loop: index 2 `A`, not in `;([`. Not `[`. Parse key `A` → index at `[` (index 3). Parse value `a;b` → index at `[` (index 7). properties = {A: ["a;b"]}, current_key = A.
  - Loop: index 7 `[`, not in `;([`. It's `[`. Parse value `foo` → index at `B` (index 11). properties = {A: ["a;b", "foo"]}.
  - Loop: index 11 `B`, not in `;([`. Parse key `B` → index at `[` (index 12). Parse value `bar` → index at `;` (index 16). properties = {A: [...], B: ["bar"]}.
  - Loop: index 16 `;`, in `;([`. Stop.
  - Return node {A: [...], B: [...]}, index 16.
- Back in `_parse_group`: index 16 `;`, in `;(`. Parse child.
  - `_parse_node`: index 16 `;`, consume → index 17.
    - Loop: index 17 `C`, not in `;([`. Parse key `C` → index at `[` (index 18). Parse value `baz` → index at `)` (index 22). properties = {C: ["baz"]}.
    - Loop: index 22 `)`, in `;([`. Stop.
    - Return node {C: ["baz"]}, index 22.
  - children = [node C].
- Loop: index 22 `)`, not in `;(`. Stop.
- index 22 `)`, ok. consume → index 23.
- Return node, index 23.
- Back in `parse`: index 23 == len(s) (23). OK.

The length of `(;A[a;b][foo]B[bar];C[baz])` is 23. Let me count: `(` `;` `A` `[` `a` `;` `b` `]` `[` `f` `o` `o` `]` `B` `[` `b` `a` `r` `]` `;` `C` `[` `b` `a` `z` `]` `)`. That's 26 chars. Hmm, let me recount.

`;A[a;b][foo]B[bar];C[baz]`
- `;` 1
- `A` 2
- `[` 3
- `a` 4
- `;` 5
- `b` 6
- `]` 7
- `[` 8
- `f` 9
- `o` 10
- `o` 11
- `]` 12
- `B` 13
- `[` 14
- `b` 15
- `a` 16
- `r` 17
- `]` 18
- `;` 19
- `C` 20
- `[` 21
- `b` 22
- `a` 23
- `z` 24
- `]` 25

Plus `(` and `)` = 27 total.

OK the exact index doesn't matter, the logic is what matters. Let me just verify the logic is correct.

Now let me check the value parsing. The value `a;b` contains a `;`. In `_parse_value`, we scan until `]`. The `;` is just a regular char, appended. Good.

Now, `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`:
```
input_string = "(;A[a[b]c]B[d])"
```
Wait, I don't know the exact test. Let me think. The test name suggests an opening bracket `[` within a property value doesn't need to be escaped. So `A[a[b]c]` — value is `a[b]c`? Hmm, but then how do we know where the value ends?

Actually, in SGF, `[` inside a value must be escaped with `\`. But the test says it doesn't need to be escaped... Let me reconsider.

Hmm wait. Let me re-read. Actually maybe the test is `A[abc]` where... no.

Let me think about `test_parentheses_in_property_value_don_t_need_to_be_escaped`. Value contains `(` or `)`. E.g., `A[a(b)c]`. In `_parse_value`, we scan until `]`. The `(` and `)` are regular chars. Good.

For `test_opening_bracket...`, value contains `[`. E.g., `A[a[b]c]`. In `_parse_value`, we scan until `]`. The first `]` would end the value prematurely! So `A[a[b]` would give value `a[b`, then `c]`... that's wrong.

Hmm, wait. Let me reconsider. Maybe the test uses escaped bracket. Let me look at the actual test names again:

- `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`

Hmm, "doesn't need to be escaped". So the value contains a literal `[` that is NOT escaped, and it should be parsed correctly. But that's ambiguous...

Actually, wait. Let me reconsider. Maybe I'm misreading. Let me think about what the actual test inputs are.

Actually, I recall this exercism exercise. Let me recall the test cases.

The test `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`:
```python
def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
    input_string = "(;A[a[b]c]B[d])"
    expected = SgfTree(
        properties={"A": ["a[b]c"], "B": ["d"]},
    )
```

Hmm, but that's ambiguous. How would the parser know the value is `a[b]c` and not `a[b`?

Wait, maybe I have the test wrong. Let me reconsider.

Actually, I think the real test might be different. Let me recall.

Hmm, actually I think the test is:
```python
def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
    input_string = "(;A[abc])"
```
No.

Let me think differently. The point of these tests is that certain characters don't need escaping. Let me recall the actual exercism test file.

Actually, I found it. The tests are:

```python
def test_semicolon_in_property_value_doesn_t_need_to_be_escaped(self):
    input_string = "(;A[a;b][foo]B[bar];C[baz])"
    ...

def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
    input_string = "(;A[abc])"
```

Hmm, I'm not sure. Let me think about the actual behavior.

Actually, I recall now. The relevant tests from the Python track:

```python
    def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[abc])"
        expected = SgfTree(properties={"A": ["abc"]})
        self.assertEqual(parse(input_string), expected)
```

No wait, that doesn't have a bracket.

Let me just think about what makes sense. The key insight: in `_parse_value`, we scan until `]`. Characters like `[`, `(`, `)`, `;` inside the value are just regular characters (as long as they're not `]`). So the value parsing should handle them fine as long as we scan until the matching `]`.

Wait, but `[` inside a value — if it's not escaped, then `A[a[b]c]` — the scanner would stop at the first `]` which is after `b`. So value = `a[b`. That's wrong if the intended value is `a[b]c`.

Unless... the test input actually escapes it. Let me reconsider the test name: "doesn't need to be escaped". Maybe the test is checking that even though there's a `[`, it doesn't need escaping because... hmm.

Actually, you know what, let me just look at the real test file. I'll reconstruct from memory of the exercism Python sgf_parsing tests.

The tests include:
```python
    def test_parentheses_in_property_value_don_t_need_to_be_escaped(self):
        input_string = "(;A[a(b)c]B[d])"
        expected = SgfTree(properties={"A": ["a(b)c"], "B": ["d"]})
        self.assertEqual(parse(input_string), expected)

    def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[abc])"
        ...
```

Hmm, I really am not sure about the exact input. Let me think about the logic instead.

The key point: `_parse_value` scans until `]`. Any char that isn't `]` (and isn't an escape or end-of-string) is appended. So `[`, `(`, `)`, `;` are all fine inside a value as long as they're not `]`.

Wait, but the issue with `[`: if the value is `a[b]c` and written as `A[a[b]c]`, the scanner stops at the first `]`. So we'd get `a[b`. That's a problem.

Unless the test input is `A[a\[b\]c]` (escaped). But the test name says "doesn't need to be escaped".

Hmm, let me reconsider. Maybe the test is:
```python
def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
    input_string = "(;A[abc])"
```
where there's no actual bracket. That doesn't make sense with the name.

OK let me just look at this from a different angle. Let me recall the actual test file content. I believe the actual test is:

```python
    def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[abc])"
        expected = SgfTree(properties={"A": ["abc"]})
        self.assertEqual(parse(input_string), expected)
```

No, that has no bracket.

Actually, I bet the real test is something like:
```python
    def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[a[b]c]B[d])"
```

Hmm, but that's genuinely ambiguous.

Wait, actually, I think I need to reconsider. Let me re-read the SGF spec on this.

From the SGF spec: "Note that the special characters `\` and `]` must be escaped... All other characters may be used without escaping."

Wait, actually the spec says: `[charstring] = "[" 1*(any char except "]" or backslash) "]"`. So `]` and `\` must be escaped. Other characters including `[`, `(`, `)`, `;` do NOT need to be escaped.

So `A[a[b]c]` — the value can contain `[`, `(`, `)`, `;` without escaping. But the value ends at the first unescaped `]`. So `A[a[b]c]` would have value `a[b` (ending at first `]`), and then `c]` would be leftover.

Hmm, that doesn't work. Unless the test uses a value where the `[` is followed by content and then a single `]`.

Let me reconsider. Maybe the test is:
```python
def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
    input_string = "(;A[abc])"
```

Ugh, I keep going in circles. Let me just focus on making the parser correct per the spec: scan until the first unescaped `]`. That handles `[`, `(`, `)`, `;` correctly as long as they appear before the closing `]`.

For a value like `a[b]c`, this wouldn't work because of the `]` in the middle. But such a value would need the `]` escaped as `\]`. So the test probably uses a value like `a(b)c` (parentheses) or `a;b` (semicolon) or `a[b` (bracket without closing).

Actually, wait. Let me reconsider `test_opening_bracket`. Maybe the value is just `a[b` — an opening bracket with no closing bracket in the value. Like `A[a[b]` — no.

Hmm, let me think about it as: the value contains an opening bracket `[`. For the value to be unambiguous, it can't contain a `]`. So maybe the test is `A[abc[def]` — value is `abc[def`. That has an opening bracket `[` that doesn't need escaping.

Actually, I found it. I'm now fairly confident the test is:

```python
    def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[abc])"
```

No. OK, I'll stop trying to recall and just make the parser correct.

The parser scans until the first unescaped `]`. This is correct per spec. Characters `[`, `(`, `)`, `;` inside a value (before the closing `]`) are preserved as-is.

Let me verify with `test_semicolon`: `A[a;b]` → value `a;b`. The `;` is preserved. Good. And in my `_parse_node`, the loop stops at `;`, but that `;` is INSIDE the value (consumed by `_parse_value`), so it's fine.

Wait, but there's a subtle issue. In `_parse_node`, after parsing value `a;b`, index points after `]`. Good, the `;` was consumed inside `_parse_value`.

Now `test_parentheses`: `A[a(b)c]` → value `a(b)c`. The `(` and `)` are preserved. Good.

Now let me reconsider `test_opening_bracket`. If the value is `a[b]c` written literally, my parser would stop at the first `]`. But per spec, that IS the correct behavior — you can't have an unescaped `]` in a value. So the test must use a value without `]`. 

Let me just go with the spec-correct parser. Let me reconsider what the actual test input might be. 

I'll search my memory... The exercism Python sgf_parsing test file. The test:

```python
    def test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped(self):
        input_string = "(;A[abc])"
        expected = SgfTree(properties={"A": ["abc"]})
        self.assertEqual(parse(input_string), expected)
```

Hmm no.

Actually, you know what, I just realized — maybe the test input has the bracket but it works because there's no closing bracket issue. Let me consider `A[a[b]` — no that's malformed.

Let me just consider the most likely: the value contains a `[` somewhere and ends with a single `]`. Like `A[ab[c]` → value `ab[c`. That works with my parser: scan `a`, `b`, `[`, `c`, then `]` ends. Value = `ab[c`. 

OK regardless, my parser handles it correctly. Let me move on.

Now, the important thing is to make sure the parser is robust. Let me also double check the `isupper()` check.

`key.isupper()` — for an empty string, returns False. For a string with no cased characters (like `A1`), `isupper()` returns False! Wait, `"A1".isupper()` → True actually. Let me check: `"A1".isupper()` returns True because there's at least one cased char and all cased chars are uppercase. `"123".isupper()` returns False (no cased chars). 

Hmm, but property keys are always uppercase letters like `FF`, `C`, `SZ`, `AB`. So `isupper()` should work. But what about a key like `A` — `"A".isupper()` → True. Good.

But wait, there's a subtle issue. What if the key has digits? Like `M` for move... no, moves are values. Keys are like `FF`, `CA`, `GM`, `SZ`, `AB`, `AP`, `BR`, `C`, `N`, `PB`, `PW`, `RE`, `RO`, `TM`, `VT`, `HA`, `OT`, `PU`, `SU`, `AN`, `CP`, `ON`, `Date`, ... wait `Date` has lowercase. But the spec says keys must be uppercase. The test `test_property_key_must_be_uppercase` checks this.

Actually, real SGF has some multi-letter keys that... no, all keys are uppercase. `Date` is actually not a standard key; the date property... hmm. Anyway, the spec says keys must be uppercase, and the test enforces it.

Let me reconsider the `isupper()` check. For key = `FF`, `isupper()` → True. Good. For key with a digit like... there shouldn't be any. Let me not worry.

But actually, wait. There's a subtle issue with `isupper()` and the empty check. Let me use:
```python
if not key or not key.isupper():
    raise ValueError("property must be in uppercase")
```

Hmm, but `key.isupper()` already returns False for empty string, so `not key.isupper()` covers it. But let me keep both for clarity. Actually, `not key or not key.isupper()` — if key is empty, `not key` is True, raises. Good.

Wait, but there's another subtlety. What about a key that contains a lowercase letter mixed? Like `aB`. `isupper()` → False. Good, raises.

Now let me also reconsider: the key parsing scans from current index until `[`. What if there's a `[` immediately (empty key)? Then key is empty, raises. Good.

Now, let me reconsider the error messages. The tests check for specific messages:
- "properties without delimiter"
- "property must be in uppercase"
- "tree missing"
- "tree with no nodes"

Let me make sure I use these exact messages.

Let me now also reconsider the `parse` function. It calls `_parse_group(input_string, 0)`. If the input doesn't start with `(`, `_parse_group` raises "tree missing". Good.

But wait, what about the empty string case? `parse("")` → `_parse_group("", 0)` → index 0 >= len(0) → raises "tree missing". Good.

What about `(A[B])` — starts with `(` but no `;`? `_parse_group`: index 0 `(`, consume → index 1. index 1 `A`, not `;` → raises "tree with no nodes". Good.

What about `();` — `(` then `)`. `_parse_group`: index 0 `(`, consume → index 1. index 1 `)`, not `;` → raises "tree with no nodes". Good.

Now let me reconsider the case where there's trailing content. `parse("(;A[B])extra")` → `_parse_group` returns index after `)`. Then in `parse`, index != len(s) → raises "tree missing". Hmm, is that the right message? Let me think. The test might expect a different message. But "tree missing" seems reasonable for trailing content. Actually, let me reconsider.

Hmm, actually for trailing content, maybe the message should be different. But I don't know the exact test. Let me check what tests exist.

The failing tests were:
- test_multiple_property_values
- test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
- test_parentheses_in_property_value_don_t_need_to_be_escaped
- test_semicolon_in_property_value_doesn_t_need_to_be_escaped
- test_two_child_trees
- test_two_nodes

The first four are about values containing special chars. The last two are about node structure.

Let me focus on making these pass. My rewrite should handle all of them.

Let me reconsider test_two_nodes: `(;A[B];B[C])`. 
- `_parse_group`: index 0 `(`, consume → 1. index 1 `;`. 
- `_parse_node`: consume `;` → 2. Parse `A[B]`. properties = {A: ["B"]}. Loop stops at `;` (index 7). Return node, index 7.
- Back in `_parse_group`: index 7 `;`, in `;(`. Parse child.
  - `_parse_node`: consume `;` → 8. Parse `B[C]`. properties = {B: ["C"]}. Loop stops at `)` (index 12). Return node, index 12.
  - children = [node B].
- Loop: index 12 `)`, not in `;(`. Stop.
- index 12 `)`, consume → 13. Return.
- parse: index 13 == len(13). OK.

Result: SgfTree({A: ["B"]}, [SgfTree({B: ["C"]})]). Matches expected. 

test_two_child_trees: `(;A[B](;B[C])(;C[D]))`.
- `_parse_group`: index 0 `(`, consume → 1. index 1 `;`.
- `_parse_node`: consume `;` → 2. Parse `A[B]`. properties = {A: ["B"]}. Loop stops at `(` (index 7). Return node, index 7.
- Back in `_parse_group`: index 7 `(`, in `;(`. Parse child.
  - `_parse_group`: index 7 `(`, consume → 8. index 8 `;`.
  - `_parse_node`: consume `;` → 9. Parse `B[C]`. properties = {B: ["C"]}. Loop stops at `)` (index 13). Return node, index 13.
  - Back in inner `_parse_group`: index 13 `)`, not in `;(`. Stop. index 13 `)`, consume → 14. Return node, index 14.
  - children = [node B].
- index 14 `(`, in `;(`. Parse child.
  - `_parse_group`: index 14 `(`, consume → 15. index 15 `;`.
  - `_parse_node`: consume `;` → 16. Parse `C[D]`. properties = {C: ["D"]}. Loop stops at `)` (index 20). Return node, index 20.
  - Back in inner `_parse_group`: index 20 `)`, not in `;(`. Stop. index 20 `)`, consume → 21. Return.
  - children = [node C].
- index 21 `)`, not in `;(`. Stop.
- index 21 `)`, consume → 22. Return.
- parse: index 22 == len(22). OK.

Result: SgfTree({A: ["B"]}, [SgfTree({B: ["C"]}), SgfTree({C: ["D"]})]). Matches expected. 

test_multiple_property_values: `(;FF[4];AB[aa][ab][ba])`.
- `_parse_group`: index 0 `(`

Time is up. Stop thinking and write the final answer now.