The test `test_all_lowercase_property` uses input `(;a[b])`. The key is `a` which is lowercase, so it should raise "property must be in uppercase".

The problem is that in `_parse_node`, the loop condition is `s[index].isupper()`. For input `a`, `s[0]` is `a` which is NOT uppercase, so the loop doesn't execute, and we never call `_parse_key`. Then the loop ends, and we return the node. Back in `_parse_group`, we're at index pointing at `a`, which is not `;` or `(`, so we raise "properties without delimiter".

I need to handle the case where the first property key is not uppercase. Let me change the loop condition to detect the start of a property differently.

The issue: a property key starts with an uppercase letter. But if we encounter a character that's not uppercase at the start of a property, we should still try to parse it as a key to give the right error message.

Let me think about this. The loop should continue while we're at a position that could start a new property. A property key is uppercase letters. But if the first char is lowercase like `a`, we want to parse it as a key and get the "must be in uppercase" error.

So I should change the loop to run as long as we're not at `)` (end of group) and not at `;` or `(` (which would be handled by the group loop). Actually, let me reconsider.

In `_parse_node`, the loop should continue as long as the current character could begin a property. Properties begin with uppercase letters. But we want to catch lowercase keys too.

Let me change the condition: continue while `index < len(s)` and `s[index] != ')'`. Because within a node, properties are separated and there shouldn't be `;` or `(` inside a node (those are handled at the group level). Actually wait, could there be a `;` inside a node? No. A node is `;` followed by properties. Properties are `KEY[value]`. So within `_parse_node`, we parse properties until we hit `)` (end of group) or... hmm.

Actually the group loop handles `;` and `(`. So `_parse_node` is called after a `;` (either the leading one or a node separator). It should parse properties until it hits `)` or `;` or `(`.

Let me change the loop condition to: `while index < len(s) and s[index] != ')' and s[index] != ';' and s[index] != '('`.

But then for input `a[b]`, `s[0]` is `a`, which is not `)`, `;`, or `(`, so the loop executes. `_parse_key` is called, parses `a`, checks `key.isupper()` → False, raises "property must be in uppercase". 

Wait, but `_parse_key` reads until `[`. For `a[b]`, it reads `a`, then hits `[`, returns key=`a`. Then `key.isupper()` is False → raises. 

Let me verify the other tests still pass. The condition change means `_parse_node` will now also try to parse keys that start with non-uppercase. That's what we want for the error case.

But wait, what about the case where `_parse_node` is called and the first char is `)`? That means empty node. Then loop doesn't execute, returns empty properties. But that shouldn't happen because the group checks for `;` before calling `_parse_node`. Actually in the group loop, when we see `;`, we consume it and call `_parse_node`. So `_parse_node` always starts after a `;`. Good.

Let me also double check: what if a property value parsing leaves us at a position, and then the next char is not uppercase? For example, malformed input. The loop would exit and return. That's fine.

Let me update the loop condition.

Actually, let me reconsider. The condition `s[index].isupper()` was too restrictive. Let me use a condition that detects the start of a property. A property key is a sequence of uppercase letters followed by `[`. 

The simplest fix: change the while condition to check that we're not at a delimiter that ends the node. Let me use:

```python
while index < len(s) and s[index] != ')' and s[index] != ';' and s[index] != '(':
```

This handles the lowercase case because `a` is none of those, so we enter the loop and `_parse_key` raises the right error.

Let me verify with `test_all_lowercase_property`: input `(;a[b])`. 
- `_parse_group`: index 0 is `(`, consume → index 1. index 1 is `;`, consume → index 2.
- `_parse_node` at index 2: `s[2]` = `a`. Loop condition: `a` != `)`, `;`, `(` → True. Enter loop.
- `_parse_key` at index 2: reads `a`, hits `[` at index 3. key = `a`. `key.isupper()` → False → raise "property must be in uppercase". 

Now let me make sure the other tests still pass. The main concern is whether changing the condition breaks anything. Since properties always start with uppercase, and the only non-uppercase chars that would appear at a property-start position are... well, in valid input, none. So the condition change only affects error cases. Good.

Let me write the final version.