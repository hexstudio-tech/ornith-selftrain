Let me analyze the two failures.

**Failure 1: `test_values_are_not_shared_with_the_patch`**

```python
def test_values_are_not_shared_with_the_patch():
    value = {"deep": [1]}
    out = run([{"op": "add", "path": "/v", "value": value}])
    out["v"]["deep"].append(2)
    assert value == {"deep": [1]}
```

The issue is that when we do `add` with a value, we're not deep-copying the value. So the value stored in the document is the same object as the one in the patch. When the test mutates `out["v"]["deep"]`, it also mutates `value`.

In `_op_add`, I pass `value` directly without deep-copying. I need to deep-copy the value when adding.

Wait, but for `move`, I already deep-copy. For `copy`, I deep-copy. But for `add`, I don't. Let me fix `_op_add` to deep-copy the value.

Actually, let me think. The `add` operation should store a copy of the value so that later mutations to the document don't affect the patch's value, and vice versa. So I should deep-copy the value in `_op_add`.

**Failure 2: `test_not_found`**

```python
def test_not_found():
    fails([{"op": "remove", "path": "/nope"}], 0, "not found")
    fails([{"op": "replace", "path": "/a/b/3", "value": 1}], 0, "not found")
    fails([{"op": "add", "path": "/a/b/4", "value": 1}], 0, "not found")
```

The document is `{'a': {'b': [1, 2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}`.

So `a/b` is a list `[1, 2, 3]`. Adding at `/a/b/4` should fail because index 4 is out of range (list has length 3, valid indices for add are 0,1,2,3,-). Wait, index 4 is out of range.

Wait, but my code should catch this. Let me trace through.

`_op_add` with path `/a/b/4`:
- tokens = ['a', 'b', '4']
- path != ""
- `_get_parent_and_key(document, ['a', 'b', '4'], 0)`:
  - parent = document
  - token 'a': parent is dict, 'a' in parent, parent = {'b': [1,2,3], 'c': None}
  - token 'b': parent is dict, 'b' in parent, parent = [1, 2, 3]
  - return parent = [1,2,3], key = '4'
- parent is list
- key = '4', not '-'
- `_parse_list_index('4', 0)` returns 4
- `parent.insert(4, value)` — this inserts at index 4, which is beyond the end but Python allows insert at index == len. So it doesn't raise!

The issue is that for `add` to a list, the index must be within range `[0, len]`. Index 4 with len 3 is out of range. But Python's `list.insert` allows inserting at any index >= len (it just appends).

So I need to check that the index is <= len(parent) for add. Actually for add, valid indices are 0 to len (inclusive), where len means append. Index 4 > len 3, so it should raise "not found".

Let me fix `_op_add`:
```python
if isinstance(parent, list):
    if key == "-":
        parent.append(value)
    else:
        idx = _parse_list_index(key, index)
        if idx > len(parent):
            raise PatchError(index, "not found")
        parent.insert(idx, value)
    return document
```

Wait, but also need to handle negative indices. `_parse_list_index` handles '-' but what about negative numbers? The token '4' is valid. But what about '-1'? That starts with '-', so `_is_valid_index_token` returns False (because '-' is not a digit). Actually wait, '-1' — the first char is '-', which is not in "0123456789", so `_is_valid_index_token` returns False, raising "not found". Good.

But wait, in `_op_add`, I check `if key == "-"` first, then call `_parse_list_index`. For key = '4', `_parse_list_index` returns 4. Then I need to check `idx > len(parent)`.

Actually, let me reconsider. The spec says for add: "in a list, inserts before the index (`len(list)` and `-` append)". So valid indices for add are 0 to len(list). Index 4 with len 3 → 4 > 3 → not found.

Let me add the check `if idx > len(parent): raise PatchError(index, "not found")`.

Now for failure 1, let me fix `_op_add` to deep-copy the value.

Actually, let me reconsider. Should I deep-copy in `_op_add`? The test expects that the value in the patch is not shared with the output. So yes, deep-copy.

But wait, there's a subtlety. If I deep-copy in `_op_add`, then for `move` and `copy` which call `_op_add`, they'd double-copy. That's fine, just slightly wasteful. But actually for move, I deep-copy the value then remove then add. If add deep-copies again, that's fine.

Actually, let me just deep-copy in `_op_add` and remove the deep-copy from move/copy, OR keep them. Let me just deep-copy in `_op_add` to be safe. Actually, let me keep move and copy deep-copying too, it doesn't hurt.

Hmm, but actually there might be an issue. Let me reconsider the move operation. In `_op_move`, I deep-copy the value, then remove it, then add it. If `_op_add` also deep-copies, the value is copied twice. That's fine.

Let me just add deep-copy in `_op_add`.

Let me rewrite `_op_add`:
```python
def _op_add(document, op, index):
    path = op["path"]
    value = copy.deepcopy(op["value"])
    tokens = _parse_path(path, index)
    if path == "":
        return value
    parent, key = _get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        parent[key] = value
        return document
    if isinstance(parent, list):
        if key == "-":
            parent.append(value)
        else:
            idx = _parse_list_index(key, index)
            if idx > len(parent):
                raise PatchError(index, "not found")
            parent.insert(idx, value)
        return document
    raise PatchError(index, "not found")
```

This fixes both issues.

Let me double check the `test_not_found` case again. `/a/b/4` where `a/b = [1,2,3]`. idx = 4, len = 3, 4 > 3 → raise "not found". 

And the other cases:
- `/nope` remove: `_get_parent_and_key` navigates to parent = document, key = 'nope'. document is dict, 'nope' not in document → raise "not found". 
- `/a/b/3` replace: parent = [1,2,3], key = '3', idx = 3, len = 3, 3 >= 3 → raise "not found". 

Now let me also reconsider: for the `add` case with index == len, that's valid (append). For index > len, not found. Good.

Let me also reconsider whether `_parse_list_index` should raise for the add case. In `_op_add`, I call `_parse_list_index(key, index)` which handles '-' and invalid tokens. But I check `key == "-"` before. So for '-', I append. For valid numeric, I check range. Good.

Wait, but there's an ordering issue. In `_op_add`, I check `if key == "-"` first. But what if key is something like '01'? `_parse_list_index` would raise "not found" because of leading zero. Good.

Let me finalize the code.

Actually, let me reconsider the deep-copy in `_op_add`. The test:
```python
value = {"deep": [1]}
out = run([{"op": "add", "path": "/v", "value": value}])
out["v"]["deep"].append(2)
assert value == {"deep": [1]}
```

With deep-copy in `_op_add`, `out["v"]["deep"]` is a different list from `value["deep"]`. So appending to `out["v"]["deep"]` doesn't affect `value`. 

Now let me write the final code.

Let me reconsider one more time about the `move into itself` check. The spec says: "`path` may not be inside `from` (a path is inside another if it starts with it followed by `/`)". So `path.startswith(from_path + "/")`. My code checks this. And "moving to the same path does nothing" — I check `from_path == path`. Good.

But wait, there's a subtle issue. What if `from_path` is "" (whole document)? Then `from_path + "/"` = "/". And path starts with "/" always (or is ""). Hmm, if from is "" and path is "/", then path.startswith("/") is True → move into itself. But moving the whole document to "/" doesn't make sense. Actually this is an edge case. Let me not worry about it for now since the tests don't cover it.

Actually, wait. Let me reconsider. The `move into itself` check happens before checking if from exists. Let me keep the order: check move into itself first, then same path, then navigate. Actually the spec lists "move into itself" as a reason, so it should be checked. Let me keep it.

Hmm, but actually there might be an ordering concern. If from doesn't exist AND path is inside from, which error takes precedence? The spec doesn't say. Let me keep move-into-itself check first since it's a structural check.

Let me finalize.

Actually, let me reconsider the deep copy for move. In `_op_move`, I do `value = copy.deepcopy(value)` then `_op_add` which also deep-copies. That's a double copy but harmless. Let me simplify by removing the deep-copy in move and copy since add now deep-copies. Actually, let me keep it simple and just remove the redundant deep-copy in move/copy since `_op_add` handles it.

Wait, but for copy, the spec says "later changes to one must not affect the other". If I rely on `_op_add`'s deep-copy, that's fine. Let me remove the deep-copy in move and copy.

Actually, let me keep move's deep-copy for clarity but it's redundant. Hmm, let me just remove it to avoid confusion. Actually, let me keep the code clean.

Let me rewrite:

```python
def _op_move(document, op, index):
    from_path = op["from"]
    path = op["path"]
    if path.startswith(from_path + "/"):
        raise PatchError(index, "move into itself")
    if from_path == path:
        return document
    from_tokens = _parse_path(from_path, index)
    value = _navigate(document, from_tokens, index)
    document = _op_remove(document, {"op": "remove", "path": from_path}, index)
    return _op_add(document, {"op": "add", "path": path, "value": value}, index)
```

Since `_op_add` deep-copies, this is fine.

```python
def _op_copy(document, op, index):
    from_path = op["from"]
    path = op["path"]
    from_tokens = _parse_path(from_path, index)
    value = _navigate(document, from_tokens, index)
    return _op_add(document, {"op": "add", "path": path, "value": value}, index)
```

Good.

Now let me write the full final file.