Let me implement the JSON Patch algorithm carefully.

Let me think about the requirements:

1. `apply(document, patch)` applies a list of operations to a JSON-like value and returns the new value.
2. The input document must not be changed, not even when an error happens halfway.
3. Operations: `add`, `remove`, `replace`, `move`, `copy`, `test`.
4. Paths are JSON Pointers.
5. Any problem raises `PatchError` with attributes `index` and `reason`.

Let me think about the reasons:
- `invalid operation` (unknown `op`, or a missing `path`, `value` or `from`)
- `invalid path`
- `not found` (the target or its parent does not exist, an index is out of range or not written as described above, or the parent is not a list or a dict)
- `test failed`
- `move into itself`

`str(error)` is `operation INDEX: REASON`.

Let me think about the path parsing.

A path is a JSON Pointer:
- `""` is the whole document
- otherwise it is `/` followed by tokens separated by `/`
- `~1` means `/` and `~0` means `~` (in this order: `~01` is `~1`)
- In a dict a token is a key; in a list it is an index written in decimal without leading zeros (`0` itself is fine), or `-` meaning "after the last element" (only allowed where the operation adds something).
- A path that does not start with `/` (and is not empty) is invalid.

So for path parsing:
- If path is `""`, it's the whole document.
- Otherwise, it must start with `/`. If not, `invalid path`.
- Split by `/`, the first element is empty (before the first `/`). The rest are tokens.
- Decode each token: replace `~1` with `/` and `~0` with `~`. Must be done in order: first `~1` -> `/`, then `~0` -> `~`. Wait, the spec says `~01` is `~1`. So we replace `~1` with `/` first, then `~0` with `~`. Let me verify: `~01` -> replace `~1` with `/` gives `~1`? No wait.

Let me think. The standard JSON Pointer escaping: first replace `~` with `~0`, then `/` with `~1`. To decode, reverse: first replace `~1` with `/`, then replace `~0` with `~`.

Consider `~01`:
- Replace `~1` with `/`: `~01` -> the substring `~1` is at position 1-2, so `~01` becomes `~` + `/` = `~/`. 

Hmm wait, `~01` = characters `~`, `0`, `1`. The substring `~1` would be characters at index 1 and 2 (`0` and `1`)? No. `~1` is `~` followed by `1`. In `~01`, we have `~`, `0`, `1`. Is there a `~1` substring? The `~` is at index 0, followed by `0`, not `1`. So no `~1` substring. So after replacing `~1` with `/`, `~01` stays `~01`. Then replace `~0` with `~`: `~01` -> `~` + `1` = `~1`. 

So `~01` decodes to `~1`. That matches the spec.

Now let me think about the operations.

### `add`
- in a dict, sets the key (replacing an existing value)
- in a list, inserts before the index (`len(list)` and `-` append)
- with path `""`, replaces the whole document

For `add` with path `""`: replace the whole document with `value`.

For `add` to a dict: set `dict[key] = value`. The key is the last token. The parent is found by traversing all but the last token. If the parent doesn't exist, `not found`. If the parent is not a dict, `not found`.

Wait, but for `add` in a dict, "sets the key (replacing an existing value)". So even if the key doesn't exist, we add it. So the parent must exist and be a dict, but the key itself may or may not exist.

For `add` to a list: 
- If the token is `-`, append (insert at end).
- If the token is an index, insert before that index. The index must be in range `[0, len(list)]`. If index > len(list), `not found`. If index is out of range, `not found`.
- The token must be a valid index (decimal without leading zeros). If not, `not found`? Or `invalid path`? Let me think. The spec says "an index is out of range or not written as described above" is `not found`. So a malformed index is `not found`.

Hmm, but wait. Let me reconsider. For `add`, the token being `-` is only allowed where the operation adds something. `add` adds something, so `-` is allowed.

### `remove`
- the target must exist
- removes the value at `path`
- with path `""`? Can you remove the whole document? Hmm. Let me think. The target must exist. If path is `""`, the target is the whole document, which exists. But removing it... what do we return? Let me think about this. Actually, the spec doesn't explicitly say. Let me consider: remove with path `""` would remove the whole document. But then what's the result? This is ambiguous. Let me handle it: if path is `""` and op is `remove`, we'd return... hmm. Actually maybe we should just handle it as removing the root. But the root isn't inside anything. Let me think about how to structure this.

Actually, let me reconsider the whole structure. Let me think about how to implement the traversal.

Let me define a helper that, given a parent container and a list of tokens (the path minus the last token), traverses to find the parent. Then the last token is the target.

For path `""`, there are no tokens, so the "parent" is the document itself, and there's no target token. This is the special case of replacing the whole document.

Let me handle path `""` specially for each operation:
- `add`: replace whole document with `value`.
- `remove`: remove whole document. Hmm, what to return? Let me think... Maybe return None? Or maybe this isn't tested. Actually, let me think. The JSON Patch spec (RFC 6902) says remove with path "" is not valid because you can't remove the root. But this task's spec is custom. Let me just handle it gracefully. Actually, let me reconsider.

Hmm, let me re-read: "remove: the target must exist". With path `""`, the target is the whole document. If we remove it... The result would be... there's no document left. I think for this task, maybe path `""` with remove isn't tested, but let me handle it by returning None or something. Actually, let me think about what makes sense.

Actually, let me reconsider. Let me look at how the operations should return the new document.

For most operations, we mutate a copy of the document and return it. Let me think about whether to deep copy.

"The input document must not be changed, not even when an error happens halfway."

So I need to make sure the original document is never mutated. The safest approach is to deep copy the document at the start, then work on the copy. But wait, that might be expensive, but correctness first. Actually, deep copying at the start means even if an error happens, the original is unchanged. And operations work on the copy.

But there's a subtlety with `copy` operation: "later changes to one must not affect the other". So when we copy a value, we need to deep copy it. If we deep copy the whole document at the start, then copy operations need to deep copy the referenced value.

Let me think. If I deep copy the document at the start, then all subsequent operations work on this copy. For `copy` and `move`, I need to make sure the value being copied/moved is itself a fresh copy so that later modifications don't affect... wait, but if I've already deep copied the whole document, then any value within it is already independent of the original. But the issue is: after a `copy`, if I modify the copied value, it shouldn't affect the source. If I just reference the same object, modifying one affects the other. So for `copy`, I need to deep copy the value.

Actually, let me reconsider. Let me deep copy the whole document at the start. Then:
- `add`, `remove`, `replace` work on the copy.
- `copy`: deep copy the value at `from`, add it at `path`.
- `move`: deep copy the value at `from` (or move it), remove from `from`, add at `path`.

Wait, for `move`, do we need to deep copy? Moving means the value leaves `from` and goes to `path`. Since it's the same object being relocated, and the original document is already a deep copy, there's no aliasing issue with the original. But could there be an aliasing issue between `from` and `path`? No, because we're relocating. Let me think... Actually, if we move a value from A to B, and B was previously some value, we replace B with the moved value. The moved value is now only at B (removed from A). So no aliasing. But to be safe, maybe deep copy on move too? The spec only mentions `copy` needing a deep copy. Let me deep copy on both to be safe. Actually, let me reconsider—moving and then the spec says for copy "later changes to one must not affect the other". For move, since it's relocated, there's no "one and other" issue. But let me deep copy anyway for safety. Hmm, actually, let me not over-think. Let me deep copy on copy, and for move, I'll just relocate (pop and set). Actually wait, there might be a subtle issue. Let me think about move where from and path share a parent.

Actually, let me just deep copy on both copy and move to be safe. It's cleaner.

Hmm, but actually, let me reconsider the deep copy at the start. If I deep copy at the start, then for `copy`, the source value is already part of the deep-copied document. If I then deep copy it again and add at path, that's fine. Let me just do deep copy on copy and move.

Wait, but there's a subtlety. Let me reconsider whether to deep copy at the start or to be more careful. Let me deep copy at the start. That guarantees the original is never touched.

Actually, let me reconsider. There's a subtle issue with deep copying at the start vs. during operations. Consider the `test` operation—it just compares, no mutation. Consider `replace`—it sets a value. If I deep copy at the start, all good.

Let me go with: deep copy the document at the start using `copy.deepcopy`. Then operate on the copy.

Now, let me think about the traversal logic.

Let me define a function to parse the path into tokens.

```python
def parse_path(path):
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError with reason "invalid path"
    # Split by /
    parts = path.split("/")
    # parts[0] is "" (before first /)
    tokens = []
    for p in parts[1:]:
        # decode
        p = p.replace("~1", "/").replace("~0", "~")
        tokens.append(p)
    return tokens
```

Wait, but I need to distinguish between "invalid path" and other errors. The path parsing itself: if the path doesn't start with `/` and isn't empty, it's `invalid path`. Otherwise, the tokens are parsed.

Now, for each operation, I need to traverse to the parent and then apply the operation using the last token.

Let me think about the traversal. Given tokens, I traverse from the document root.

For `add` to a dict:
- If tokens is empty: replace whole document.
- Else: parent = traverse(document, tokens[:-1]). Then last = tokens[-1]. If parent is not a dict, `not found`. Set parent[last] = value.

Wait, but for `add`, the key may not exist yet. So we don't check if the key exists; we just set it. But the parent must exist and be a dict.

For `add` to a list:
- parent = traverse(document, tokens[:-1]). If parent is not a list, `not found`.
- last = tokens[-1]. If last == "-", append. Else, parse as index. If invalid format (leading zeros, non-digit), `not found`. If index out of range [0, len], `not found`. Insert before index.

Hmm wait, for `add` to a list, the parent is found by traversing tokens[:-1]. But what if tokens has only one element? Then tokens[:-1] is empty, so parent is the document itself, which must be a list.

Let me think about `remove`:
- If tokens is empty: remove whole document. Return... hmm. Let me handle: if path is "", remove returns None? Or maybe this raises. Let me think. Actually the spec says "the target must exist". The whole document exists. So remove it. But what's the new document? I'll return None. Actually, let me reconsider—maybe path "" with remove should just work and return None. Let me handle it.

Actually, wait. Let me reconsider. Let me re-read the spec for remove: "remove: the target must exist". And not found is "the target or its parent does not exist". So for path "", the target is the whole doc, which exists, so remove it. The result is... the document is gone. I'll return None. But this is an edge case. Let me handle it by returning None.

Hmm, but actually, maybe I should think about whether remove with path "" is even meaningful. Let me just handle it: if tokens is empty and op is remove, return None.

- Else: parent = traverse(document, tokens[:-1]). If parent doesn't exist (i.e., traversal fails), `not found`. If parent is not a dict/list, `not found`. Check target exists: if dict, key must exist; if list, index must be valid. If not, `not found`. Remove it.

For `replace`:
- The target must exist.
- If tokens is empty: replace whole document with value.
- Else: parent = traverse. Check target exists. Set target = value.

For `move`:
- removes the value at `from` and adds it at `path`.
- `path` may not be inside `from`.
- moving to the same path does nothing.
- If path is "" for move? Hmm. Moving to the whole document. Let me think. If path is "", then we're replacing the whole document with the value at `from`. And `from` may not be inside path... path is "", which is the whole doc, so everything is inside it. So moving to "" would always be "move into itself"? Unless from is also "". Let me handle: if path is "" and from is "", moving to same path does nothing. If path is "" and from is not "", then from is inside path (since path is everything), so "move into itself". Hmm, this is an edge case. Let me handle it carefully.

Let me think about the "move into itself" check. "path may not be inside from (a path is inside another if it starts with it followed by /)". So path is inside from if path == from + "/" + something, i.e., path starts with from followed by "/".

Wait, let me re-read: "a path is inside another if it starts with it followed by /". So `path` is inside `from` if `path` starts with `from` followed by `/`. So `path` starts with `from + "/"`.

For example, from = "/a", path = "/a/b". path starts with "/a/" -> yes, path is inside from. So move into itself.

from = "/a", path = "/a" -> path does not start with "/a/" (it's exactly "/a"). So not inside. Moving to same path does nothing.

from = "/a", path = "/ab" -> path starts with "/a" but not "/a/". So not inside. OK.

Let me implement: `is_inside(path, from_path)`: return path.startswith(from_path + "/").

But we need to compare the raw path strings or the parsed tokens? Let me think. The JSON Pointer paths. If I compare raw strings, "/a" + "/" = "/a/", and "/a/b".startswith("/a/") -> True. That works. But what about encoding? If a key contains a slash, e.g., from = "/a~1b", path = "/a~1b/c". Raw: from + "/" = "/a~1b/", path = "/a~1b/c". startswith -> True. Good. But comparing raw strings could have issues if... hmm, actually let me think. Comparing raw strings should be fine because the encoding is consistent. Actually wait, there's a subtle issue. Consider from = "/a" and path = "/a/0". Raw: "/a/" + ... yes. But what about from = "/a" and path = "/a"? Not inside. Good.

Hmm, but actually there's a subtle issue with comparing raw path strings vs decoded tokens. Let me think of a case. Suppose from = "/~0" (decodes to "/~") and path = "/~0/0" (decodes to "/~/0"). Raw: from + "/" = "/~0/", path = "/~0/0". startswith -> True. Good.

But consider from = "/a" and path = "/a~1b/...". Hmm, from + "/" = "/a/", path = "/a~1b/...". Does "/a~1b/..." start with "/a/"? "/a~" vs "/a/" -> no, because the third char is "~" not "/". So not inside. Correct, because "/a~1b" decodes to "/a/b" which is a different key from "/a".

OK so comparing raw strings seems to work. But let me double check the edge case where from is "" (whole doc). from + "/" = "/". path = "/a". startswith("/") -> True. So path is inside from. Correct, everything is inside the whole doc. And if path is also "", then from + "/" = "/", path = "" doesn't start with "/". So not inside. And moving to same path (both "") does nothing. Good.

Actually wait, I need to be careful. Let me reconsider using raw strings for the inside check. Let me use the raw path strings as given in the operation. That's what the spec implies ("a path is inside another if it starts with it followed by /").

Now for `move`:
- Parse `from` and `path`.
- Check if path is inside from (using the raw strings). If so, `move into itself`.
- If path == from (raw strings equal), moving to same path does nothing. Return document unchanged.

Wait, "moving to the same path does nothing". Same path—does that mean raw string equal, or decoded tokens equal? Let me think. If from = "/a" and path = "/a", same path. But what about from = "/a" and path = "/a" obviously same. I think raw string equal is fine, but let me consider decoded equality. Actually, two different raw strings could decode to the same token sequence? E.g., from = "/~0" and path = "/~0"—same. I don't think two different raw strings decode to the same thing unless... hmm, actually the decoding is injective? Let me think. `~0` -> `~`, `~1` -> `/`. Could "/a~0" and "/a~1" decode to the same? No, "~0"->"~" and "~1"->"/". Different. Could there be ambiguity? The decoding is: replace ~1 with /, then ~0 with ~. This is the inverse of the encoding (replace ~ with ~0, then / with ~1), which is injective. So different raw strings decode to different token sequences. Therefore raw string equality == decoded equality. Good, I'll use raw string equality for "same path".

Hmm wait, actually let me reconsider. Is the decoding truly injective? Consider the raw string "/". It decodes to token "". Another raw string? There's only one way to write the empty token. I think it's injective. Let me just use raw string comparison.

- Move: 
  - Get the value at `from`. If `from` doesn't exist, `not found`.
  - Remove it from its location.
  - Add it at `path`.
  - But wait, order matters. If path is inside from, we already checked that's an error. If path is not inside from, then removing from `from` first, then adding at `path` should be fine.

Actually, let me think about the order. RFC 6902 says for move: "This op removes the value at the specified location and adds it at the target location." The removal happens first, then addition. But if path is inside from, that's an error (move into itself). So we check that first.

Let me implement move as:
1. Check path inside from -> `move into itself`.
2. If path == from -> do nothing (return doc).
3. Get value at from (traverse). If not found, `not found`.
4. Remove value from from.
5. Add value at path.

But wait, there's a subtlety. When we remove from `from` and then add at `path`, the `path` traversal might be affected if `from` was an ancestor. But we've excluded that case (path not inside from). However, could removing from `from` affect the parent of `path`? Only if `from` is an ancestor of `path`, which we've excluded. Or if `from` == parent of path? Hmm. Let me think. E.g., from = "/a", path = "/b". Remove "/a", then add at "/b". The parent of "/b" is the root, unaffected. Good.

What about from = "/a/0", path = "/a"? Remove "/a/0" (an element of list at /a), then add at "/a" (replace the whole list /a with the removed value). The parent of "/a" is the root, unaffected. Good.

What about from = "/a", path = "/a/0"? That's path inside from, excluded.

I think removing first then adding is fine as long as path is not inside from. Let me double-check the case where from is a prefix but not "inside". E.g., from = "/a", path = "/ab". Remove "/a", then add at "/ab". Parent of "/ab" is root. Fine.

Hmm, but what about this: from = "/a/1", path = "/a". Remove element at /a/1, then replace /a with it. Fine.

OK let me also think: should I get the value first (deep copy it), then remove, then add? Let me deep copy the value for safety. Actually, since we've deep-copied the whole document at the start, the value is already independent of the original. But after move, the value is at path only (removed from from). So no aliasing. But let me deep copy anyway for safety. Actually, let me reconsider—if I deep copy on move, and then there's a later operation... it's fine. Let me just relocate without deep copy for move, since it's a relocation. Actually, to be safe and consistent, let me deep copy on both copy and move. Hmm, but move relocates, so deep copy would leave the original at `from` too, which is wrong. Let me think.

For move: I want the value to end up at `path` and NOT at `from`. So I pop it from `from` and set it at `path`. If I deep copy, I'd pop the original (leaving from without it) and set a deep copy at path. That's fine too. Actually, either works. Let me just pop and set (no deep copy needed for move, since it's a relocation and the doc is already a deep copy).

Wait, but there's a subtle issue. What if `from` and `path` end up referencing the same object in a way that causes issues? No, because we pop from `from` first, then set at `path`. The object is moved. Fine.

For copy: I deep copy the value at `from`, then add it at `path`. This ensures the copy is independent.

Let me now think about `test`:
- The value at `path` must be equal to `value`.
- Equality with `==`, but `True` is not equal to `1`, `False` is not equal to `0`, and this holds inside lists and dicts.

So I need a custom equality function. In Python, `True == 1` is `True` and `False == 0` is `True`. I need to exclude these cases.

Let me write a custom equality:
```python
def deep_equal(a, b):
    if type(a) != type(b):
        # Special case: bool vs int
        # Actually, bool is a subclass of int. So type(True) is bool, type(1) is int. Different types.
        return False
    if isinstance(a, dict):
        if a.keys() != b.keys():
            return False
        return all(deep_equal(a[k], b[k]) for k in a)
    if isinstance(a, list):
        if len(a) != len(b):
            return False
        return all(deep_equal(x, y) for x, y in zip(a, b))
    return a == b
```

Wait, let me reconsider. `type(True)` is `bool`, `type(1)` is `int`. So `type(a) != type(b)` would be `True` for `deep_equal(True, 1)`, returning False. Good. And `type(None)` is `NoneType`. Good.

But wait, what about `deep_equal(1, 1.0)`? `type(1)` is int, `type(1.0)` is float. Different types, return False. Is that correct? The spec says "with `==`". In Python, `1 == 1.0` is True. But should they be equal? Hmm. The spec says equality with `==` but with the bool/int distinction. It doesn't mention int/float. Let me think. JSON doesn't distinguish int and float necessarily, but Python does. Hmm.

Actually, let me reconsider. The spec says "the value at `path` must be equal to `value` (with `==`, but `True` is not equal to `1`, `False` is not equal to `0`, and the same holds inside lists and dicts)."

So the base rule is `==`, with the exception that bool and int are not equal. So `1 == 1.0` should be... `==` says True. But should we keep that? The spec only mentions the bool/int exception. So I think `1 == 1.0` should be True (following `==`). But my type check would make them unequal.

Hmm, let me reconsider. Let me think about what's most likely intended. The spec explicitly calls out the bool/int issue because in Python `True == 1`. It doesn't call out int/float, probably because it's not an issue they care about, or because they expect `==` behavior.

Let me reconsider my equality function. Maybe I should do:
```python
def deep_equal(a, b):
    if isinstance(a, bool) != isinstance(b, bool):
        return False
    if isinstance(a, dict):
        ...
    if isinstance(a, list):
        ...
    return a == b
```

Wait, but this has issues. If a is bool and b is int, `isinstance(a, bool)` is True, `isinstance(b, bool)` is False, so they differ, return False. Good. If a is int and b is bool, same. Good. If a is int and b is int, both not bool, continue. If a is bool and b is bool, both bool, continue, then `a == b`. Good.

But what about `deep_equal(1, 1.0)`? Neither is bool, so we continue to `a == b` which is True. Good, follows `==`.

But wait, there's still an issue. What if a is a dict and b is a list? Then `isinstance(a, bool)` is False, `isinstance(b, bool)` is False, they're equal (both False), continue. Then `isinstance(a, dict)` is True, `isinstance(b, dict)` is False. Hmm, I need to handle that. Let me restructure:

```python
def deep_equal(a, b):
    # bool vs int/float
    if isinstance(a, bool) or isinstance(b, bool):
        if not (isinstance(a, bool) and isinstance(b, bool)):
            return False
    if isinstance(a, dict) and isinstance(b, dict):
        if set(a.keys()) != set(b.keys()):
            return False
        return all(deep_equal(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        return all(deep_equal(x, y) for x, y in zip(a, b))
    return a == b
```

Hmm, this is getting complicated. Let me think again.

Actually, the type-based approach might be cleaner but I need to handle the int/float question. Let me reconsider.

The issue with pure type checking: `deep_equal(1, 1.0)` returns False, but `==` says True. Which is correct per spec? The spec says "with ==", so probably True. But hmm.

Actually, let me reconsider. Let me think about what the test cases might check. The spec explicitly mentions bool vs int. It's the classic Python gotcha. I'll handle that specifically and use `==` otherwise.

Let me write:
```python
def deep_equal(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        # At least one is bool; they're equal only if both are bool and equal
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if a.keys() != b.keys():
            return False
        return all(deep_equal(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        return all(deep_equal(x, y) for x, y in zip(a, b))
    return a == b
```

Wait, there's still an issue. If a is a dict and b is a list, then neither is bool, so we skip the first check. Then `isinstance(a, dict) and isinstance(b, dict)` is False (b is list). Then `isinstance(a, list) and isinstance(b, list)` is False (a is dict). Then `a == b` -> dict == list -> False. Good.

If a is a dict and b is a dict, we check keys and values. Good.

If a is 1 and b is 1.0, neither is bool, neither is dict/list, so `a == b` -> True. Good.

If a is True and b is 1, first check: a is bool, so `isinstance(a, bool) and isinstance(b, bool) and a == b` -> True and False and ... -> False. Good.

If a is True and b is True, first check -> True and True and True -> True. Good.

If a is None and b is None, neither bool, not dict/list, `a == b` -> True. Good.

I think this works. But let me reconsider the case where a is a list and b is a dict. Neither bool. `isinstance(a, dict) and isinstance(b, dict)` -> False. `isinstance(a, list) and isinstance(b, list)` -> False (b is dict). `a == b` -> list == dict -> False. Good.

OK, this equality function looks good.

Now, let me think about the traversal function.

```python
def traverse(doc, tokens):
    """Traverse doc following tokens, returning the container at the end.
    Raises PatchError('not found') if a token doesn't exist."""
    current = doc
    for token in tokens:
        if isinstance(current, dict):
            if token not in current:
                raise PatchError("not found")
            current = current[token]
        elif isinstance(current, list):
            # token must be a valid index
            idx = parse_index(token, len(current))
            current = current[idx]
        else:
            raise PatchError("not found")
    return current
```

Wait, but I need to be careful. For traversal, when we encounter a token in a list, it must be a valid index. If not, `not found`. Let me write `parse_index`.

```python
def parse_index(token, length):
    # token must be a decimal number without leading zeros, or... 
    # Actually for traversal (not add), "-" is not allowed.
    if not token.isdigit():  # hmm, isdigit allows unicode digits
        raise PatchError("not found")
    # Check leading zeros
    if len(token) > 1 and token[0] == '0':
        raise PatchError("not found")
    idx = int(token)
    if idx < 0 or idx >= length:
        raise PatchError("not found")
    return idx
```

Wait, `token.isdigit()` returns True for unicode digits like '²'? No, '²'.isdigit() is True but int('²') fails. Let me use a stricter check. Let me check that all chars are ASCII digits 0-9.

Actually, let me reconsider. The spec says "an index written in decimal without leading zeros". So valid indices are "0", "1", "2", ..., "10", etc. No leading zeros (except "0" itself). No "+", no "-", no spaces.

Let me write a stricter check:
```python
def is_valid_index_token(token):
    if token == "":
        return False
    if not all(c in "0123456789" for c in token):
        return False
    if len(token) > 1 and token[0] == "0":
        return False
    return True
```

Hmm, but wait. For `add` with `-`, that's a special token. For traversal (in remove, replace, test, move-from), `-` is not valid. Let me handle `-` separately.

Let me reconsider. Let me define:
- For `add` to a list: token can be `-` (append) or a valid index (insert before). Valid index range is [0, len].
- For traversal in other ops: token must be a valid index in [0, len-1].

Let me write helper functions.

```python
def parse_index_strict(token):
    """Parse a token as a list index (no leading zeros). Returns int or raises."""
    if not token or not all(c in "0123456789" for c in token):
        raise PatchError("not found")
    if len(token) > 1 and token[0] == "0":
        raise PatchError("not found")
    return int(token)
```

Now let me think about the overall structure of `apply`.

```python
def apply(document, patch):
    result = copy.deepcopy(document)
    for i, op in enumerate(patch):
        result = apply_op(result, i, op)
    return result
```

Wait, but for `move` and `copy`, the `from` and `path` are in the op. Let me handle each op.

Let me define `apply_op(result, index, op)`:

```python
def apply_op(doc, index, op):
    if not isinstance(op, dict) or "op" not in op:
        raise PatchError(index, "invalid operation")
    op_type = op["op"]
    if op_type not in ("add", "remove", "replace", "move", "copy", "test"):
        raise PatchError(index, "invalid operation")
    if "path" not in op:
        raise PatchError(index, "invalid operation")
    path = op["path"]
    
    if op_type in ("add", "move", "copy"):
        if "from" in op_type... 
```

Hmm, let me restructure. Let me handle `from` requirement for move and copy.

```python
def apply_op(doc, index, op):
    if not isinstance(op, dict):
        raise PatchError(index, "invalid operation")
    if "op" not in op:
        raise PatchError(index, "invalid operation")
    op_type = op["op"]
    if op_type not in ("add", "remove", "replace", "move", "copy", "test"):
        raise PatchError(index, "invalid operation")
    if "path" not in op:
        raise PatchError(index, "invalid operation")
    path = op["path"]
    
    if op_type in ("move", "copy"):
        if "from" not in op:
            raise PatchError(index, "invalid operation")
        from_path = op["from"]
    if op_type in ("add", "replace", "test"):
        if "value" not in op:
            raise PatchError(index, "invalid operation")
        value = op["value"]
    
    # Now handle based on op_type
    ...
```

Wait, I need to think about the order of validation. The spec says reasons include `invalid operation` for unknown op or missing path/value/from. Let me check all these before doing anything.

Let me reconsider. For `add`, `remove`, `replace`, `test`: need `path` and `value` (except remove which needs only path). Wait, remove doesn't need value. Let me re-read.

"Each operation is a dict with `op` and `path` (and `value` or `from`)". So:
- `add`: needs `value`.
- `remove`: needs only `path`.
- `replace`: needs `value`.
- `move`: needs `from` (and `path`).
- `copy`: needs `from` (and `path`).
- `test`: needs `value`.

So the missing attribute check:
- `add`: missing `value` -> invalid operation.
- `remove`: no extra attribute needed.
- `replace`: missing `value` -> invalid operation.
- `move`: missing `from` -> invalid operation.
- `copy`: missing `from` -> invalid operation.
- `test`: missing `value` -> invalid operation.

Also missing `op` or missing `path` -> invalid operation. Unknown `op` -> invalid operation.

Let me code this validation.

Now, let me think about `invalid path`. When is a path invalid? When it doesn't start with `/` and isn't empty. So I check this when parsing the path.

Let me now write the full implementation.

```python
import copy as _copy


class PatchError(Exception):
    def __init__(self, index, reason):
        self.index = index
        self.reason = reason
        super().__init__(f"operation {index}: {reason}")


def apply(document, patch):
    result = _copy.deepcopy(document)
    for i, op in enumerate(patch):
        result = _apply_op(result, i, op)
    return result
```

Wait, but `PatchError` currently is

Time is up. Stop thinking and write the final answer now.