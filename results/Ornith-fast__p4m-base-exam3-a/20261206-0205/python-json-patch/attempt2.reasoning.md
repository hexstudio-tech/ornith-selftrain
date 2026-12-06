Let me analyze the failures.

**Failure 1 & 3: `test_values_are_not_shared_with_the_patch`**

```python
def test_values_are_not_shared_with_the_patch():
    value = {"deep": [1]}
    out = run([{"op": "add", "path": "/v", "value": value}])
    out["v"]["deep"].append(2)
    assert value == {"deep": [1]}
```

The value comes from the `patch` list. When I do `value = op["value"]` and then `parent[key] = value`, I'm storing a reference to the same object that's in the patch. So when the test mutates `out["v"]["deep"]`, it also mutates `value`.

I need to deep-copy the value when adding it. Let me use `copy.deepcopy(value)` in `_do_add`.

**Failure 2: `test_move_and_copy`**

```python
def test_move_and_copy():
    out = run([{"op": "move", "from": "/a/b", "path": "/b"}])
    assert out["b"] == [1, 2, 3] and "b" not in out["a"]
```

The move is failing. Let me trace. The document probably is `{"a": {"b": [1,2,3], "c": None}, ...}`. Move `/a/b` → `/b`.

In `_do_move`:
```python
def _do_move(current, from_tokens, to_tokens, index):
    if _is_inside(from_tokens, to_tokens):
        raise PatchError(index, "move into itself")
    if from_tokens == to_tokens:
        return current
    # remove value at 'from'
    value = _do_remove(current, from_tokens, index)
    # add it at 'to'
    return _do_add(current, to_tokens, value, index)
```

Wait, the issue: after removing `/a/b`, I add `/b`. But `_do_add` with `to_tokens = ['b']` — parent is `current` which is the top-level dict. That should work...

Wait, but the error says `AssertionError: assert ({'a': {'c': N...2, '': 3, ...} == [1, 2, 3]`. So `out["b"]` is a dict `{'a': {'c': None...}, ...}`? That's weird. It seems like the move didn't happen correctly.

Hmm wait, actually the issue might be the order. Let me think. Actually wait — the problem is that I'm mutating `current` in place during `_do_remove`, and then `_do_add` operates on the same (mutated) `current`. That should be fine.

Wait, let me re-read. The `run` function probably does `apply(document, patch)`. Let me think about what the document is.

Actually, let me reconsider. The failure shows `out` is a dict. And `out["b"]` returns something that equals `{'a': {'c': None...}, 'x/y': 1, 'm~n': 2, '': 3, ...}`. Wait, that's the whole document, not `out["b"]`.

Hmm, actually the assertion is `out["b"] == [1, 2, 3]`. The diff shows `({'a': {'c': N...2, '': 3, ...}` which is `out["b"]`. So `out["b"]` is `{'a': {'c': None, ...}, ...}`. 

That's bizarre. How did `out["b"]` become the whole document?

Oh wait. I bet the issue is `_is_inside`. Let me check. `from_tokens = ['a', 'b']`, `to_tokens = ['b']`. `_is_inside(['a','b'], ['b'])`: `len(['a','b'])=2 > len(['b'])=1`, so returns False. Good.

Then `_do_remove(current, ['a','b'], index)`. This removes `current['a']['b']`. Returns `current` (the same dict, mutated).

Then `_do_add(current, ['b'], value, index)`. `tokens = ['b']`, not empty. `parent, key = _parent_of(['b'], current, index)`. `_parent_of` iterates over `tokens[:-1]` which is `[]`, so `parent = current`, `key = 'b'`. `parent` is a dict, so `parent['b'] = value`. 

So `current['b'] = [1,2,3]`. That should work...

Wait, unless the document already has `b` somewhere and... no.

Hmm, let me reconsider. Maybe the test failure is happening BEFORE my move code even runs because of an earlier issue. Actually no, the assertion is specifically about the move result.

Wait, actually maybe the problem is that `run` returns `out` and the test is checking `out["b"]`. Let me reconsider what `out` looks like.

Actually, wait. Let me reconsider the `_do_remove` for move. When we remove `/a/b`, we get `value = [1,2,3]` and `current` becomes `{'a': {'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}`. Then we add `/b`. So `out` should be `{'a': {'c': None}, 'b': [1,2,3], 'x/y': 1, 'm~n': 2, '': 3, ...}`.

But the error shows `out["b"] == {'a': {'c': None...}}`. That means `out["b"]` is the dict `{'a': {'c': None, ...}}`. 

OH. I see. Maybe the document is such that there's already a `b` key? No...

Actually, wait. Let me reconsider. Maybe the issue is that the move's `_do_remove` is being called and it's removing the wrong thing, OR the `_do_add` is inserting at the wrong place.

Hmm, actually, let me reconsider the whole thing. The error output for `test_move_and_copy` shows:
```
AssertionError: assert ({'a': {'c': N...2, '': 3, ...} == [1, 2, 3]
```

So `out["b"]` is `{'a': {'c': None...}, 'x/y': 1, 'm~n': 2, '': 3, ...}`. This looks like the ENTIRE document minus the `b` key that was moved... no wait.

Actually, this looks like `out["a"]` maybe? No, `out["a"]` would be `{'c': None}`.

Hmm, `{'a': {'c': None...}, 'x/y': 1, 'm~n': 2, '': 3}` — this has keys `a`, `x/y`, `m~n`, ``, and more. This is the top-level document structure!

So `out["b"]` is returning the whole document? That can't be right unless... 

OH WAIT. I think I understand now. Maybe the issue is that the patch has MULTIPLE operations, and `run` is applying them. Let me look at the test again:

```python
def test_move_and_copy():
    out = run([{"op": "move", "from": "/a/b", "path": "/b"}])
    assert out["b"] == [1, 2, 3] and "b" not in out["a"]
```

Only one operation. So `run` applies one move.

Hmm, but the result shows `out["b"]` is the whole doc. That's really strange.

Wait, unless `run` is defined differently. Let me think about what `run` might be. It's probably:
```python
def run(patch):
    document = {...}
    return apply(document, patch)
```

Let me think about the document. From the error `current = {'a': {'c': N...2, '': 3, ...}`, the document has keys `a`, `x/y`, `m~n`, ``, and probably more.

Actually, let me reconsider. Maybe the document is:
```python
{
    "a": {"b": [1, 2, 3], "c": None},
    "x/y": 1,
    "m~n": 2,
    "": 3,
    ...
}
```

After move `/a/b` → `/b`:
```python
{
    "a": {"c": None},
    "b": [1, 2, 3],
    "x/y": 1,
    "m~n": 2,
    "": 3,
    ...
}
```

So `out["b"]` should be `[1, 2, 3]`. But the error says it's `{'a': {'c': None...}, ...}`.

Wait, unless the move is failing and raising an error, and `run` catches it? No, the test would fail with an exception, not an assertion error.

Let me re-read the error more carefully:

```
_____________________________ test_move_and_copy _______________________________

    def test_move_and_copy():
        out = run([{"op": "move", "from": "/a/b", "path": "/b"}])
>       assert out["b"] == [1, 2, 3] and "b" not in out["a"]
E       AssertionError: assert ({'a': {'c': N...2, '': 3, ...} == [1, 2, 3]
```

So `out["b"]` is `{'a': {'c': None...}, 'x/y': 1, 'm~n': 2, '': 3, ...}`.

Hmm, this is the whole document. So `out["b"]` is returning the whole document. That means `out` is such that `out["b"]` is the whole document.

Wait, could `out` itself be `[1, 2, 3]`? No, then `out["b"]` would fail.

Actually, wait. What if the move operation is moving `/a/b` to `/b`, but the issue is that my code is doing something wrong that results in `out["b"]` being the whole document?

Let me trace VERY carefully.

Document: `{'a': {'b': [1, 2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}`

Operation: `{"op": "move", "from": "/a/b", "path": "/b"}`

In `apply`:
- `index = 0`
- `op_type = "move"`
- `"path" in op` → True
- `path = "/b"`
- `tokens = _parse_path("/b", 0) = ['b']`
- `op_type in ("move", "copy")` → True, so `"from" in op` → True, `from_tokens = _parse_path("/a/b", 0) = ['a', 'b']`
- `op_type == "move"` → `current = _do_move(current, ['a', 'b'], ['b'], 0)`

In `_do_move`:
- `_is_inside(['a', 'b'], ['b'])`: `len(['a','b'])=2 > len(['b'])=1` → False
- `from_tokens == to_tokens`? `['a','b'] == ['b']`? No
- `value = _do_remove(current, ['a', 'b'], 0)`:
  - `tokens = ['a', 'b']`, not empty
  - `parent, key = _parent_of(['a', 'b'], current, 0)`:
    - `parent = current`
    - iterate over `tokens[:-1] = ['a']`: `parent = _get_item(current, 'a', 0) = {'b': [1,2,3], 'c': None}`
    - return `({'b': [1,2,3], 'c': None}, 'b')`
  - `parent` is dict, `key = 'b'` in parent → delete `parent['b']`
  - `parent` is now `{'c': None}`
  - return `current` which is `{'a': {'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}`
- `value = {'b': [1,2,3], 'c': None}` (the removed value)
- `return _do_add(current, ['b'], value, 0)`:
  - `tokens = ['b']`, not empty
  - `parent, key = _parent_of(['b'], current, 0)`:
    - `parent = current`
    - `tokens[:-1] = []`, no iteration
    - return `(current, 'b')`
  - `parent` is dict → `parent['b'] = value`
  - `current['b'] = {'b': [1,2,3], 'c': None}`
  - return `current` = `{'a': {'c': None}, 'b': {'b': [1,2,3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}`

Wait, that's wrong! The value being added is `{'b': [1,2,3], 'c': None}`, not `[1,2,3]`!

The bug is in `_do_remove`. It returns `current` (the whole document) instead of the removed value!

Let me look at `_do_remove`:
```python
def _do_remove(current, tokens, index):
    if not tokens:
        return None
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        del parent[key]
    ...
    return current
```

Yes! It returns `current` instead of the removed value. For `remove`, that's fine (we discard the return). But for `move`, we need the removed value.

So I need to return the removed value from `_do_remove`, not `current`.

Let me fix `_do_remove` to return the removed value.

```python
def _do_remove(current, tokens, index):
    if not tokens:
        return None
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        value = parent[key]
        del parent[key]
        return value
    elif isinstance(parent, list):
        idx = _parse_index(key, allow_dash=False, index=index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        value = parent[idx]
        del parent[idx]
        return value
    else:
        raise PatchError(index, "not found")
```

This fixes the move issue.

**Failure: `test_add` and `test_not_found` — `TypeError: 'str' object cannot be interpreted as an integer`**

This is in `_do_add`:
```python
elif isinstance(parent, list):
    if key is None:
        key = len(parent)
    parent.insert(key, value)
```

The error is `parent.insert(key, value)` where `key` is a str. This means `key` is not None and not converted to int. 

Wait, `_parent_of` returns `key` which comes from `_parse_index` in `_get_item`? No! `_parent_of` uses `_get_item` for the parent traversal, but `key` is `tokens[-1]`, which is the raw string token!

Let me look:
```python
def _parent_of(tokens, container, index):
    if not tokens:
        return None, None
    parent = container
    for tok in tokens[:-1]:
        parent = _get_item(parent, tok, index)
    return parent, tokens[-1]
```

Yes! `key = tokens[-1]` which is the raw string. For a list, this needs to be parsed as an index.

In `_do_add`, I handle `key is None` for the `-` case (append), but I don't handle the case where `key` is a string index like `'4'`.

So for `add` to a list, I need to parse the index. Let me fix `_do_add`:

```python
def _do_add(current, tokens, value, index):
    if not tokens:
        return value
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        parent[key] = value
    elif isinstance(parent, list):
        if key is None:
            key = len(parent)
        else:
            idx = _parse_index(key, allow_dash=False, index=index)
            parent.insert(idx, value)
    else:
        raise PatchError(index, "not found")
    return current
```

Wait, but `key` could be `None` (for `-`) or a string. Let me handle it. Actually `_parse_index` returns `None` for `-` and raises for invalid. Let me restructure:

```python
def _do_add(current, tokens, value, index):
    if not tokens:
        return value
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        parent[key] = value
    elif isinstance(parent, list):
        idx = _parse_index(key, allow_dash=True, index=index)
        if idx is None:
            idx = len(parent)
        parent.insert(idx, value)
    else:
        raise PatchError(index, "not found")
    return current
```

Here `allow_dash=True` because `-` is allowed for add (append). `_parse_index` returns `None` for `-`, then we use `len(parent)`.

For `test_not_found`: `add` to `/a/b/4` where `a/b = [1,2,3]`. `key = '4'`, `_parse_index('4', allow_dash=True)` = 4. `parent.insert(4, 1)` — but `4 >= len([1,2,3])=3`, so insert would just append at the end! That's the bug. For `add`, an index out of range should raise `not found`.

Wait, let me check the RFC. For `add` to a list, the index must be within range or `-` (or `len`). An index beyond `len` is an error.

Actually, RFC 6902: "The specified index MUST NOT be greater than the number of elements in the array." So index `4` for a 3-element list is an error.

So in `_do_add`, for a list, after parsing the index, I need to check `if idx > len(parent): raise not found`.

Let me fix:
```python
def _do_add(current, tokens, value, index):
    if not tokens:
        return value
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        parent[key] = value
    elif isinstance(parent, list):
        idx = _parse_index(key, allow_dash=True, index=index)
        if idx is None:
            idx = len(parent)
        if idx > len(parent):
            raise PatchError(index, "not found")
        parent.insert(idx, value)
    else:
        raise PatchError(index, "not found")
    return current
```

For `idx == len(parent)`, that's valid (append). For `idx > len(parent)`, error. Good.

Now, the test `test_not_found` checks:
```python
fails([{"op": "add", "path": "/a/b/4", "value": 1}], 0, "not found")
```
where `a/b = [1, 2, 3]`. `idx = 4 > 3` → `not found`. 

Now let me also verify `test_add` works. Let me think about what `test_add` checks. Probably adding to various structures. The `TypeError` was because `key` was a str. Now fixed.

**Failure: `test_values_are_not_shared_with_the_patch`**

```python
def test_values_are_not_shared_with_the_patch():
    value = {"deep": [1]}
    out = run([{"op": "add", "path": "/v", "value": value}])
    out["v"]["deep"].append(2)
    assert value == {"deep": [1]}
```

The value added from the patch must be deep-copied so the original patch value isn't affected. I need to deep-copy `value` in `_do_add`.

```python
def _do_add(current, tokens, value, index):
    if not tokens:
        return copy.deepcopy(value)
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        parent[copy.deepcopy(value)] ... 
```

Hmm wait, I need to be careful. When adding, I should deep-copy the value so that mutations to the result don't affect the patch's value. Let me deep-copy at the point of insertion.

Actually, the cleanest is to deep-copy the value once at the start of `_do_add`:

```python
def _do_add(current, tokens, value, index):
    value = copy.deepcopy(value)
    if not tokens:
        return value
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        parent[key] = value
    elif isinstance(parent, list):
        idx = _parse_index(key, allow_dash=True, index=index)
        if idx is None:
            idx = len(parent)
        if idx > len(parent):
            raise PatchError(index, "not found")
        parent.insert(idx, value)
    else:
        raise PatchError(index, "not found")
    return current
```

This handles the whole-document replace case too (returns the deep copy).

Now, wait — for `replace`, should the value also be deep-copied? The test only checks `add`, but to be safe and consistent, `replace` should probably also deep-copy. Let me check the test file references... The task says "later changes to one must not affect the other" specifically for copy. But for the patch sharing test, it's about `add`. 

Actually, to be safe, let me deep-copy for `replace` too, since it's setting a value from the patch. Hmm, but actually the RFC doesn't strictly require this. Let me think about whether it could cause test failures.

Actually, the safest interpretation: the patch's `value` is the source. When we add/replace, we take ownership of a copy. Let me deep-copy in both `_do_add` and `_do_replace`.

Wait, but for `_do_replace`, the value replaces an existing value. If I deep-copy, then the old value stays and the new is a copy of the patch value. That's fine.

Let me also consider `test` — for test, we don't modify anything, so no need to copy.

Let me now also double check `_do_replace` for the index parsing. Currently:
```python
def _do_replace(current, tokens, value, index):
    if not tokens:
        return value
    parent, key = _parent_of(tokens, current, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        parent[key] = value
    elif isinstance(parent, list):
        idx = _parse_index(key, allow_dash=False, index=index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        parent[idx] = value
    else:
        raise PatchError(index, "not found")
    return current
```

This is fine, but `key` is a raw string. `_parse_index` handles it. Good.

Let me add deep copy to `_do_replace` too.

Now let me reconsider the `test` operation and `_do_test`. It uses `_get_item` for traversal which parses indices correctly. Good.

Let me also reconsider `_do_copy` and `_do_move`. For move, I now return the removed value correctly. For copy, I deep-copy the value. Good.

Wait, in `_do_move`, after fixing `_do_remove` to return the value, the move works. But I should also make sure the value isn't shared with the document being moved from... Actually, since we're removing it from the document and adding it elsewhere, it's fine. The document itself is a deepcopy, so no external sharing.

But wait — there's a subtle issue. In `_do_move`, I do:
```python
value = _do_remove(current, from_tokens, index)
return _do_add(current, to_tokens, value, index)
```

`_do_remove` returns the value (a reference into `current`'s structure). Then `_do_add` deep-copies it. So the value is properly separated. Good.

Actually, since `_do_add` deep-copies, and the value came from `current` (which is already a deepcopy of the original document), this is fine.

Now let me reconsider: does `_do_add` deep-copy break the move test? Let me trace `test_move_and_copy` again with all fixes.

Document: `{'a': {'b': [1, 2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}`

Move `/a/b` → `/b`:
- `_do_remove(current, ['a', 'b'], 0)`:
  - parent = `{'b': [1,2,3], 'c': None}`, key = `'b'`
  - `value = parent['b'] = [1,2,3]`, del `parent['b']`
  - parent now `{'c': None}`
  - return `[1,2,3]`
- `_do_add(current, ['b'], [1,2,3], 0)`:
  - value = deepcopy([1,2,3]) = [1,2,3]
  - parent = current, key = 'b'
  - dict → `current['b'] = [1,2,3]`
  - return current = `{'a': {'c': None}, 'b': [1,2,3], 'x/y': 1, 'm~n': 2, '': 3, ...}`

`out["b"] = [1,2,3]` ✓, `"b" not in out["a"]` ✓

Now `test_bad_operations_and_paths`:
```python
assert run([{"op": "move", "from": "/a/b", "path": "/a/bb"}])["a"]["bb"] == [1, 2, 3]
```
Move `/a/b` → `/a/bb`:
- `_is_inside(['a','b'], ['a','b','bb'])`: `len(['a','b'])=2 <= len(['a','b','bb'])=3`. `['a','b'] == ['a','b','bb'][:2] = ['a','b']` → True. So `move into itself`. 

Wait, that's a problem! Moving `/a/b` to `/a/bb` — is `/a/bb` inside `/a/b`? 

`/a/bb` is inside `/a/b` if `/a/bb` starts with `/a/b` followed by `/`. `/a/bb` = `/a/b` + `b`? No, it's `/a/b` + `b` without a `/`. Hmm.

The task says: "a path is inside another if it starts with it followed by `/`". So path P is inside path Q if P starts with Q + `/`.

For `from = /a/b`, `to = /a/bb`: is `/a/bb` inside `/a/b`? Does `/a/bb` start with `/a/b/`? `/a/bb`.startswith(`/a/b/`)? No, because after `/a/b` comes `b`, not `/`. So `/a/bb` is NOT inside `/a/b`. Good, so it should NOT be `move into itself`.

But my `_is_inside` uses token comparison, not string comparison. Let me check.

`_is_inside(['a','b'], ['a','b','bb'])`:
- `len(['a','b'])=2 > len(['a','b','bb'])=3`? No.
- `['a','b'] == ['a','b','bb'][:2]`? `['a','b'] == ['a','b']`? Yes → returns True.

So my token-based check says `/a/bb` is inside `/a/b`, which is WRONG.

The issue is that token-based prefix matching is too loose. `/a/bb` has tokens `['a','b','bb']` and `/a/b` has tokens `['a','b']`. As tokens, `['a','b']` IS a prefix of `['a','b','bb']`. But semantically, `/a/bb` is NOT inside `/a/b` because `bb` is a sibling of `b`, not a child.

Hmm, so the token-based approach is actually correct for the RFC semantics! Let me reconsider.

Wait. In JSON Pointer semantics, `/a/b` points to the value at path a→b. `/a/bb` points to a→bb. These are siblings (children of `a`). `/a/b/c` would be inside `/a/b`.

With tokens: `/a/b` = `['a','b']`, `/a/b/c` = `['a','b','c']`. Here `['a','b']` is a prefix of `['a','b','c']`, so `/a/b/c` is inside `/a/b`. Correct.

`/a/bb` = `['a','b','bb']`. Is `['a','b']` a prefix of `['a','b','bb']`? As lists, `['a','b']` is a prefix of `['a','b','bb']` (the first two elements match). But semantically, `/a/bb` is NOT inside `/a/b`.

So the token-based prefix check is WRONG here. The problem is that token `b` vs `bb` — the token `b` is a prefix string of `bb`, but as list elements they're different.

Wait no. Let me re-examine. `['a','b']` as a prefix of `['a','b','bb']`: element 0: `'a'=='a'`, element 1: `'b'=='b'`. So the first 2 elements match. So `['a','b']` IS a prefix of `['a','b','bb']` as a list.

But semantically, `/a/bb` is NOT inside `/a/b`. So the list-prefix check gives the wrong answer.

Hmm, so why? Because `/a/bb` should be parsed as tokens `['a', 'bb']`, not `['a', 'b', 'bb']`!

Wait, let me re-parse `/a/bb`. Split by `/`: `['', 'a', 'bb']`. Tokens: `['a', 'bb']`. So `/a/bb` = `['a', 'bb']`, NOT `['a', 'b', 'bb']`.

I made an error in my trace. Let me redo.

`to = /a/bb` → `tokens = ['a', 'bb']`.
`from = /a/b` → `tokens = ['a', 'b']`.

`_is_inside(['a','b'], ['a','bb'])`:
- `len(['a','b'])=2 > len(['a','bb'])=2`? No.
- `['a','b'] == ['a','bb'][:2]`? `['a','b'] == ['a','bb']`? No → returns False.

So `_is_inside` returns False. Good, so it's NOT move into itself. My earlier trace was wrong because I mis-parsed `/a/bb` as `['a','b','bb']`.

OK so `_is_inside` is actually correct. Phew.

Let me re-examine the `test_move_and_copy` failure. It was failing because `_do_remove` returned `current` instead of the value. That's the real bug. Now fixed.

And `test_bad_operations_and_paths` line:
```python
assert run([{"op": "move", "from": "/a/b", "path": "/a/bb"}])["a"]["bb"] == [1, 2, 3]
```
Move `/a/b` → `/a/bb`:
- `_is_inside(['a','b'], ['a','bb'])` = False
- not equal
- `_do_remove(current, ['a','b'], 0)`: value = [1,2,3], current['a'] = {'c': None}
- `_do_add(current, ['a','bb'], [1,2,3], 0)`:
  - parent = current, key = 'a' (dict) → wait, `_parent_of(['a','bb'], current, 0)`:
    - parent = current
    - iterate `tokens[:-1] = ['a']`: parent = `_get_item(current, 'a', 0)` = `{'c': None}`
    - return `({'c': None}, 'bb')`
  - dict → `parent['bb'] = [1,2,3]`
  - current['a'] = {'c': None, 'bb': [1,2,3]}
- `out['a']['bb'] = [1,2,3]` ✓

Now let me reconsider the `test_not_found` for add with out-of-range index. Let me make sure my `_do_add` fix handles it.

`add` to `/a/b/4` where `a/b = [1,2,3]`:
- `_parent_of(['a','b','4'], current, 0)`:
  - parent = current
  - iterate `['a','b']`: parent = `_get_item(current, 'a', 0)` = `{'b': [1,2,3], 'c': None}`; parent = `_get_item(..., 'b', 0)` = `[1,2,3]`
  - return `([1,2,3], '4')`
- `parent` is list:
  - `idx = _parse_index('4', allow_dash=True, 0)` = 4
  - `4 > len([1,2,3])=3`? Yes → raise `not found` ✓

Now let me also verify the `-` append case works. E.g., `add` to `/a/b/-` where `a/b = [1,2,3]`:
- key = '-'
- `_parse_index('-', allow_dash=True)` = None
- `idx = len([1,2,3]) = 3`
- `3 > 3`? No
- `parent.insert(3, value)` → appends ✓

Now let me reconsider whether I need `allow_dash` handling in other functions. For `remove`, `replace`, `test`, `-` is NOT allowed. `_parse_index(key, allow_dash=False)` will raise `not found` for `-`. Good.

Now, let me also think about the whole-document `add` (path `""`). `_do_add(current, [], value, index)`: returns `deepcopy(value)`. Good. And this replaces the whole document.

Now let me reconsider `_do_replace` for whole document: `if not tokens: return deepcopy(value)`. Good.

Now, one concern: the task says for `test`, "the value at `path` must be equal to `value`". For whole-document test (path `""`), I handle it. Good.

Let me also reconsider `move` when `from` and `to` are the same — "moving to the same path does nothing". My code: `if from_tokens == to_tokens: return current`. Good.

Now let me reconsider the `move into itself` check more carefully. The task: "path may not be inside `from` (a path is inside another if it starts with it followed by `/`)".

So `to` is inside `from` if `to` starts with `from` + `/`. In token terms, `from_tokens` is a proper prefix of `to_tokens` (i.e., `len(from) < len(to)` and `from` matches the first `len(from)` elements of `to`).

Wait, but the task says "starts with it followed by `/`". Does this include the case where `to == from`? "inside from" — if `to == from`, then `to` doesn't start with `from + /`, so it's not "inside". And the task separately says "moving to the same path does nothing". So `to == from` is handled by the "does nothing" rule, not "move into itself".

My `_is_inside`:
```python
def _is_inside(path_tokens, candidate_tokens):
    if len(path_tokens) > len(candidate_tokens):
        return False
    return path_tokens == candidate_tokens[:len(path_tokens)]
```

For `path = from`, `candidate = to`:
- If `len(from) > len(to)`: False.
- Else: `from == to[:len(from)]`.

This returns True when `from` is a prefix of `to` (including `from == to`). But I handle `from == to` separately (does nothing). So `_is_inside` returning True for `from == to` is fine because we check equality first.

But wait, is there a case where `from` is a prefix of `to` at the token level but NOT "inside" per the string definition? 

Consider `from = /a/b`, `to = /a/bb`. Tokens: `['a','b']` and `['a','bb']`. `_is_inside(['a','b'], ['a','bb'])`: `len 2 > 2`? No. `['a','b'] == ['a','bb'][:2] = ['a','bb']`? No. → False. Correct.

Consider `from = /a`, `to = /ab`. Tokens: `['a']` and `['ab']`. `_is_inside(['a'], ['ab'])`: `['a'] == ['ab'][:1] = ['ab']`? No → False. Correct.

Consider `from = /a/b`, `to = /a/b/c`. Tokens: `['a','b']` and `['a','b','c']`. `_is_inside`: `['a','b'] == ['a','b','c'][:2] = ['a','b']`? Yes → True. Correct (inside).

So the token-based check is actually correct because token boundaries are respected (each token is compared as a whole string). The earlier confusion was my mis-parsing. Good.

Hmm wait, but there's a subtle case. What about `from = /a/1`, `to = /a/10`? Tokens: `['a','1']` and `['a','10']`. `_is_inside(['a','1'], ['a','10'])`: `['a','1'] == ['a','10'][:1] = ['a']`? No (different lengths... wait `[:1]` gives `['a']`, and `['a','1'] != ['a']`). → False. Correct, `/a/10` is not inside `/a/1`.

Great, token-based works because tokens are compared as complete units.

Now, let me reconsider the string-based definition once more. "a path is inside another if it starts with it followed by `/`". This is a STRING operation. Let me verify token-based matches string

Time is up. Stop thinking and write the final answer now.