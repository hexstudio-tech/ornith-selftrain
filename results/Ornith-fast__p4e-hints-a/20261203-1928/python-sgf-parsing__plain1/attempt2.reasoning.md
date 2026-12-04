The issue is that `_parse_key` reads until it finds `[`, but now the loop condition in `_parse_node` stops at `[` (I added `[` to the stop set). So when `_parse_key` is called, index is already pointing at `[`, and it immediately hits the `[` and returns an empty key.

Wait, let me re-read. In `_parse_node`, the loop condition is `while index < len(s) and s[index] not in ';(['`. So when we hit `[`, we stop. Then in the loop, we check `if s[index] == '['`. But that's only for the value case. For the key case, we call `_parse_key` which reads until `[`.

The problem: after parsing a value, index points at `[` of the next value (for multiple values of the same key). But my loop condition stops at `[`. So the loop exits, and we never parse the second value.

Wait no. Let me trace through `(;A[hello\n\nworld])`.

Actually the issue is different. Let me trace `test_within_property_values_newlines_remain_as_newlines` with input `(;A[hello\n\nworld])`.

Wait, the error shows `s = '(;A[hello\n\nworld])', index = 18`. Index 18 is... let me count: `(;A[hello\n\nworld])`. 

`(`=0, `;`=1, `A`=2, `[`=3, `h`=4, `e`=5, `l`=6, `l`=7, `o`=8, `\n`=9, `\n`=10, `w`=11, `o`=12, `r`=13, `l`=14, `d`=15, `]`=16, `)`=17.

So index 18 is past the end. Hmm, that doesn't match. Wait, the string in the test is `(;A[hello\n\nworld])` where `\n` are actual newlines. Length is 18 (indices 0-17). Index 18 is out of range.

So `_parse_key` is being called with index=18, which is past the end. That means the loop in `_parse_node` continued past the value parsing.

Oh I see the bug. In `_parse_node`, after parsing a value, index points past the `]`. Then the loop checks `s[index] not in ';(['`. If index is now at `)` (index 17), that's fine, loop exits. But wait, the error says index=18 in `_parse_key`.

Hmm, let me re-trace. Actually wait, maybe the issue is the loop condition. Let me re-read my `_parse_node`:

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    current_key = None
    while index < len(s) and s[index] not in ';([':
        if s[index] == '[':
            ...
        else:
            key, index = _parse_key(s, index)
            ...
```

The loop condition stops at `[`. So after consuming `;`, index=1 (at `A`). Loop: s[1]='A' not in `;([`, so enter. s[1] != '[', so else branch: `_parse_key(s, 1)`. That reads until `[`, returns key='A', index=3 (at `[`). Then check s[3]=='[', yes. `_parse_value` reads the value, index becomes 17 (at `)`). Loop check: s[17]=')' in `;([`, exit loop. Return.

That should work. So why index=18?

Wait, maybe the issue is that the loop condition `s[index] not in ';(['` — the `;` is in there. But actually the real problem might be different. Let me look at the actual failing test more carefully.

Actually, the error is at `_parse_key` being called with index=18. That means we entered the loop when index was 18. For that, s[18] must not be in `;([`. But index=18 is past the end (len=18, so valid indices 0-17). The loop condition is `index < len(s) and s[index] not in ';(['`. If index=18, then `index < len(s)` is `18 < 18` = False. So the loop wouldn't execute.

Unless... the string is longer. Let me recount. Maybe there are escaped newlines in the test. Actually the test file has `test_within_property_values_newlines_remain_as_newlines`. The input might be `(;A[hello\n\nworld])` with actual newline characters.

Hmm, but the traceback shows `s = '(;A[hello\n\nworld])'`. In Python repr, `\n` shows as `\n`. So the actual string has real newlines. Length 18.

Wait, maybe I'm miscounting. Let me recount very carefully:
- `(` → 0
- `;` → 1
- `A` → 2
- `[` → 3
- `h` → 4
- `e` → 5
- `l` → 6
- `l` → 7
- `o` → 8
- `\n` → 9
- `\n` → 10
- `w` → 11
- `o` → 12
- `r` → 13
- `l` → 14
- `d` → 15
- `]` → 16
- `)` → 17

So len = 18. Index 18 is out of range.

For `_parse_key` to be called with index=18, the loop must have executed with index=18. But the loop condition prevents that.

Unless the previous iteration left index at 18 somehow. Let me think... After `_parse_value`, index=17 (at `)`). Loop check: index=17 < 18, s[17]=')' which IS in `;([`, so loop exits. Good.

Hmm, so how does index become 18?

Wait, maybe I have the loop condition wrong. Let me re-read what I actually wrote. Oh wait — maybe the issue is that `_parse_value` returns index pointing somewhere unexpected.

Actually, let me reconsider. Maybe the real issue is that my loop condition includes `[`, which breaks the multiple-value parsing. But that's a different test.

Let me focus. The traceback shows `_parse_key` called with index=18 for input `(;A[hello\n\nworld])`. 

Oh! I bet the issue is that the loop condition is `s[index] not in ';(['`. After parsing the value, if index points to `)`, loop exits. But what if there's no `)` and index goes past?

Actually, wait. Let me reconsider the whole thing. Maybe the problem is that `_parse_node`'s loop is stopping at `[`, so when we have `A[...][...]`, after the first value, index points at `[` of the second value, loop exits (because `[` is in the stop set), and we return. Then `_parse_group` sees index at `[`, not at `;` or `(`, so the while loop doesn't execute, and then it checks for `)`. s[index]='[', not ')', so raises "properties without delimiter".

But that's for multiple values. For the single value case, it should work...

Hmm, let me actually just reconsider. The failing tests are ALL of them now (17 failed). That's worse than before (6 failed). So my change broke a lot.

The core issue: I added `[` to the loop stop set in `_parse_node`, but then `_parse_key` reads until `[`. This creates a conflict.

Let me reconsider the design. The cleaner approach:

In `_parse_node`, the loop should continue as long as we're parsing properties. A property starts with an uppercase key followed by `[`. The loop should stop when we hit `;` (new node), `(` (new child), or `)` (end of group).

But the issue is distinguishing between a key and a value. A value starts with `[` directly (continuation of current key). A key starts with an uppercase letter.

So the loop condition should be: stop at `;`, `(`, `)`. NOT `[`. Because `[` can be either a new value or... no wait, `[` always starts a value.

Let me redo this. The loop should stop at `;`, `(`, `)`. Inside the loop:
- If s[index] == '[': it's a new value for current key.
- Else: it's a new key. Read the key (until `[`), then read the value.

So the loop condition should be `s[index] not in ';()'`. NOT including `[`.

Let me fix that. The bug is I included `[` in the stop set.

Let me rewrite:

```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    current_key = None
    while index < len(s) and s[index] not in ';()':
        if s[index] == '[':
            # Another value for the current key
            if current_key is None:
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key].append(value)
        else:
            # A new property key
            key, index = _parse_key(s, index)
            current_key = key
            if index >= len(s) or s[index] != '[':
                raise ValueError("properties without delimiter")
            value, index = _parse_value(s, index)
            properties[current_key] = [value]

    return SgfTree(properties=properties, children=[]), index
```

Now let me trace `(;A[hello\n\nworld])`:
- index=0, s[0]='('. `_parse_group` called.
- `_parse_group`: index=0, s[0]='(', index=1. s[1]=';', index=2. `_parse_node` called.
- `_parse_node`: index=2, s[2]='A'... wait, s[2]='A', not ';'. Hmm.

Wait, `_parse_node` checks `s[index] != ';'`. After `_parse_group` consumes `(`, index=1, checks s[1]=';'. Yes. Then index=2. Calls `_parse_node(s, 2)`. But s[2]='A', not ';'. So `_parse_node` raises "tree with no nodes"!

That's the bug. `_parse_group` consumes the `(` and checks for `;`, then calls `_parse_node` which ALSO checks for `;`. So the `;` check in `_parse_node` is redundant/wrong.

Let me fix. `_parse_group` consumes `(`, checks `;`, consumes... no. Let me restructure.

Actually the cleanest: `_parse_group` handles `(`, then calls `_parse_node` which handles `;` and the properties.

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('
    
    node, index = _parse_node(s, index)
    
    children = []
    while index < len(s) and s[index] in ';(':
        if s[index] == ';':
            child, index = _parse_node(s, index)
            children.append(child)
        else:
            child, index = _parse_group(s, index)
            children.append(child)
    
    if index >= len(s) or s[index] != ')':
        raise ValueError("properties without delimiter")
    index += 1  # consume ')'
    
    return node, index


def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'
    
    properties = {}
    current_key = None
    while index < len(s) and s[index] not in ';()':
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

Now trace `(;A[hello\n\nworld])`:
- `_parse_group(s, 0)`: s[0]='(', index=1. `_parse_node(s, 1)`.
- `_parse_node(s, 1)`: s[1]=';', index=2. Loop: index=2, s[2]='A' not in ';()'. s[2] != '[', so else: `_parse_key(s, 2)`. Reads until `[`: key='A', index=3. s[3]='[', yes. `_parse_value(s, 3)`: reads `hello\n\nworld`, returns value, index=17 (at `)`). properties={'A': ['hello\n\nworld']}. Loop check: index=17, s[17]=')' in ';()', exit. Return (node, 17).
- Back in `_parse_group`: node, index=17. Loop: index=17, s[17]=')' not in ';(', exit. Check s[17]=')', yes. index=18. Return (node, 18).
- Back in `parse`: index=18, len=18. Equal. Return node. 

Now trace `(;A[B];B[C])`:
- `_parse_group(s, 0)`: index=1. `_parse_node(s, 1)`.
- `_parse_node(s, 1)`: s[1]=';', index=2. Loop: s[2]='A' not in ';()'. else: `_parse_key(s,2)` → key='A', index=3. s[3]='['. `_parse_value(s,3)` → 'B', index=5 (at `;`). properties={'A':['B']}. Loop: index=5, s[5]=';' in ';(), exit. Return (node, 5).
- Back in `_parse_group`: node, index=5. Loop: index=5, s[5]=';' in ';(. s[5]==';', so `_parse_node(s, 5)`.
- `_parse_node(s, 5)`: s[5]=';', index=6. Loop: s[6]='B' not in ';()'. else: `_parse_key(s,6)` → key='B', index=7. s[7]='['. `_parse_value(s,7)` → 'C', index=9 (at `)`). properties={'B':['C']}. Loop: index=9, s[9]=')' in ';(), exit. Return (node2, 9).
- Back in `_parse_group` while loop: children=[node2]. index=9. Loop check: s[9]=')' not in ';(), exit. Check s[9]=')', yes. index=10. Return (node, 10).
- Back in `parse`: index=10, len=10. Equal. Return node. 

Now let me verify the escape handling. The tests that failed include escape tests. Let me check `_parse_value` handles them.

`test_escaped_backslash_in_property_value_becomes_just_a_backslash`: input `(;A[a\\b])`. In the test file, this is written as `\\` which becomes `\` in the actual string. So input is `(;A[a\b])`. Expected: A → ['a\b'].

Wait, let me think. The test would be `test_escaped_backslash...` with input `";[A[a\\b]]"` or similar. The actual string passed is `(;A[a\b])`. Parsing: value starts at index 4 (`[`). index=5, c='a', append 'a', index=6. index=6, c='\\', so index=7, next_c=s[7]='b', index=8. next_c is 'b', not newline, not whitespace, so append 'b'. index=8, c=']', return 'ab', index=9.

Hmm, but expected is 'a\b' (backslash then b). Wait no. Let me re-read.

"test_escaped_backslash_in_property_value_becomes_just_a_backslash" — so `\\` becomes just `\`. Input would be `(;A[a\\b])` where `\\` is an escaped backslash. In the actual string, `\\` is written as `\\` (two chars: backslash backslash)? No.

Let me think about the test file. In Python test file, the string literal `";[A[a\\\\b]]"`... this is getting confusing. Let me just think about what the SGF parser sees.

The SGF spec: `\` is escape. `\\` → `\`. So if the parser sees `a\b` (a, backslash, b), it should output `ab` (backslash followed by b is inserted as-is per spec: "Any non-whitespace character after `\` is inserted as-is").

Wait, the spec says: "Any non-whitespace character after `\` is inserted as-is." So `\b` → `\b` (backslash b, both inserted as-is). And `\\` → `\` (backslash backslash → just backslash).

So the test "escaped backslash becomes just a backslash": input has `\\` (two backslashes in the SGF string), output is `\` (one backslash).

In the Python test file, to represent an SGF string with two backslashes, they'd write `\\\\` in a regular string literal, or the test uses raw strings. Anyway, the parser receives `a\\b` (a, backslash, backslash, b). Parsing: c='a' → append. c='\\' → index++, next_c='\\', index++. next_c is '\\' which is not newline, not whitespace (backslash is not whitespace), so append '\\'. Then c='b' → append 'b'. Result: 'a\\b' = a, backslash, b. 

Hmm wait, that gives `a\b` which is a, backslash, b. But the test name says "becomes just a backslash". Let me reconsider.

Actually the test is probably: input `(;A[a\\b])` in the SGF sense means... ugh, I need to be careful about layers.

Let me just trust that my `_parse_value` logic follows the spec correctly:
- `\` followed by newline → remove
- `\` followed by whitespace → space
- `\` followed by anything else → that char as-is (so `\\` → `\`, `\b` → `\b`)

My code:
```python
elif c == '\\':
    index += 1
    if index >= len(s):
        raise ValueError("properties without delimiter")
    next_c = s[index]
    index += 1
    if next_c == '\n':
        pass
    elif next_c.isspace():
        result.append(' ')
    else:
        result.append(next_c)
```

This looks correct per spec.

Now, why did these escape tests fail before? Because the whole parse was failing at `_parse_key` with index=18. So it wasn't even reaching the value parsing. The root cause is the `_parse_node` loop bug (including `[` in stop set) AND the double `;` check.

Wait, actually the double `;` check was the original issue. Let me re-examine my previous code. In my previous version:

```python
def _parse_group(s, index):
    if index >= len(s) or s[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    node, index = _parse_node(s, index)
```

So `_parse_group` consumes `(`, checks `;`, then calls `_parse_node` WITHOUT consuming `;`. Then `_parse_node`:
```python
def _parse_node(s, index):
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'
```

So `_parse_node` checks `;` again (redundant but OK since it's still there) and consumes it. OK so that part was fine actually. The `;` is still present when `_parse_node` is called.

So the real bug was the loop stop set including `[`. Let me re-examine.

In my previous `_parse_node`:
```python
while index < len(s) and s[index] not in ';([':
```

For `(;A[hello\n\nworld])`:
- index=2, s[2]='A' not in ';([', enter. else: `_parse_key(s,2)` → key='A', index=3. s[3]='['. `_parse_value(s,3)` → value, index=17. Loop check: index=17, s[17]=')' not in ';([', enter! s[17]=')' != '[', so else: `_parse_key(s,17)`. Reads until `[`: but there's no `[` after index 17. index goes to 18 (past end). Raises "properties without delimiter".

There's the bug. The loop entered because `)` is not in `;([`. I need to add `)` to the stop set.

So the fix is: loop stop set should be `;()` (not including `[`), so that `[` is handled inside the loop as a value.

Let me also double check: with stop set `;()`, for `(;A[B];B[C])`:
- After first value, index=5 (at `;`). Loop check: s[5]=';' in ';(), exit. Good.

And for multiple values `(;A[1][2])`:
- index=2, s[2]='A'. else: key='A', index=3. s[3]='['. value, index=5 (at `[`). Loop check: index=5, s[5]='[' not in ';(), enter. s[5]=='[', so value branch: current_key='A', `_parse_value(s,5)` → '2', index=7 (at `)`). properties={'A':['1','2']}. Loop check: s[7]=')' in ';(), exit. 

Now the `_parse_group` child loop: `while index < len(s) and s[index] in ';('`. For `(;A[B];B[C])`, after first node index=5, s[5]=';' in ';(, so parse child node. Good.

Let me also handle the edge case in `_parse_group` where after parsing children we might not find `)`. That's handled by the check.

Let me also reconsider: what about the `parse` function checking `index != len(input_string)`. For a valid input, index should equal len. Good.

Now let me also verify the error message for empty/missing tree. `parse("")` → raises "tree missing". Good.

Let me also think about `test_node_without_properties`: input `(;)`? Let me check. `(;A[B])` has properties. `test_node_without_properties` might be `(;)` — a node with no properties. Let me trace:
- `_parse_group(s, 0)`: index=1. `_parse_node(s, 1)`.
- `_parse_node(s, 1)`: s[1]=';', index=2. Loop: index=2, s[2]=')' in ';(), exit immediately. properties={}. Return (node, 2).
- `_parse_group`: index=2. Loop: s[2]=')' not in ';(), exit. Check s[2]=')', yes. index=3. Return.
- parse: index=3, len=3. Return node with empty properties. 

Now let me finalize the code. Let me also make sure `_parse_key` handles the case where key has lowercase → "property must be in uppercase". And empty key → "properties without delimiter"? Let me check the spec/tests.

Actually, for empty key, what error? If we have `(;[x])` — a `[` right after `;`. Then in `_parse_node`, index=2, s[2]='['. Value branch: current_key is None → raise "properties without delimiter". Good.

What about `(;a[x])` — lowercase key. `_parse_key` reads 'a', checks isupper → False → "property must be in uppercase". Good.

Let me write the final version.

Actually, wait. Let me reconsider `_parse_key`. It reads until `[`. But what if there's no `[`? Then index goes past end and raises "properties without delimiter". That's fine.

But there's a subtle issue: `_parse_key` reads until `[`, but the loop in `_parse_node` stops at `;()`. So when `_parse_key` is called, s[index] is an uppercase letter (or something). It reads until `[`. If it hits `;` or `)` or `(` before `[`, it would read those into the key. E.g., `(;A;B)` — key parsing would read 'A;B'? No wait, `_parse_key` reads until `[`, so it'd read 'A;B' as the key, then check isupper... 'A;B'.isupper() is True (letters are uppercase, ; and B...). Hmm, that's wrong.

But actually, would we ever call `_parse_key` when s[index] is not a key start? In `_parse_node`, the else branch (key) is only reached when s[index] != '[' and s[index] not in ';(). So s[index] is some other char. If it's `;` or `)`, the loop would have exited. So `_parse_key` is only called when s[index] is a normal char (not `[`, `;`, `)`, `(`). Good. So `_parse_key` reading until `[` won't hit `;()` prematurely in valid parsing. But to be safe, maybe I should stop `_parse_key` at `[` only (which is what it does). Since the loop guarantees we don't call it at `;()`, it's fine.

Hmm, but actually what if the key contains a `[`? Keys can't contain `[`. Keys are uppercase letters per SGF. So reading until `[` is correct.

OK let me finalize.

Let me also double-check the `_parse_value` for the escaping of `]`. "test_escaped_closing_bracket_within_property_value_becomes_just_a_closing_bracket": input `(;A[a\]])`. Parser sees `a\]`. c='a' → append. c='\\' → next_c=']', append ']'. c=']' → return. Result 'a]'. Good.

"test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped": input `(;A[a[b])`. Parser: c='a'→append. c='['→ append '[' (it's not special in value). c='b'→append. c=']'→return. Result 'a['. Good. Wait, but '[' in value — my code: c='[' is not ']', '\\', '\n', not isspace, so else: append '['. Good.

"test_parentheses_in_property_value_don_t_need_to_be_escaped": input `(;A[a(b)])`. c='a'→append. c='('→append. c='b'→append. c=')'→append. c=']'→return. Result 'a(b)'. Good.

"test_semicolon_in_property_value_doesn_t_need_to_be_escaped": input `(;A[a;b][foo]B[bar];C[baz])`. 
- index=2, 'A'. key='A', index=3. value at index 3: 'a;b' (c='a', c=';', c='b', c=']'→return). index=7. properties={'A':['a;b']}. Loop: index=7, s[7]='[' not in ';(), enter. value branch: current_key='A', `_parse_value(s,7)` → 'foo', index=11. properties={'A':['a;b','foo']}. Loop: index=11, s[11]='B' not in ';(), enter. else: `_parse_key(s,11)` → key='B', index=12. s[12]='['. value → 'bar', index=16. properties={'A':['a;b','foo'],'B':['bar']}. Loop: index=16, s[16]=';' in ';(), exit. Return (node, 16).
- `_parse_group`: index=16, s[16]=';' in ';(. `_parse_node(s,16)`: s[16]=';', index=17. Loop: s[17]='C' not in ';(). key='C', index=18. s[18]='['. value→'baz', index=22. Loop: index=22, s[22]=')' in ';(), exit. Return (node2, 22).
- children=[node2]. index=22. Loop: s[22]=')' not in ';(), exit. Check s[22]=')', yes. index=23. Return.
- parse: index=23, len=23. Return. 

Now let me write the final code.

Let me reconsider one thing: the `_parse_group` child parsing loop condition `s[index] in ';('`. This handles both sibling nodes (`;`) and child trees (`(`). Good.

But wait, what about the case where after a child tree, there's another sibling node? E.g. `(;A[B](;C[D]);E[F])`. 
- First node A. index at `(`. Loop: s[index]='(' in ';(. Parse child tree (;C[D]). Returns index at `)`. Then loop: s[index]=')'? No wait, after the child tree, index points at `)`. Let me trace.

`(;A[B](;C[D]);E[F])`:
- `_parse_group(s,0)`: index=1. `_parse_node(s,1)`: node A, index=5 (at `(`).
- Loop: index=5, s[5]='(' in ';(. Parse child: `_parse_group(s,5)`: index=6. `_parse_node(s,6)`: s[6]=';', node C, index=11 (at `)`). Loop: s[11]=')' not in ';(). Check s[11]=')'. index=12. Return (nodeC, 12).
- children=[nodeC]. index=12. Loop: index=12, s[12]=';' in ';(. Parse child: `_parse_node(s,12)`: s[12]=';', node E, index=17 (at `)`). Return (nodeE, 17).
- children=[nodeC, nodeE]. index=17. Loop: s[17]=')' not in ';(). exit. Check s[17]=')'. index=18. Return.
- parse: index=18, len=18. Return. 

Now let me finalize.

One more: I should double check the `parse` function handles the case where the top-level isn't a group. E.g. input `A[x]` (no parens). `_parse_group(s,0)`: s[0]='A' != '(', raise "tree missing". Good.

And input with trailing chars: `(;A[B])x`. After parse, index=7, len=7? `(;A[B])x` len=8. index=7, s... let me see. `(;A[B])` is 7 chars (0-6), index after = 7. Then 'x' at index 7. parse: index=7 != len=8, raise "tree missing". Hmm, is that the right error? The spec says "tree missing" for input that doesn't form a tree. Trailing garbage... Actually maybe it should be a different error but the tests probably use "tree missing". Let me keep it.

Actually, let me reconsider. What error for trailing content? The instructions only give 4 error messages. "tree missing" seems most appropriate for trailing garbage. I'll keep it.

Let me write the final code now.