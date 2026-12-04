Let me analyze the failing test:

```python
def test_two_child_trees(self):
    input_string = "(;A[B](;B[C])(;C[D]))"
    expected = SgfTree(
        properties={"A": ["B"]},
        children=[SgfTree({"B": ["C"]}), SgfTree({"C": ["D"]})],
    )
```

So the input is `(;A[B](;B[C])(;C[D]))`.

The root node has property A=[B], and two children.

The issue is with how I parse child groups. Let me trace through:

`_parse_group(s, 0)`:
- s[0] = '(', index becomes 1
- s[1] = ';', good
- `_parse_node(s, 1)`:
  - index becomes 2
  - loop: s[2] = 'A', not ')' or '('
  - parse key "A", index becomes 3
  - s[3] = '[', parse value "B", index becomes 5
  - now s[5] = '(', loop exits
  - returns node with properties {"A": ["B"]}, index 5
- Back in `_parse_group`, index = 5
- loop: s[5] = '(', so parse child group
  - `_parse_group(s, 5)`:
    - s[5] = '(', index becomes 6
    - s[6] = ';', good
    - `_parse_node(s, 6)`:
      - index becomes 7
      - loop: s[7] = 'B'... wait, s = "(;A[B](;B[C])(;C[D]))"
      
Let me index the string:
```
index: 0123456789...
s:     (;A[B](;B[C])(;C[D]))
```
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

So `_parse_node(s, 6)`:
- index becomes 7
- loop: s[7] = ';'? No, s[7] = ';'. Wait, index is 7 after consuming ';'. Let me re-check.

Actually in `_parse_node`, index starts at 6 (the ';'). We consume it, index becomes 7. Then loop checks s[7].

s[7] = 'B'. Not ')' or '('. So parse key.

_parse_key(s, 7): start = 7, scan until '['. s[8] = '[', so key = "B", index = 8.

Then parse value: s[8] = '[', parse value "C", index becomes 12.

Now loop: s[12] = ')', exits. Returns node with {"B": ["C"]}, index 12.

Back in `_parse_group(s, 5)`:
- index = 12
- loop: s[12] = ')', not '('. Exits.
- Check s[12] = ')', good. index becomes 13.
- Returns node, index 13.

Back in outer `_parse_group`:
- children = [child1]
- loop: s[13] = '(', so parse child group
  - `_parse_group(s, 13)`:
    - index becomes 14
    - s[14] = ';', good
    - `_parse_node(s, 14)`:
      - index becomes 15
      - s[15] = 'C', parse key "C", index 16
      - parse value "D", index becomes 20
      - loop: s[20] = ')', exits
      - returns node {"C": ["D"]}, index 20
    - loop: s[20] = ')', not '('. Exits.
    - s[20] = ')', good. index becomes 21.
    - returns node, index 21
- children = [child1, child2]
- loop: s[21]... index 21 is out of range (len is 21). Exits.
- Check s[21]... index >= len(s). 

Wait, len(s) = 21. s[21] is out of range. So `index >= len(s)` is True, raises "properties without delimiter".

Hmm, that's the bug. Let me recount the length.

s = "(;A[B](;B[C])(;C[D]))"

Let me count characters:
- '(' 
- ';'
- 'A'
- '['
- 'B'
- ']'
- '('
- ';'
- 'B'
- '['
- 'C'
- ']'
- ')'
- '('
- ';'
- 'C'
- '['
- 'D'
- ']'
- ')'
- ')'

That's 21 characters, indices 0-20. So len = 21.

After parsing the second child, index = 21. The outer loop checks `index < len(s)` → 21 < 21 is False, exits. Then checks `index >= len(s)` → 21 >= 21 is True, raises error.

So the bug is that after parsing all children, index points to the final ')'. But my code already consumed it? No wait.

Let me re-trace. The outer group is `(;A[B](;B[C])(;C[D]))`.

`_parse_group(s, 0)`:
- consume '(' at index 0, index = 1
- s[1] = ';', good
- `_parse_node(s, 1)`:
  - consume ';' at index 1, index = 2
  - loop: s[2] = 'A'
    - parse key "A", index = 3
    - parse value "B", index = 5
    - loop: s[5] = ')'? No, s[5] = ')'. Wait s[5] = ')'.

Hold on. s[5] = ')'? Let me recount.

s = "(;A[B](;B[C])(;C[D]))"
- index 0: '('
- index 1: ';'
- index 2: 'A'
- index 3: '['
- index 4: 'B'
- index 5: ']'
- index 6: '('
- index 7: ';'
- index 8: 'B'
- index 9: '['
- index 10: 'C'
- index 11: ']'
- index 12: ')'
- index 13: '('
- index 14: ';'
- index 15: 'C'
- index 16: '['
- index 17: 'D'
- index 18: ']'
- index 19: ')'
- index 20: ')'

OK so s[5] = ']'. Good.

`_parse_node(s, 1)`:
- consume ';' at 1, index = 2
- loop: s[2] = 'A', not ')' or '('
  - parse key "A": start=2, scan until '['. s[3] = '[', key = "A", index = 3
  - parse value: s[3] = '[', parse "B", index = 5
  - loop: s[5] = ']', not ')' or '('. Wait, ']' is not ')' or '('. So loop continues!

Ah, that's the bug. The loop condition is `s[index] != ')' and s[index] != '('`. But s[5] = ']'. So the loop continues.

- loop continues: s[5] = ']', not ')' or '('
  - s[5] = ']' is not ';', so parse key
  - `_parse_key(s, 5)`: start = 5, scan until '['. s[6] = '(', so key = "]", index = 6
  - key = "]", not upper → raises "property must be in uppercase"

Hmm, but the test says it fails with AssertionError, not with the uppercase error. Let me re-read.

Actually wait, the test output says:
```
E       AssertionError: <sgf_parsing.SgfTree object at 0x7fb088ee71d0> != <sgf_parsing.SgfTree object at 0x7fb088ee7230>
```

So it's an AssertionError, meaning parse succeeded but produced wrong result. So my trace must be wrong somewhere.

Let me re-trace more carefully.

`_parse_node(s, 1)`:
- consume ';' at index 1, index = 2
- loop: index=2, s[2]='A', not ')' or '('
  - s[2] != ';', so parse key
  - `_parse_key(s, 2)`: start=2, scan while s[index] != '['. s[2]='A', s[3]='['. So key = s[2:3] = "A", index = 3
  - parse values: s[3] = '[', so parse value
    - `_parse_value(s, 3)`: consume '[', index=4. s[4]='B' → append. index=5. s[5]=']' → consume, index=6. return "B", index=6
  - values = ["B"]
  - loop: index=6, s[6]='(' → exits loop
  - returns SgfTree({"A": ["B"]}, []), index=6

Back in `_parse_group(s, 0)`:
- node = SgfTree({"A": ["B"]}, []), index = 6
- children = []
- loop: index=6, s[6]='(' → parse child
  - `_parse_group(s, 6)`:
    - s[6]='(', consume, index=7
    - s[7]=';', good
    - `_parse_node(s, 7)`:
      - consume ';' at 7, index=8
      - loop: s[8]='B', not ')' or '('
        - parse key "B", index=9
        - parse value "C", index=12 (consume '[', 'C', ']')
        
Wait, `_parse_value(s, 9)`: consume '[' at 9, index=10. s[10]='C' → append. index=11. s[11]=']' → consume, index=12. return "C", index=12.
      - loop: index=12, s[12]=')' → exits
      - returns SgfTree({"B": ["C"]}, []), index=12
    - node = SgfTree({"B": ["C"]}, []), index=12
    - children = []
    - loop: index=12, s[12]=')', not '(' → exits
    - s[12]=')', good, consume, index=13
    - returns node, index=13
  - child1 = SgfTree({"B": ["C"]}, []), index=13
- children = [child1]
- loop: index=13, s[13]='(' → parse child
  - `_parse_group(s, 13)`:
    - s[13]='(', consume, index=14
    - s[14]=';', good
    - `_parse_node(s, 14)`:
      - consume ';' at 14, index=15
      - loop: s[15]='C', not ')' or '('
        - parse key "C", index=16
        - parse value "D", index=20
      - loop: index=20, s[20]=')' → exits
      - returns SgfTree({"C": ["D"]}, []), index=20
    - node = SgfTree({"C": ["D"]}, []), index=20
    - children = []
    - loop: index=20, s[20]=')', not '(' → exits
    - s[20]=')', good, consume, index=21
    - returns node, index=21
  - child2 = SgfTree({"C": ["D"]}, []), index=21
- children = [child1, child2]
- loop: index=21, index < len(s)=21? 21 < 21 is False → exits
- s[21]... index=21 >= len(s)=21 → raises "properties without delimiter"

So this SHOULD raise an error, not AssertionError. But the test output shows AssertionError. So my trace must be wrong.

Hmm, wait. Let me recount the length of the string.

"(;A[B](;B[C])(;C[D]))"

Let me count character by character:
1. (
2. ;
3. A
4. [
5. B
6. ]
7. (
8. ;
9. B
10. [
11. C
12. ]
13. )
14. (
15. ;
16. C
17. [
18. D
19. ]
20. )
21. )

So 21 characters. Indices 0-20. len = 21.

Hmm, so after parsing child2, index=21, which is == len(s). Then the loop exits, and index >= len(s) raises error.

But the test shows AssertionError. So either my understanding of the code is wrong, or...

Wait, maybe the issue is different. Let me re-read the test failure. It says the parse produced a result that doesn't match. So parse must have succeeded.

Let me reconsider. Maybe I'm miscounting. Let me very carefully index.

s = "(;A[B](;B[C])(;C[D]))"

Position 0: '('
Position 1: ';'
Position 2: 'A'
Position 3: '['
Position 4: 'B'
Position 5: ']'
Position 6: '('
Position 7: ';'
Position 8: 'B'
Position 9: '['
Position 10: 'C'
Position 11: ']'
Position 12: ')'
Position 13: '('
Position 14: ';'
Position 15: 'C'
Position 16: '['
Position 17: 'D'
Position 18: ']'
Position 19: ')'
Position 20: ')'

Yes, len = 21.

Hmm. So my trace says it should raise an error. But the test shows AssertionError. 

Wait, maybe the previous version of the code (before my last edit) is what's running? No, the test is running my latest code.

Actually, wait. Let me reconsider. Maybe the issue is that in my last edit, I changed `_parse_node` to handle the ';' case, but maybe there's still an issue.

Actually, let me reconsider the trace. After parsing child2, index=21. The outer loop:
```python
while index < len(s) and s[index] == '(':
```
index=21, len=21, so 21 < 21 is False. Loop exits.

Then:
```python
if index >= len(s) or s[index] != ')':
    raise ValueError("properties without delimiter")
index += 1
```
index=21 >= 21 → raises error.

So this should raise, not AssertionError. 

Unless... the string is actually shorter than I think. Let me count again very carefully by looking at the actual characters.

"(;A[B](;B[C])(;C[D]))"

Breaking it down:
- "(;A[B]" - this is 6 chars: ( ; A [ B ]
- "(;B[C])" - this is 6 chars: ( ; B [ C ] )
- "(;C[D]))" - wait

Let me just count the whole thing:
( ; A [ B ] ( ; B [ C ] ) ( ; C [ D ] ) )
1 2 3 4 5 6 7 8 9 ...

Hmm, let me count group by group:
- "(;A[B]" = 6 chars
- "(;B[C])" = 6 chars
- "(;C[D])" = 6 chars
- ")" = 1 char

Total = 6 + 6 + 6 + 1 = 19 chars?

Wait, that doesn't match. Let me recount.

"(;A[B](;B[C])(;C[D]))"

Group 1: "(;A[B]" — ( ; A [ B ] = 6 chars
Group 2: "(;B[C])" — ( ; B [ C ] ) = 6 chars
Group 3: "(;C[D])" — ( ; C [ D ] ) = 6 chars
Then final ")" = 1 char

6 + 6 + 6 + 1 = 19.

Hmm, but that's only if the groups are balanced. Let me check: the whole string should have matching parens.

"(;A[B]" has one '(' and one ')'. Balanced.
"(;B[C])" has one '(' and one ')'. Balanced.
"(;C[D])" has one '(' and one ')'. Balanced.
Final ")" — one ')'.

So total parens: 4 '(' and 4 ')'. Balanced. Good.

So len = 19, not 21!

I miscounted before. Let me redo the indexing.

s = "(;A[B](;B[C])(;C[D]))"
- index 0: '('
- index 1: ';'
- index 2: 'A'
- index 3: '['
- index 4: 'B'
- index 5: ']'
- index 6: '('
- index 7: ';'
- index 8: 'B'
- index 9: '['
- index 10: 'C'
- index 11: ']'
- index 12: ')'
- index 13: '('
- index 14: ';'
- index 15: 'C'
- index 16: '['
- index 17: 'D'
- index 18: ']'
- index 19: ')'
- index 20: ')'

Wait, that's 21 again. Let me count the characters in the string literally.

"(;A[B](;B[C])(;C[D]))"

I'll go character by character:
'(' → 1
';' → 2
'A' → 3
'[' → 4
'B' → 5
']' → 6
'(' → 7
';' → 8
'B' → 9
'[' → 10
'C' → 11
']' → 12
')' → 13
'(' → 14
';' → 15
'C' → 16
'[' → 17
'D' → 18
']' → 19
')' → 20
')' → 21

So 21 characters. len = 21.

Hmm, but my group count said 19. Let me recount the groups.

"(;A[B]" — that's (, ;, A, [, B, ] = 6 chars. ✓
"(;B[C])" — that's (, ;, B, [, C, ], ) = 7 chars! I missed the closing paren.

So group 2 is "(;B[C])" = 7 chars.
Group 3 is "(;C[D])" = 7 chars.

6 + 7 + 7 + 1 = 21. ✓

OK so len = 21. My original trace was right.

So then why does the test show AssertionError instead of raising?

Let me re-examine. Maybe I have a bug in my trace.

Actually, wait. Let me reconsider the outer loop after child2.

After parsing child2 via `_parse_group(s, 13)`, index=21.

Wait, let me re-trace `_parse_group(s, 13)`:
- s[13]='(', consume, index=14
- s[14]=';', good
- `_parse_node(s, 14)`:
  - consume ';' at 14, index=15
  - loop: index=15, s[15]='C', not ')' or '('
    - parse key "C", index=16
    - parse value "D": `_parse_value(s, 16)`: consume '[' at 16, index=17. s[17]='D' → append. index=18. s[18]=']' → consume, index=19. return "D", index=19
  - values = ["D"]
  - loop: index=19, s[19]=')' → exits
  - returns SgfTree({"C": ["D"]}, []), index=19
- node = SgfTree({"C": ["D"]}, []), index=19
- children = []
- loop: index=19, s[19]=')', not '(' → exits
- s[19]=')', good, consume, index=20
- returns node, index=20

Ah, I made an error before. index=20, not 21.

Back in outer `_parse_group`:
- child2 = SgfTree({"C": ["D"]}, []), index=20
- children = [child1, child2]
- loop: index=20, s[20]=')', not '(' → exits
- s[20]=')', good, consume, index=21
- returns node, index=21

Back in `parse`:
- node, index=21
- index=21 == len(s)=21 → OK
- return node

So it should work! Let me re-examine my earlier trace where I got index=21 after child2.

Oh I see, I made an arithmetic error. `_parse_value(s, 16)` returns index=19, not 20. Let me recheck.

`_parse_value(s, 16)`:
- s[16]='[', consume, index=17
- loop: index=17, s[17]='D', append 'D', index=18
- loop: index=18, s[18]=']', consume, index=19, return "D", index=19

Yes, index=19. So after `_parse_node`, index=19.

Then in `_parse_group(s, 13)`, after `_parse_node`, index=19. Loop: s[19]=')', exits. s[19]=')', consume, index=20. Returns index=20.

So child2 gives index=20. Then outer loop: s[20]=')', exits. s[20]=')', consume, index=21. Returns index=21.

parse: index=21==21, OK.

So it should work! But the test fails with AssertionError. So something is wrong.

Hmm, let me reconsider. Maybe the issue is that child1's parse is wrong.

`_parse_group(s, 6)`:
- s[6]='(', consume, index=7
- s[7]=';', good
- `_parse_node(s, 7)`:
  - consume ';' at 7, index=8
  - loop: index=8, s[8]='B', not ')' or '('
    - parse key "B", index=9
    - parse value "C": `_parse_value(s, 9)`: consume '[' at 9, index=10. s[10]='C', append. index=11. s[11]=']', consume, index=12. return "C", index=12
  - values = ["C"]
  - loop: index=12, s[12]=')' → exits
  - returns SgfTree({"B": ["C"]}, []), index=12
- node = SgfTree({"B": ["C"]}, []), index=12
- children = []
- loop: index=12, s[12]=')', not '(' → exits
- s[12]=')', good, consume, index=13
- returns node, index=13

OK so child1 gives index=13. That's correct.

So the whole thing should parse correctly. Why AssertionError?

Let me reconsider. Maybe the issue is in `_parse_node`'s handling of the ';' case. Let me re-read my code:

```python
def _parse_node(s, index):
    # s[index] must be ';'
    if index >= len(s) or s[index] != ';':
        raise ValueError("tree with no nodes")
    index += 1  # consume ';'

    properties = {}
    children = []
    while index < len(s) and s[index] != ')' and s[index] != '(':
        if s[index] == ';':
            # A ';' directly after a node begins a new child node
            child, index = _parse_node(s, index)
            children.append(child)
            continue
        key, index = _parse_key(s, index)
        # Parse one or more values for this key
        values = []
        while index < len(s) and s[index] == '[':
            value, index = _parse_value(s, index)
            values.append(value)
        if not values:
            raise ValueError("properties without delimiter")
        properties[key] = values

    return SgfTree(properties=properties, children=children), index
```

Hmm, this looks right. Let me think about what could produce a wrong result.

Actually, wait. Let me reconsider. The test is `test_two_child_trees`. Maybe the issue is that the expected result has children in a specific order, and my result has them in a different order, or the properties are different.

Actually, the AssertionError just says the two trees are not equal. Let me think about what my parse produces vs. expected.

Expected:
```python
SgfTree(
    properties={"A": ["B"]},
    children=[SgfTree({"B": ["C"]}), SgfTree({"C": ["D"]})],
)
```

My parse should produce:
- root: properties={"A": ["B"]}, children=[child1, child2]
- child1: properties={"B": ["C"]}, children=[]
- child2: properties={"C": ["D"]}, children=[]

That matches! So why AssertionError?

Hmm, unless there's a subtle bug. Let me reconsider `_parse_node` for the root.

`_parse_node(s, 1)`:
- consume ';' at 1, index=2
- loop: index=2, s[2]='A', not ')' or '('
  - s[2] != ';'
  - parse key "A", index=3
  - parse values: s[3]='[', parse value "B", index=5
  - values = ["B"]
  - loop: index=5, s[5]=']', not ')' or '(' → continues!

AH, there's the bug! s[5]=']'. The loop condition is `s[index] != ')' and s[index] != '('`. ']' is neither, so the loop continues.

- loop: index=5, s[5]=']', not ')' or '('
  - s[5] != ';'
  - parse key: `_parse_key(s, 5)`: start=5, scan until '['. s[6]='(', so key = s[5:6] = "]", index=6
  - key = "]", not upper → raises "property must be in uppercase"

Wait, but the test shows AssertionError, not the uppercase error. Hmm.

Wait, but actually, let me reconsider. Maybe the loop DOES continue and parse key "]" which raises. But the test shows AssertionError...

Unless the test is running a cached version? No.

Hmm, let me reconsider. Actually, maybe I need to reconsider whether ']' should be handled.

Actually, the real issue: after parsing a value, the next char is ']'. But ']' is the closing bracket of the value we just parsed. So after `_parse_value`, index points past the ']'. So the loop should see '(' or ')' or ';' or end.

Wait, let me re-trace `_parse_value`. `_parse_value(s, 3)`:
- s[3]='[', consume, index=4
- loop: index=4, s[4]='B', append, index=5
- loop: index=5, s[5]=']', consume, index=6, return "B", index=6

So after `_parse_value`, index=6, not 5! I made an error.

So back in `_parse_node`:
- parse value "B", index=6
- values = ["B"]
- loop: index=6, s[6]='(' → exits

OK so index=6, loop exits. Good. My earlier trace was right.

So then why AssertionError? Let me reconsider.

Hmm, let me reconsider the whole thing once more, very carefully.

Actually, maybe the bug is elsewhere. Let me reconsider `_parse_node`'s return. It returns `SgfTree(properties=properties, children=children)`. For the root, properties={"A": ["B"]}, children=[].

Then in `_parse_group`, children are appended separately. So root.children = [child1, child2].

Wait, but `_parse_node` for the root returns children=[]. Then `_parse_group` appends child1 and child2. So root.children = [child1, child2]. Good.

Hmm, but wait. In `_parse_node`, when we encounter a ';' directly, we create a child via `_parse_node`. But in this test, there's no direct ';' after the root node's properties. The root node's properties are followed by '('. So the root's children come from `_parse_group`, not from `_parse_node`.

So root.children = [child1, child2] from `_parse_group`. Good.

OK so my parse should produce the correct result. Let me think about why AssertionError.

Actually, maybe the issue is that the test file has a different expected structure, or maybe there's an issue with how I handle something.

Wait, let me re-read the test failure. It says:
```
E       AssertionError: <sgf_parsing.SgfTree object at 0x7fb088ee71d0> != <sgf_parsing.SgfTree object at 0x7fb088ee7230>
```

This is just saying the two objects are not equal. It doesn't tell me why. Let me think about what could make them not equal.

The `__eq__` method checks:
1. properties match (same keys, same values)
2. children count match
3. children match recursively

For the root:
- self.properties = {"A": ["B"]}, other.properties = {"A": ["B"]}. Match.
- self.children = [child1, child2], other.children = [child1, child2]. Count match (2).
- child1 == other_child1? child1.properties = {"B": ["C"]}, match. children match.
- child2 == other_child2? child2.properties = {"C": ["D"]}, match. children match.

So they should be equal. Unless my parse produces something different.

Hmm, let me reconsider. Maybe the issue is that my parse is producing extra children or wrong properties.

Actually, wait. Let me reconsider `_parse_node` for the root once more. When we parse the root, we get properties={"A": ["B"]}, children=[]. Then `_parse_group` appends child1 and child2.

But wait, in `_parse_group`, after `_parse_node`, we have:
```python
children = []
while index < len(s) and s[index] == '(':
    child, index = _parse_group(s, index)
    children.append(child)
```

So children = [child1, child2]. Then we return SgfTree(properties=properties, children=children).

But properties is the properties from `_parse_node`, which is {"A": ["B"]}. And children = [child1, child2]. So root = SgfTree({"A": ["B"]}, [child1, child2]). Good.

Hmm. So it should work.

Wait, maybe the issue is that I'm running an old version of the file? Let me re-read my last edit. I need to make sure the file I'm submitting is correct.

Actually, let me reconsider. Maybe the bug is that `_parse_node` creates children when it sees ';', but those children should actually be... hmm.

Actually, wait. Let me reconsider the test `test_two_nodes`:
```python
def test_two_nodes(self):
    input_string = "(;A[B];B[C])"
    expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
```

This passed in my last run (22 passed). So the ';' handling works.

And `test_two_child_trees` failed. The difference is that `test_two_child_trees` uses '(' for children, while `test_two_nodes` uses ';'.

Hmm. Let me reconsider.

Actually, wait. Let me reconsider the trace for `test_two_child_trees` once more, focusing on whether index ends up correct.

Actually, you know what, let me just carefully re-examine. Maybe there IS a subtle issue.

Let me reconsider `_parse_group` for the whole string "(;A[B](;B[C])(;C[D]))".

`_parse_group(s, 0)`:
- index=0, s[0]='(', consume, index=1
- s[1]=';', good
- `_parse_node(s, 1)`:
  - index=1, consume ';', index=2
  - loop: index=2, s[2]='A'
    - not ';'
    - parse key "A": `_parse_key(s, 2)`: start=2, scan. s[3]='[', key="A", index=3
    - parse values: s[3]='[', `_parse_value(s, 3)`: index→4, 'B'→append, index→5, ']'→consume, index→6, return "B". values=["B"]
    - loop: index=6, s[6]='(' → exits
  - return SgfTree({"A": ["B"]}, []), index=6
- node = SgfTree({"A": ["B"]}, []), index=6
- children = []
- loop: index=6, s[6]='(' → parse child
  - `_parse_group(s, 6)`:
    - index=6, s[6]='(', consume, index=7
    - s[7]=';', good
    - `_parse_node(s, 7)`:
      - index=7, consume ';', index=8
      - loop: index=8, s[8]='B'
        - parse key "B", index=9
        - parse value "C": `_parse_value(s, 9)`: index→10, 'C'→append, index→11, ']'→consume, index→12, return "C". values=["C"]
        - loop: index=12, s[12]=')' → exits
      - return SgfTree({"B": ["C"]}, []), index=12
    - node = SgfTree({"B": ["C"]}, []), index=12
    - children = []
    - loop: index=12, s[12]=')', not '(' → exits
    - s[12]=')', consume, index=13
    - return SgfTree({"B": ["C"]}, []), index=13
  - child1 = SgfTree({"B": ["C"]}, []), index=13
- children = [child1]
- loop: index=13, s[13]='(' → parse child
  - `_parse_group(s, 13)`:
    - index=13, s[13]='(', consume, index=14
    - s[14]=';', good
    - `_parse_node(s, 14)`:
      - index=14, consume ';', index=15
      - loop: index=15, s[15]='C'
        - parse key "C", index=16
        - parse value "D": `_parse_value(s, 16)`: index→17, 'D'→append, index→18, ']'→consume, index→19, return "D". values=["D"]
        - loop: index=19, s[19]=')' → exits
      - return SgfTree({"C": ["D"]}, []), index=19
    - node = SgfTree({"C": ["D"]}, []), index=19
    - children = []
    - loop: index=19, s[19]=')', not '(' → exits
    - s[19]=')', consume, index=20
    - return SgfTree({"C": ["D"]}, []), index=20
  - child2 = SgfTree({"C": ["D"]}, []), index=20
- children = [child1, child2]
- loop: index=20, s[20]=')', not '(' → exits
- s[20]=')', consume, index=21
- return SgfTree({"A": ["B"]}, [child1, child2]), index=21

`parse`:
- node, index=21
- index=21 == len(s)=21 → OK
- return node

So the result is:
```
SgfTree(
    properties={"A": ["B"]},
    children=[SgfTree({"B": ["C"]}, []), SgfTree({"C": ["D"]}, [])]
)
```

This matches the expected! So why AssertionError?

Hmm, I'm confused. Let me reconsider.

Oh wait. Maybe the issue is that the test is running my PREVIOUS version of the code, not the one I just submitted. Because in the previous turn, I submitted code that had the bug (the loop continuing on ']').

Wait no. Let me re-read. In the previous turn, the tests failed with:
- test_multiple_property_values
- test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped
- test_parentheses_in_property_value_don_t_need_to_be_escaped
- test_semicolon_in_property_value_doesn_t_need_to_be_escaped
- test_two_child_trees
- test_two_nodes

And the reviewer said to fix the loop on `(;A[b][c][d])` and the ';' handling.

Then I submitted the new code with the fixed `_parse_node`.

Now the tests fail with only `test_two_child_trees`.

So

Time is up. Stop thinking and write the final answer now.