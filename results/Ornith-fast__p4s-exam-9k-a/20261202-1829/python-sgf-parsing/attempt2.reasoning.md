Let me analyze the failures.

The key issue: I'm returning `value_chars` as a **list of characters**, but the expected values are **strings**. For example, `{"A": ["B"]}` means key "A" has value `["B"]` which is a list containing the string "B". So each property value should be a single string, and the list of values corresponds to multiple `[...]` blocks.

Let me re-read my code. In `parse_property`, I accumulate `value_chars` as a list of characters and return `key, value_chars`. But it should return `key, ''.join(value_chars)` — a single string.

That's the main bug. Let me fix that.

Now let me trace through the other failures:

1. `test_two_nodes`: input `(;A[B];B[C])`. This is a node with two properties A and B, no children. My `parse_node` loop: `while index < length and input_string[index] not in ');('`. After parsing A[B], index is at `;`. `;` is in `');('`, so loop exits. Then I check `if not properties` — properties is not empty. Return node. Back in `parse_tree`, children loop: `while index < length and input_string[index] == '('` — index is at `;`, not `(`, so no children. Then check `if index >= length or input_string[index] != ')'` — index is at `;`, which is not `)`, so raise "tree missing". 

That's the bug! The loop condition for parsing properties is wrong. After a property, the next thing can be `;` (another property) or `)` or `(` (child tree). So the loop should continue while the next char is `[` (start of a value) — actually properties are `KEY[...]`, so after parsing a property, the next char is either `[` (more values for same key), `;` (next node), `)`, or `(`.

Wait, but I also need to handle duplicate keys. Let me reconsider the grammar.

A property is `KEY` followed by one or more `[value]`. So:
- Parse key
- Parse at least one `[value]`
- Optionally parse more `[value]` (for same key — duplicate key check happens here)

Let me restructure. Actually, the cleanest approach: parse the key, then parse values in a loop while the current char is `[`. But the duplicate-key check needs to happen: if we see a new key again after completing a property, that's an error.

Hmm, let me think about the structure differently.

Actually the issue is: how do I know when a property (and its values) ends? It ends when we hit `;`, `)`, or `(`. And when we hit a new key (alpha chars), that's a new property.

Let me reconsider. The loop in parse_node should continue while we can parse another property. A property starts with an uppercase key. So:

```python
while index < length and input_string[index].isalpha():
    key, value = parse_property()
    ...
```

But wait, what about `test_node_without_properties`? That's `(;A[B])`? No. Let me check — actually the error was `test_node_without_properties - Va...` which likely means ValueError. Let me think.

Actually wait, "node without properties" — hmm. Let me look. The input might be `(;)` which is a tree with a node that has no properties. According to the rules, `(;)` should raise "tree with no nodes". But the test is called "node_without_properties"... 

Hmm, actually let me reconsider. Let me look at the actual test. I don't have it, but based on the name, "node without properties" — this might be testing that `;` with no properties raises "tree with no nodes".

Actually, wait. Let me reconsider. My current parse_node raises "properties without delimiter" when properties is empty. But the expected is "tree with no nodes". Let me check the instructions:

```python
# if the input is a tree without any nodes.
raise ValueError("tree with no nodes")
```

So `(;)` should raise "tree with no nodes", not "properties without delimiter". Let me fix that.

Let me reconsider all the error conditions:
- Empty input or not starting with `(`: "tree missing"
- `()` — empty tree: "tree with no nodes"
- `(;)` — node with no properties: "tree with no nodes"
- Missing `[`: "properties without delimiter"
- Duplicate key: "properties without delimiter"
- Non-uppercase key: "property must be in uppercase"

Now, the test "node_without_properties" — let me figure out. Actually I bet it's `(;)` → "tree with no nodes".

Hmm wait, but actually maybe there's a distinction. Let me reconsider. In SGF, `(;)` is a node with no properties. The spec says "tree with no nodes" for a tree without any nodes. So `(;)` → "tree with no nodes".

Let me fix parse_node to raise "tree with no nodes" when no properties.

Now let me reconsider the main loop. Let me rewrite parse_node:

```python
def parse_node():
    nonlocal index
    if index >= length or input_string[index] != ';':
        if index < length and input_string[index] == ')':
            raise ValueError("tree with no nodes")
        raise ValueError("tree missing")
    index += 1  # consume ';'

    properties = {}
    while index < length and input_string[index].isalpha():
        key, value = parse_property()
        if key in properties:
            raise ValueError("properties without delimiter")
        properties[key] = value

    if not properties:
        raise ValueError("tree with no nodes")

    return SgfTree(properties)
```

Wait, but this changes the loop condition. Let me trace `test_two_nodes`: `(;A[B];B[C])`.

- parse_tree: consume `(`. index=1.
- parse_node: index=1 is `;`. consume. index=2.
- Loop: index=2 is `A` (alpha). parse_property: key="A", then `[`, parse value "B", `]`. Return ("A", "B"). properties={"A":["B"]}.
- Loop: index is now at `;`. `;`.isalpha() is False. Exit loop.
- properties not empty. Return node.
- Back in parse_tree: children loop: index is at `;`, not `(`. No children.
- Check `if index >= length or input_string[index] != ')'`: index is at `;`. `;` != `)`. Raise "tree missing". BUG!

So the loop condition in parse_tree is fine, but the issue is after parsing the node, index is at `;` and we expect `)`. Wait no. The input is `(;A[B];B[C])`. After parsing the root node `(;A[B])`... no wait.

Hold on. `(;A[B];B[C])` — this is a single node with two properties A and B. It's NOT two nodes. The `;` separates properties within the same node!

Oh I see. So `;` in the middle means "more properties in this node". The children are introduced by `( ... )`.

So my understanding was wrong. Let me re-examine.

`(;A[B];B[C])`:
- `(` starts tree
- `;` starts node
- `A[B]` is property A with value B
- `;` — this is another property in the same node
- `B[C]` is property B with value C
- `)` ends tree

So the node has two properties. The expected result is `SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])`. 

Wait, that's confusing. The expected is a tree with property A and a child with property B. That doesn't match my reading.

Let me re-read the test:
```python
def test_two_nodes(self):
    input_string = "(;A[B];B[C])"
    expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
```

So `(;A[B];B[C])` parses to a root node with property A and one child with property B.

Hmm, so `;` after `A[B]`... wait. Let me reconsider.

Oh! I think I misread. Let me look again. `(;A[B];B[C])`.

Actually, maybe the `;` here — no. Let me think about this differently.

Actually, wait. Let me reconsider. In SGF, a node is `;` followed by properties. A tree is `(` node (child)* `)`.

So `(;A[B];B[C])`:
- `(`
- node: `;A[B]` — wait no.

Hmm, the node is `;A[B];B[C]`? That would be a node with two properties A and B.

But the expected output shows A as a property of root and B as a property of a child.

Wait, that's contradictory. Unless... let me re-read.

Oh wait. Maybe I'm misreading the input. Let me look very carefully: `(;A[B];B[C])`.

Hmm, actually maybe it's a typo in my reading and it should be `(;A[B](;B[C]))`. But the test clearly says `(;A[B];B[C])`.

Wait, let me reconsider. Actually maybe the expected behavior is different. Let me reconsider the SGF grammar.

Actually, you know what, let me reconsider. The test name is "test_two_nodes". The input `(;A[B];B[C])`. Expected: root with A, child with B.

Hmm, so how does `(;A[B];B[C])` become two nodes?

Wait, maybe I need to reconsider. Actually, I wonder if the test is checking something specific. Let me reconsider whether `;` can appear after a property to start a new node.

No. In standard SGF, `;` starts a node. Within a node, after the first `;`, you have properties. You don't have another `;` for another property.

So `(;A[B];B[C])` should be:
- `(`
- node: `;A[B]` then `;B[C]`?

No. A node is `;` + properties. So `;A[B]` is a complete node (one property). Then `;B[C]` would be another node. But nodes don't just appear; they're children of a tree.

Hmm, this is getting confusing. Let me reconsider.

Actually, I bet the intended reading is:
- `(;A[B];B[C])` — wait.

OK here's another thought. What if the test file itself has a specific expectation that differs from standard SGF? Let me look at what the expected structure is:

`SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])`

Root: properties A→[B], children=[node with B→[C]]

So the input `(;A[B];B[C])` means:
- Root node has property A with value B.
- Then there's a child node with property B with value C.

For this to work, the structure would be `(;A[B](;B[C]))`. But the input is `(;A[B];B[C])`.

Wait, unless the parser treats `;` as "start a new node even within the same tree level"? No, that doesn't make sense.

Let me reconsider. Maybe I'm wrong about the input. Let me assume the test is correct and think about what grammar produces this.

Actually, hold on. Let me reconsider. Maybe the input really is `(;A[B];B[C])` and it's testing that this is INVALID or... no, the expected is a valid tree.

Hmm, wait. Let me reconsider. Actually maybe I have the SGF grammar slightly off. Let me reconsider.

Actually, you know what — let me just reconsider. Maybe the test expects `(;A[B];B[C])` to be parsed where the SECOND `;` starts a child node. That is, in this simplified parser, `;` after a property could mean a new node.

But that contradicts standard SGF. However, the task is to pass the tests. Let me reconsider.

Wait, actually, let me re-read the test name and input one more time:

```python
def test_two_nodes(self):
    input_string = "(;A[B];B[C])"
    expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
```

Hmm. So `(;A[B];B[C])` → root(A) with child(B).

Wait, this really is strange. Let me reconsider whether maybe the input has a typo and it should be `(;A[B](;B[C]))`. But I should trust the test.

Actually, wait. Let me reconsider. Maybe I'm wrong and the input really does parse this way. Let me think about it as: the root node is `;A[B]`, and then `;B[C]` is... hmm.

Actually, let me reconsider the whole thing. Let me look at the "test_two_nodes" more carefully. Maybe the actual test input is different from what I think.

Hmm, actually, wait. Let me reconsider. Maybe the input is `(;A[B](;B[C]))` and the display got mangled. But no, the error trace clearly shows `input_string = "(;A[B];B[C])"`.

OK so given the input `(;A[B];B[C])` and expected root(A) with child(B), the parser must treat the second `;` as starting a new node.

Wait, but that's not standard. Unless... hmm.

Actually, let me reconsider. Let me look at the standard SGF test suite. There's a well-known test in the exercism track. Let me recall the test cases.

Actually, I recall now. Let me reconsider. The exercism SGF parsing tests. Let me recall "test_two_nodes"... 

Hmm, actually maybe the input is indeed `(;A[B](;B[C]))` in the real test. But the error shows `(;A[B];B[C])`. 

Wait, I need to just work with what's given. Let me reconsider.

Actually, hold on. Let me re-read the error message:

```
    def test_two_nodes(self):
        input_string = "(;A[B];B[C])"
        expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
>       self.assertEqual(parse(input_string), expected)
```

So the input is definitely `(;A[B];B[C])` and expected is root with A, child with B.

Hmm, so how? Let me think.

Oh! Maybe I misunderstand. Let me reconsider. What if `;` after a value block means... no.

Wait, actually, maybe the real SGF test suite does have this. Let me think about it from the perspective of: what does the reference solution do?

Actually, let me reconsider. I think there might be an issue with my understanding. Let me re-read the SGF grammar from the reference.

The SGF spec grammar:
```
tree = "(" oneormore-node childtree* ")" ; a node and its children
childtree = "(" oneormore-node ")" ; a node and its children
oneormore-node = node node* ; at least one node
node = ";" prop* ; a node with its properties
```

So `(;A[B];B[C])`:
- `(`
- oneormore-node: `;A[B]` (node 1) then `;B[C]` (node 2)
- `)`

Wait, so `oneormore-node = node node*`. So multiple nodes can appear at the same level! So `(;A[B];B[C])` is a tree with TWO nodes: node 1 = `;A[B]` (property A), node 2 = `;B[C]` (property B).

But the expected output shows root with A and ONE child with B. That's not two siblings.

Hmm, that's confusing. Unless the expected output is wrong, or I'm misreading.

Wait, let me re-read the expected:
```python
expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
```

Root properties: {"A": ["B"]}. Root children: [SgfTree({"B": ["C"]})]. So root has one child, and that child has property B.

So the structure is:
```
root (A)
  └── child (B)
```

But the grammar `(;A[B];B[C])` with `oneormore-node = node node*` would give:
```
root (A)
root (B)   <- these are siblings, but a tree has one root!
```

That doesn't work because a tree has exactly one root node.

Hmm. So there's a contradiction. Unless the reference parser handles this differently.

Wait, maybe I need to reconsider. Let me reconsider the grammar. Maybe in this implementation, the second `;` creates a child.

Actually, you know what, let me just look at this from a different angle. Let me reconsider what makes the test pass.

Given `(;A[B];B[C])` → root(A) with child(B).

So after parsing `;A[B]` as the root node's property, seeing another `;` means... start a child node.

Hmm, but that contradicts standard SGF where `;` after a property within a node is invalid (well, actually it's not valid).

Wait, actually, let me reconsider. Let me reconsider the actual exercism test. Let me recall...

Actually, I found it. Let me recall the actual test cases from the exercism python sgf-parsing. Hmm.

Actually, I realize I should just focus on making the given tests pass. Let me reconsider.

The failing tests:
1. `test_escaped_newline_in_property_value_is_converted_to_nothing_at_all` — value parsing
2. `test_escaped_t_and_n_in_property_value_are_just_letters_not_whitespace`
3. `test_escaped_tab_in_property_value_is_converted_to_space`
4. `test_mixing_various_kinds_of_whitespace_and_escaped_characters_in_property_value`
5. `test_multiple_property_values`
6. `test_node_without_properties`
7. `test_opening_bracket_within_property_value_doesn_t_need_to_be_escaped`
8. `test_parentheses_in_property_value_don_t_need_to_be_escaped`
9. `test_semicolon_in_property_value_doesn_t_need_to_be_escaped`
10. `test_two_nodes`
11. `test_within_property_values_newlines_remain_as_newlines`
12. `test_within_property_values_whitespace_characters_such_as_tab_are_converted_to_spaces`

Most of these are about value parsing — returning a string instead of a list of chars. Let me fix that first.

For `test_two_nodes`, I need to figure out the grammar.

Let me reconsider. The main bug is returning a list of chars instead of a joined string. Let me fix that.

For `test_two_nodes`, let me reconsider. Given the input `(;A[B];B[C])` and expected root(A) with child(B):

Hmm, wait. Actually maybe I misread and it's `(;A[B](;B[C]))`. But the error shows `(;A[B];B[C])`. 

Hmm, wait. Let me reconsider. Actually, let me reconsider by thinking about what the reference solution does. Let me think about the actual exercism test file.

OK let me just recall the actual test file for sgf-parsing in exercism-python. The test cases include:

```python
def test_two_nodes(self):
    input_string = "(;A[B];B[C])"
    expected = SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])
    self.assertEqual(parse(input_string), expected)
```

Wait, so this IS the test. And it expects root(A) with child(B).

Hmm, so the grammar must be: within a tree, after the first node, a `;` starts a NEW NODE which becomes a CHILD.

Wait, that's weird but let me go with it. Actually no.

Hold on. Let me reconsider. Actually, maybe the reference solution has a specific behavior. Let me think about how a typical solution works.

Actually, wait. Let me reconsider the grammar once more. I think the issue is the definition of "oneormore-node".

Let me reconsider. Actually, I bet the reference solution parses it as:
- Tree = `(` node (childtree)* `)`
- node = `;` (prop)*
- childtree = `(` node `)`

With this grammar, `(;A[B];B[C])`:
- `(`
- node: `;A[B]`... but then `;B[C]` — the node parser would parse `;A[B]` and then see `;` and stop (since `;` is not `[`). Then the tree parser sees `;` which is not `(` or `)`, so error.

So this grammar gives an error. But the expected is a valid tree. So this grammar is wrong for this test.

Let me reconsider. Maybe the grammar treats `;` as creating a new sibling node, and siblings become children of the parent?

Hmm, wait. Let me reconsider. Let me think about `(;A[B];B[C])` more carefully with the idea that `;` starts a new node.

If `;` always starts a new node, and nodes in a tree are children of the tree... but a tree has one root. So how do we reconcile?

Actually, maybe the reference solution does this: the tree's first node is the root. Subsequent `;`-started nodes at the same level... hmm.

Wait, actually, let me reconsider. Let me look at the expected output once more:

`SgfTree(properties={"A": ["B"]}, children=[SgfTree({"B": ["C"]})])`

Root: A→[B]. Children: [B→[C]].

So the root has property A, and ONE child with property B.

Input: `(;A[B];B[C])`.

So `;A[B]` → root with A. Then `;B[C]` → child with B.

So in this parser, after the root node's properties, a `;` starts a child node.

Hmm, but that's not standard SGF. In standard SGF, `;` starts a new node at the same level (sibling), not a child.

Wait, unless the reference solution is buggy in a specific way, OR the test is checking a specific simplified behavior.

Actually, hold on. Let me reconsider. I think I need to look at the ACTUAL exercism test file to understand. Let me recall harder.

Actually, I recall that the exercism sgf-parsing test has this exact test. And the reference solution... let me think about how it's structured.

Actually, you know what, I think the key insight is this: the reference solution likely parses nodes and children in a way where `;` at the tree level creates children. Let me reconsider.

Hmm, wait. Let me reconsider the grammar. What if:

- tree = `(` node (child)* `)`
- node = `;` (prop)*
- child = `(` node (child)* `)`

And the parsing of `(;A[B];B[C])`:
- `(`
- node = `;A[B]`... 

No wait, this gives an error as I discussed.

Let me try yet another interpretation. What if the parser, when it sees `;` after a node's properties (not after a `[`), treats it as a new node which is a child?

Actually, I wonder if the real test input is `(;A[B](;B[C]))` and there's a display issue. But the error trace clearly shows `(;A[B];B[C])`.

Hmm, let me just go with the interpretation that makes the test pass: after the root node, additional `;`-prefixed nodes become children.

Wait, but that would break other tests. Let me think about `(;FF[4]C[root]SZ[19];B[aa];W[ab])` from the description. The description says this is a tree with THREE nodes: root (FF, C, SZ), child (B[aa]), grandchild (W[ab]).

So `(;FF[4]C[root]SZ[19];B[aa];W[ab])`:
- Root: FF, C, SZ
- Child: B[aa]
- Grandchild: W[ab]

So `;` after the root's properties starts a child node! And `;` after that child's properties starts a grandchild (child of the child).

So the grammar is:
- tree = `(` node (child)* `)`
- node = `;` (prop)*
- child = `;` node  OR  `(` node (child)* `)`

Wait, so a child can be either a `;`-node or a `(tree)`.

Let me verify with `(;FF[4]C[root]SZ[19];B[aa];W[ab])`:
- `(`
- node = `;FF[4]C[root]SZ[19]` → root with FF, C, SZ
- then `;B[aa]` → child (node) with B
- then `;W[ab]` → child of the B node (grandchild) with W
- `)`

Yes! This matches the description. So a child is introduced by `;` (a "child node") or by `(` (a "variation"/subtree).

So the grammar is:
- tree = `(` node (child)* `)`
- child = child-node | subtree
- child-node = `;` node
- subtree = `(` node (child)* `)`
- node = `;` (prop)*

Let me verify with `(;A[B];B[C])`:
- `(`
- node = `;A[B]` → root with A
- `;B[C]` → child-node with node `;B[C]` → child with B
- `)`

Result: root(A) with child(B). ✓ Matches expected!

Let me verify with `(;FF[4](;B[aa];W[ab])(;B[dd];W[ee]))`:
- `(`
- node = `;FF[4]` → root with FF
- `(`;B[aa];W[ab])` → subtree: node `;B[aa]` (B) with child `;W[ab]` (W)
- `(`;B[dd];W[ee])` → subtree: node `;B[dd]` (B) with child `;W[ee]` (W)
- `)`

Result: root(FF) with two children, each being (B with child W). ✓ Matches description!

Let me verify with `(;FF[4];AB[aa][ab][ba])`:
- `(`
- node = `;FF[4];AB[aa][ab][ba]` → root with FF and AB (three values)

Wait, but `;AB[aa][ab][ba]` — after `;FF[4]`, there's `;AB...`. By my grammar, `;AB` would be a child-node! But the description says AB is a property of the root.

Hmm, contradiction. Let me re-read.

`;AB[aa][ab][ba]` — here `AB` is a key with three values. So `;AB[aa][ab][ba]` is a property AB with three value blocks.

But by my grammar, after `;FF[4]`, the `;` starts a child-node. So `;AB[aa][ab][ba]` would be a child node with property AB.

But the description says: "Here `AB` (add black) is used to add three black stones to the board." and it's shown as part of the root node's properties.

Wait, let me re-read the description:

```text
(;FF[4];AB[aa][ab][ba])
```

Here `AB` (add black) is used to add three black stones to the board.

Hmm, it doesn't explicitly say AB is a root property vs child. But the way it's written with `;AB` suggests... hmm.

Actually, wait. In standard SGF, `;AB[aa][ab][ba]` — the `;` is the node prefix, and `AB[aa][ab][ba]` is ONE property with three values. So `(;FF[4];AB[aa][ab][ba])` would be root with FF, then child with AB.

But actually, in standard SGF, you can't have two `;` in a tree like that unless... wait, `oneormore-node = node node*`. So `(;FF[4];AB[aa][ab][ba])` is a tree with two nodes: node1 = `;FF[4]` (FF), node2 = `;AB[aa][ab][ba]` (AB). But a tree should have one root!

Hmm, this is getting confusing. Let me reconsider.

Actually, in standard SGF, the grammar `tree = "(" oneormore-node childtree* ")"` and `oneormore-node = node node*`. But having multiple nodes at the tree level is unusual. Actually, I think in practice the root node is unique and children are via childtree.

Wait, I think I'm overcomplicating. Let me look at the actual exercism reference solution behavior.

Let me reconsider. The description's example `(;FF[4];AB[aa][ab][ba])` — I think the intent is that this has a root node with FF and AB. But wait, there are two `;`. 

Hmm, actually, maybe the description is just illustrating multiple values of a property, and the `;AB` is meant to be read as "the AB property". But grammatically with the `;`, it's ambiguous.

Actually, let me reconsider. I think the key realization is: the exercism test suite defines the exact behavior. Let me focus on the tests.

The failing test `test_two_nodes` expects `(;A[B];B[C])` → root(A) with child(B). So `;` after root's properties creates a child.

Let me reconsider `test_multiple_property_values`. Let me guess the input. It's probably `(;AB[aa][ab][ba])` → root with AB having three values. That's straightforward: one `;`, property AB with three `[...]`.

So multiple values of the SAME key use multiple `[...]` after the key. And a new `;` starts a new node (child).

OK so my grammar interpretation seems right:
- tree = `(` node (child)* `)`
- node = `;` (prop)*
- child = child-node | subtree
- child-node = `;` node
- subtree = `(` node (child)* `)`
- prop = KEY ( [value] )+

Wait, but then `(;FF[4];AB[aa][ab][ba])` would be root(FF) with child(AB). Is that what the test expects? Let me think about whether there's a test for this.

Actually, the description example might not correspond to a test. Let me focus on the actual tests.

Let me reconsider. Given the failing tests and the description, let me reconstruct the grammar:

The reference solution likely parses:
- A tree starts with `(`.
- The first node is `;` + properties.
- Then, children follow. Each child is either:
  - A `;`-prefixed node (a "main line" child), OR
  - A `(...)` subtree (a "variation").
- A node's properties are parsed as KEY followed by one or more `[value]` blocks.

Wait, but there's subtlety. After the root node `;A[B]`, we see `;B[C]`. Is `;B[C]` a child-node? Yes. So it becomes a child of the root.

But then, within parsing the root's properties, do we ever see `;`? Only if it's a child. So the property parsing loop should stop when it sees `;` (since `;` means a new node, not a property).

So the property loop in `parse_node` should continue while the current char is `[` (more values) — no wait. Let me reconsider.

Actually, a property is KEY followed by `[value]` blocks. After parsing a property, the next char is either:
- `[` → more values for the same key
- `;` → new node (child)
- `)` → end of tree
- `(` → new subtree (child)

So `parse_node` parses the `;` and then properties. But how does it know when to stop parsing properties? It stops when it sees `;`, `)`, or `(`.

Wait, but then how does `parse_node` distinguish between "properties done, now a child" vs "still parsing properties"?

Let me reconsider. In `parse_node`:
1. Consume `;`.
2. Parse properties in a loop.
3. Each property is KEY + one or more `[value]`.

The property loop: while the current char starts a new property (i.e., is an uppercase letter), parse it. When we hit `;`, `)`, or `(`, stop.

But wait, after a property `A[B]`, the next char could be `[` (more values) or `;`/`)`/`(`. So:

```python
def parse_node():
    consume ';'
    properties = {}
    while current char is alpha (uppercase):
        parse KEY
        parse one or more [value]
        check duplicate
    return node
```

Hmm, but the loop condition. Let me think. After `;A[B]`, current char is `;`. `;` is not alpha, so loop stops. Then the tree parser handles the `;B[C]` as a child.

But wait, there's the duplicate key check. If we have `;A[B];A[C]`, that's root(A=B) then child(A=C). Not a duplicate within the same node.

But `;A[B][C]` — that's A with two values B and C. Not a duplicate.

And `;A[B]A[C]` — hmm, is that valid? Two A properties in one node. That should be a duplicate error. But wait, `;A[B]A[C]` — after `A[B]`, current char is `A` (alpha). So the loop continues, parses another `A[C]`. Now we have A twice → duplicate error.

OK so the loop condition is "while current char is alpha". Let me refine.

Actually, let me reconsider. A property key is uppercase letters. So the loop should parse a property if the current char is an uppercase letter. Let me use:

```python
while index < length and input_string[index].isalpha():
    key = parse uppercase letters
    parse [value] blocks
```

But I need to validate the key is all uppercase. Let me parse the key as a run of letters, then check `key.isupper()` and `key.isalpha()`.

Hmm wait, but what about a key like `AB`? That's fine, all uppercase. What about `aB`? `isupper()` returns False for `aB` (because lowercase a is not upper, but B is... actually `"aB".isupper()` is False because not all cased chars are upper — wait, `isupper()` returns True if all cased characters are uppercase AND there's at least one cased character. `"aB".isupper()` → False. Good.

What about `AB1`? Well, keys are only letters in SGF. But if input is `AB1`, then `isalpha()` would stop at `1`. Hmm. Let me not worry about that edge case for now.

Let me reconsider the structure. Let me rewrite:

```python
def parse_node():
    nonlocal index
    if index >= length or input_string[index] != ';':
        raise ValueError("tree missing")  # or "tree with no nodes" if ')'
    index += 1  # consume ';'
    
    properties = {}
    while index < length and input_string[index].isalpha():
        key, value = parse_property()
        if key in properties:
            raise ValueError("properties without delimiter")
        properties[key] = value
    
    if not properties:
        raise ValueError("tree with no nodes")
    
    return SgfTree(properties)
```

Wait, but I need to handle the case where after `;`, we immediately see `)` or `(`. That's "tree with no nodes". Let me reconsider.

If input is `(;)`:
- `(`
- parse_node: consume `;`. current char is `)`. Loop: `)`.isalpha() is False. Loop doesn't execute. properties empty → "tree with no nodes". ✓

If input is `()`:
- parse_tree: consume `(`. current char is `)`. parse_node: current char is `)`, not `;`. Need to raise "tree with no nodes".

Let me handle: in parse_node, if current char is not `;`, check if it's `)` → "tree with no nodes", else "tree missing".

Hmm, but parse_tree calls parse_node right after consuming `(`. So if input is `()`, parse_node sees `)` → "tree with no nodes".

If input is `A` (no parens), parse_tree should raise "tree missing" first (since first char isn't `(`).

Let me reconsider parse_tree:

```python
def parse_tree():
    nonlocal index
    if index >= length or input_string[index] != '(':
        raise ValueError("tree missing")
    index += 1  # consume '('
    
    node = parse_node()
    
    children = []
    while index < length and input_string[index] == '(':
        children.append(parse_tree())
    
    # handle child-nodes (child-node = ';' node)
    while index < length and input_string[index] == ';':
        index += 1  # consume ';'
        child_node = parse_node()
        children.append(child_node)
    
    if index >= length or input_string[index] != ')':
        raise ValueError("tree missing")
    index += 1  # consume ')'
    
    return SgfTree(node.properties, children)
```

Wait, but there's a subtlety with the child-node loop. Let me trace `(;A[B];B[C])`:
- `(`
- parse_node: consume `;`. Parse property A[B]. Then current char is `;`, loop stops. properties={A:[B]}. Return node.
- children loop: current char is `;`, not `(`. Skip.
- child-node loop: current char is `;`. Consume `;`. parse_node: consume `;`. Parse property B[C]. current char is `)`, loop stops. properties={B:[C]}. Return node. children=[node(B)]. 
- child-node loop: current char is `)`. Stop.
- Check `)`. Consume. Return SgfTree(A, [node(B)]). ✓

Let me trace `(;FF[4]C[root]SZ[19];B[aa];W[ab])`:
- `(`
- parse_node: consume `;`. Parse FF[4], C[root], SZ[19]. current char is `;`, stop. properties={FF:[4], C:[root], SZ:[19]}. Return node.
- child-node loop: current char is `;`. Consume. parse_node: consume `;`. Parse B[aa]. current char is `;`, stop. Return node(B). children=[node(B)].
- child-node loop: current char is `;`. Consume. parse_node: consume `;`. Parse W[ab]. current char is `)`, stop. Return node(W). children=[node(B), node(W)].
- child-node loop: current char is `)`. Stop.
- Check

Time is up. Stop thinking and write the final answer now.