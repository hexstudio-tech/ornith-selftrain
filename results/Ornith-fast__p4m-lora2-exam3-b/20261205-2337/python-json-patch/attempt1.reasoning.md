Let me analyze this task carefully.

I need to implement `apply(document, patch)` in `json_patch.py` that applies a list of JSON Patch operations to a JSON-like value.

Key requirements:
1. The input document must not be changed (immutability).
2. Operations applied in order.
3. Any problem raises `PatchError` with `index` and `reason` attributes.
4. `str(error)` is `operation INDEX: REASON`.

Let me think about the operations:

### Paths (JSON Pointer)
- `""` is the whole document
- Otherwise `/` followed by tokens separated by `/`
- `~1` means `/`, `~0` means `~` (in this order: `~01` is `~1`)
- In a dict, a token is a key
- In a list, it's an index in decimal without leading zeros (`0` is fine), or `-` meaning "after the last element" (only allowed where operation adds something)
- A path that does not start with `/` (and is not empty) is invalid

### Operations
- `add`: in a dict, sets the key (replacing existing); in a list, inserts before index (`len(list)` and `-` append); with path `""`, replaces whole document
- `remove`: target must exist
- `replace`: target must exist; value becomes `value`
- `move`: removes value at `from` and adds at `path`; `path` may not be inside `from`; moving to same path does nothing
- `copy`: adds a copy of value at `from` at `path`; later changes must not affect each other (deep copy)
- `test`: value at `path` must equal `value` (with `==`, but `True` != `1`, `False` != `0`, same inside lists/dicts)

### Reasons
- `invalid operation`: unknown `op`, or missing `path`, `value`, or `from`
- `invalid path`
- `not found`: target or parent doesn't exist, index out of range or not written as described, parent not a list or dict
- `test failed`
- `move into itself`

`str(error)` is `operation INDEX: REASON`.

Let me think about the details.

First, let me handle the path parsing.

A path is a string. If it's `""`, it's the whole document. Otherwise it must start with `/`. If not, it's `invalid path`.

Let me write a function to parse a path into tokens.

```python
def parse_path(path):
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError with reason "invalid path"
    # Split by /
    parts = path.split("/")
    # First part is empty (before first /)
    tokens = parts[1:]
    # Decode ~1 -> /, ~0 -> ~
    decoded = []
    for t in tokens:
        t = t.replace("~1", "/").replace("~0", "~")
        decoded.append(t)
    return decoded
```

Wait, the order matters: `~01` is `~1`. So we replace `~1` first with `/`, then `~0` with `~`. Let me check: if we have `~01`, replacing `~1` first gives `~` + `1` = `~1`? No wait.

`~01`: 
- Replace `~1` with `/`: `~01` -> the substring `~1` is at position 1-2, so `~01` becomes `~` + `/` = `~/`. 

Hmm, that's wrong. Let me reconsider.

`~01` should be `~1`. Let me re-read: "`~1` means `/` and `~0` means `~` (in this order: `~01` is `~1`)".

So the decoding order: first replace `~1` with `/`, then replace `~0` with `~`.

For `~01`:
- Replace `~1` with `/`: We look for `~1` in `~01`. The characters are `~`, `0`, `1`. Is there a `~1` substring? `~0` then `1`... `~1` would need `~` immediately followed by `1`. Here `~` is followed by `0`, so no `~1` substring. So `~01` stays `~01`.
- Replace `~0` with `~`: `~01` has `~0` at position 0-1, so it becomes `~` + `1` = `~1`. 

So the result is `~1`. Correct.

Let me double check with `~1`:
- Replace `~1` with `/`: `~1` -> `/`.
- Replace `~0` with `~`: `/` stays `/`.
Result: `/`. Correct.

And `~0`:
- Replace `~1` with `/`: `~0` -> `~0` (no `~1`).
- Replace `~0` with `~`: `~0` -> `~`.
Result: `~`. Correct.

Good, so the order is: replace `~1` first, then `~0`.

Now, let me think about the operations.

I'll implement helper functions:
- `get(document, tokens)`: navigate to the parent of the target and return the parent and the last token. Or navigate to the target itself.

Actually, let me think about the structure. For each operation, I need to:
1. Parse the path.
2. Navigate to the parent container.
3. Perform the operation.

Let me think about each operation.

#### add
- Path `""`: replace whole document. Return `value`.
- In a dict: set the key. The parent is a dict, the token is the key. Replace existing or add new.
- In a list: insert before index. Token is an index (decimal, no leading zeros) or `-`. 
  - `-` means append (insert at end).
  - `len(list)` means append.
  - Otherwise insert before that index.

#### remove
- Target must exist.
- In a dict: delete the key.
- In a list: remove the element at index.

#### replace
- Target must exist.
- Value becomes `value`.
- This is like `add` but target must exist.

#### move
- Remove value at `from`, add at `path`.
- `path` may not be inside `from`.
- Moving to same path does nothing.

#### copy
- Add a copy of value at `from` at `path`.
- Deep copy.

#### test
- Value at `path` must equal `value`.

Let me think about the "not written as described" for indices. An index like `01` (leading zero) is invalid. `-` is only allowed where the operation adds something (add, copy, move... wait, move adds at path). Actually `-` for add. Let me think.

For `add` and `copy` (which add), `-` is allowed. For `remove`, `replace`, `test`, `-` is not allowed (it's not adding).

Hmm, wait. Let me re-read: "`-` meaning 'after the last element' (only allowed where the operation adds something)".

So `-` is only valid for `add` and `copy`. For `remove`, `replace`, `test`, using `-` would be... `not found`? Let me think. Actually the spec says `-` is "only allowed where the operation adds something". So for other operations, `-` would be invalid. What error? Probably `not found` since the index doesn't exist.

Let me think about index validation. For a list index token:
- Must be a decimal number without leading zeros, or `-`.
- `0` is fine.
- `01` is not fine (leading zero).
- Negative numbers? No, just `-` for append.
- Non-numeric? Invalid.

Let me write a function to parse a list index.

```python
def parse_list_index(token):
    # Returns (index, is_dash)
    if token == "-":
        return None, True  # dash
    # Must be decimal without leading zeros
    if not token.isdigit():
        raise PatchError reason "not found"  # or invalid path?
    # Check leading zeros
    if len(token) > 1 and token[0] == "0":
        raise PatchError reason "not found"
    return int(token), False
```

Hmm wait, but is a bad index an `invalid path` or `not found`? Let me re-read.

"`not found` (the target or its parent does not exist, an index is out of range or not written as described above, or the parent is not a list or a dict)"

So "an index is out of range or not written as described above" -> `not found`. So a bad index format is `not found`.

OK so for list index parsing, if it's not written as described, it's `not found`.

Now let me think about the overall structure.

Let me think about how to navigate. I'll write a function that navigates to the parent container and returns (parent, key) where key is the last token.

Actually, let me think about it differently. Let me write a `resolve` function that, given a document and tokens, returns the parent object and the final key.

```python
def resolve_parent(document, tokens):
    # Navigate to the parent of the last token
    parent = document
    for token in tokens[:-1]:
        parent = navigate(parent, token)
    return parent, tokens[-1]
```

Where `navigate` goes one level.

Hmm, let me think about this more carefully. Let me define:

```python
def navigate_to_parent(document, tokens):
    """Navigate to the parent container of the target. Returns (parent, key)."""
    parent = document
    for token in tokens[:-1]:
        if isinstance(parent, dict):
            if token not in parent:
                raise PatchError(index, "not found")
            parent = parent[token]
        elif isinstance(parent, list):
            idx = parse_list_index(token)  # must be a valid index, not dash
            if idx < 0 or idx >= len(parent):
                raise PatchError(index, "not found")
            parent = parent[idx]
        else:
            raise PatchError(index, "not found")
    return parent, tokens[-1]
```

Wait, but I need to be careful about the index. For navigating through parents, the token must be a valid index (not dash). If it's dash, that's `not found` (since dash is only for adding).

Let me reconsider. Actually, let me handle the whole thing more carefully.

Let me think about the operations one more time.

For `add`:
- `path == ""`: return `value`.
- Otherwise, navigate to parent. Parent must be dict or list.
  - If dict: set `parent[key] = value`.
  - If list: parse index. If dash, append. Else insert at index.

For `remove`:
- Navigate to parent. Parent must be dict or list.
  - If dict: if key not in parent, `not found`. Else delete.
  - If list: parse index (must be valid, not dash). If out of range, `not found`. Else remove.

For `replace`:
- Navigate to parent. Parent must be dict or list.
  - If dict: if key not in parent, `not found`. Else set.
  - If list: parse index. If out of range, `not found`. Else set.

For `move`:
- Remove at `from`, add at `path`.
- Check `path` not inside `from`.
- If same path, do nothing.
- Actually, let me think. `move` = remove from `from` then add at `path`. But we need to be careful about the order and the "into itself" check.

For `copy`:
- Get value at `from`, deep copy, add at `path`.

For `test`:
- Get value at `path`, compare with `value`.

Let me think about the "into itself" check for move.

"`path` may not be inside `from` (a path is inside another if it starts with it followed by `/`)".

So `path` is inside `from` if `path` starts with `from + "/"`. Wait, let me re-read: "a path is inside another if it starts with it followed by `/`". So `path` is inside `from` if `path` starts with `from` followed by `/`. So `path.startswith(from + "/")`.

Hmm, but this is on the raw path strings or the parsed tokens? Let me think. The paths are strings. Let me use the raw strings.

Actually, let me think. If `from` is `/a/b` and `path` is `/a/b/c`, then `path` starts with `/a/b/`, so `path` is inside `from`. Correct.

But wait, what about `/a/bc` vs `/a/b`? `/a/bc` starts with `/a/b` but not `/a/b/`. So it's not inside. Correct.

So the check is: `path.startswith(from_path + "/")`.

But we need to be careful. The paths here are the raw path strings from the operation. Let me use those.

Actually, let me reconsider. The `from` and `path` are the raw strings. Let me check `path.startswith(from + "/")`.

Hmm, but there's a subtlety. What if `from` is `""` (whole document)? Then `from + "/"` is `/`, and any path starting with `/` would be "inside". But `path == ""` wouldn't start with `/`. Actually, moving to `""` from somewhere... Let me not overthink. Let me handle the general case.

Let me think about `move` more carefully.

```python
def do_move(document, from_path, path, index):
    # Check move into itself
    if path.startswith(from_path + "/"):
        raise PatchError(index, "move into itself")
    # If same path, do nothing
    if from_path == path:
        return document
    # Get value at from
    value = get(document, from_path)  # deep copy? 
    # Remove from from
    new_doc = remove_at(document, from_path)
    # Add at path
    new_doc = add_at(new_doc, path, value)
    return new_doc
```

Wait, but for `move`, we remove from `from` and add at `path`. The value moved should be the actual value (moved, not copied). But since we're building a new document (immutable), we just need to make sure the value isn't shared in a way that causes issues. Actually, since we return a new document, and the original isn't modified, moving the value (by reference) is fine as long as we don't modify it later. But to be safe, maybe we should deep copy? Hmm.

Actually, let me think. The requirement is "The input document must not be changed". So as long as we don't mutate the input, we're fine. When we move a value, we extract it from the original structure and place it in the new structure. The original structure is not mutated. So the value object is now only in the new structure. That's fine.

But wait, there's a subtlety with `move` when the value contains nested structures. If we move a dict, and later someone modifies the new document's dict, it shouldn't affect... well, the original is already not affected because we extracted it. So it's fine.

Actually, let me reconsider. Let me just deep copy for safety in move too? Hmm, but the spec doesn't say move needs a deep copy. Let me think about whether it matters.

For `move`: "removes the value at `from` and adds it at `path`". So it's a move, the value goes from one place to another. Since we build a new document, extracting and re-inserting is fine.

For `copy`: "adds a copy of the value at `from` at `path`; later changes to one must not affect the other". So copy needs a deep copy.

Let me use deep copy for copy, and for move, I'll extract the value and re-insert. Since the original isn't mutated, it's fine.

Actually, wait. Let me reconsider the move implementation. Let me think about the order of operations.

The standard JSON Patch `move` semantics:
1. Validate that `path` is not inside `from`.
2. If `from` == `path`, no-op.
3. Remove the value at `from`.
4. Add the removed value at `path`.

But there's a subtlety: when we remove from `from` and then add at `path`, the indices might shift. Let me think about whether to remove first or get the value first.

Let me get the value first (deep copy to be safe), then remove from `from`, then add at `path`.

Actually, since we're building a new document, let me:
1. `value = get(document, from_tokens)` — get the value.
2. `temp = remove_at(document, from_tokens)` — remove from original, get new doc.
3. `result = add_at(temp, path_tokens, value)` — add at path.

Hmm, but `remove_at` and `add_at` need to work on the immutable copies. Let me design these to return new documents.

Actually, this is getting complex. Let me think about a cleaner approach.

Since immutability is required, I'll build the new document by copying as needed. Let me use a recursive approach or careful copying.

Let me think about using `copy.deepcopy` for the whole document at the start? No, that would be inefficient but correct. Actually, the requirement is just that the input isn't changed. If I deepcopy the entire document at the start and then mutate the copy, that satisfies immutability. But it might be simpler to do targeted copies.

Hmm, but targeted copies are tricky because of shared references. Let me think.

Actually, let me reconsider. The cleanest approach: deepcopy the document once at the start, then apply operations by mutating the copy. This guarantees the original is never touched.

But wait, there's a subtlety with `test` and equality. If I deepcopy, then `test` compares the copied value with `value`. That's fine.

Let me reconsider. Actually, deepcopy at the start is the simplest and safest. Let me do that.

Wait, but there's a subtle issue. Consider `move`. If I deepcopy the whole doc, then move a value around, the moved value is part of the copy. Fine.

Consider `copy`. I deepcopy the whole doc, then get value at `from`, deepcopy it again, add at `path`. Fine.

Actually, let me reconsider whether deepcopy at start is OK. The operations build a new document. If I mutate a deepcopy, the original is safe. Yes.

But actually, there might be a performance concern, but for correctness it's fine. Let me go with deepcopy at start.

Hmm, wait. But actually, let me reconsider. Let me think about whether targeted mutation with proper copying is better. The issue is that if I mutate a deepcopy, then all operations work on the same copy, which is fine.

Let me just deepcopy at the start. Then each operation mutates the copy.

Wait, but there's a subtle issue with `move` and `copy` needing deep copies of sub-values. If I deepcopy the whole doc at start, then for `copy`, I need to deepcopy the specific value to add at `path`. For `move`, I extract and re-insert (no need to deepcopy since it's a move).

Let me code this up.

```python
import copy

class PatchError(Exception):
    def __init__(self, index, reason):
        self.index = index
        self.reason = reason
        super().__init__(f"operation {index}: {reason}")

def apply(document, patch):
    doc = copy.deepcopy(document)
    for i, op in enumerate(patch):
        doc = apply_op(doc, op, i)
    return doc
```

Wait, but `apply_op` might raise PatchError. Let me structure it.

Actually, let me reconsider. Let me have each operation function return the new document (or mutate the deepcopy). Let me use mutation on the deepcopy.

Let me write helper functions.

```python
def parse_path(path):
    """Parse a JSON pointer path into a list of tokens."""
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError(current_index, "invalid path")
    raw_tokens = path.split("/")[1:]
    tokens = []
    for t in raw_tokens:
        t = t.replace("~1", "/").replace("~0", "~")
        tokens.append(t)
    return tokens
```

Hmm, but I need `current_index` accessible. Let me pass it around or use a class. Let me just pass index explicitly.

Let me reconsider the structure. I'll make helper functions that take the index.

Actually, let me think about the path parsing error. When is a path invalid?
- Doesn't start with `/` and is not empty -> `invalid path`.

This applies to `path` and `from`? The spec says "A path that does not start with `/` (and is not empty) is invalid." I think this applies to both `path` and `from`. Let me apply it to both.

Now, let me think about the operations more carefully.

Let me define a function to navigate to the parent and get the key.

```python
def get_parent_and_key(document, tokens, index):
    """Navigate to the parent of the target. Returns (parent, key)."""
    parent = document
    for token in tokens[:-1]:
        parent, key = navigate_one(parent, token, index)
    return parent, tokens[-1]
```

Hmm, let me just write a `navigate` function that goes one step.

```python
def navigate_one(parent, token, index):
    """Go one level down in parent using token. Returns child."""
    if isinstance(parent, dict):
        if token not in parent:
            raise PatchError(index, "not found")
        return parent[token]
    elif isinstance(parent, list):
        idx = parse_list_index(token, index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        return parent[idx]
    else:
        raise PatchError(index, "not found")
```

Wait, for list index navigation, the token must be a valid index. Let me define `parse_list_index`.

```python
def parse_list_index(token, index):
    """Parse a list index token. Returns index or raises."""
    if token == "-":
        raise PatchError(index, "not found")  # dash not allowed for navigation
    if not is_valid_index_token(token):
        raise PatchError(index, "not found")
    return int(token)

def is_valid_index_token(token):
    if token == "":
        return False
    if not token.isdigit():
        return False
    if len(token) > 1 and token[0] == "0":
        return False
    return True
```

Wait, `token.isdigit()` — does it handle all cases? `"123".isdigit()` is True. `"-1".isdigit()` is False. `"01".isdigit()` is True but we check leading zeros. Good. But what about unicode digits? `isdigit()` returns True for some unicode chars. Hmm. Let me use a stricter check. Actually, for JSON, indices are ASCII digits. Let me use `token.isascii() and token.isdigit()` or just check each char is in "0123456789".

Let me use:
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

This is stricter and correct.

Now, for the operations, let me handle the list index specially for `add` where `-` is allowed.

Let me now write each operation.

#### add

```python
def op_add(document, op, index):
    if "value" not in op:
        raise PatchError(index, "invalid operation")
    path = op.get("path")
    if path is None:  # missing path
        raise PatchError(index, "invalid operation")
    tokens = parse_path(path, index)
    value = op["value"]
    if path == "":
        return value  # replace whole document
    parent, key = get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        parent[key] = value
        return document
    elif isinstance(parent, list):
        if key == "-":
            parent.append(value)
        else:
            idx = parse_list_index(key, index)  # must be valid
            parent.insert(idx, value)
        return document
    else:
        raise PatchError(index, "not found")
```

Wait, but for `add` with path `""`, we return `value` (replace whole document). But we're mutating `document` (the deepcopy). Returning `value` replaces the whole thing. Good.

Hmm, but there's a subtlety. When path is `""`, the tokens list is empty, so `get_parent_and_key` would fail (tokens[-1] doesn't exist). So I handle path == "" separately. Good.

But wait, I need to check `value` is present. Let me check for missing `value`. The spec says `invalid operation` for missing `value`. But what about `None` value? `value` could be `None` (JSON null). So I check `"value" in op`, not truthiness.

Similarly for `from`.

Let me reconsider. For `add`, `copy`: need `value`. For `move`, `copy`: need `from`. For `test`: need `value`. For `replace`: need `value`.

Let me check each op's required fields:
- `add`: `path`, `value`
- `remove`: `path`
- `replace`: `path`, `value`
- `move`: `path`, `from`
- `copy`: `path`, `from`
- `test`: `path`, `value`

Missing any -> `invalid operation`.

Also unknown op -> `invalid operation`.

Let me now think about the order of checks. For an operation:
1. Check `op` is a dict with valid structure? The spec says each operation is a dict with `op` and `path`. Let me check `op` key exists. If `op` key missing... hmm, the spec doesn't explicitly say. Let me think. "invalid operation (unknown op, or a missing path, value or from)". So missing `op`? That's not listed. But if `op` is missing, we can't determine the operation type. Let me treat missing `op` as `invalid operation` too. Actually, let me check `op` key. If missing, `invalid operation`.

Let me structure:

```python
def apply_op(document, op, index):
    if not isinstance(op, dict) or "op" not in op:
        raise PatchError(index, "invalid operation")
    op_type = op["op"]
    if op_type == "add":
        return op_add(...)
    ...
    else:
        raise PatchError(index, "invalid operation")
```

Hmm wait, but I need to check required fields. Let me think about the order. Should I check `op` type first or required fields first?

Consider an operation with unknown `op` and missing `value`. Which error? Probably `invalid operation` either way. Let me check `op` type first, then required fields within each type.

Actually, let me reconsider. Let me check required fields based on op type. If op type is unknown, `invalid operation`. If op type is known but missing field, `invalid operation`.

Let me write it cleanly.

```python
def apply_op(document, op, index):
    if not isinstance(op, dict):
        raise PatchError(index, "invalid operation")
    op_type = op.get("op")
    if op_type == "add":
        if "path" not in op or "value" not in op:
            raise PatchError(index, "invalid operation")
        return op_add(document, op, index)
    elif op_type == "remove":
        if "path" not in op:
            raise PatchError(index, "invalid operation")
        return op_remove(document, op, index)
    elif op_type == "replace":
        if "path" not in op or "value" not in op:
            raise PatchError(index, "invalid operation")
        return op_replace(document, op, index)
    elif op_type == "move":
        if "path" not in op or "from" not in op:
            raise PatchError(index, "invalid operation")
        return op_move(document, op, index)
    elif op_type == "copy":
        if "path" not in op or "from" not in op:
            raise PatchError(index, "invalid operation")
        return op_copy(document, op, index)
    elif op_type == "test":
        if "path" not in op or "value" not in op:
            raise PatchError(index, "invalid operation")
        return op_test(document, op, index)
    else:
        raise PatchError(index, "invalid operation")
```

Now let me write each operation.

#### op_add

```python
def op_add(document, op, index):
    path = op["path"]
    value = op["value"]
    tokens = parse_path(path, index)
    if path == "":
        return value
    parent, key = get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        parent[key] = value
        return document
    elif isinstance(parent, list):
        if key == "-":
            parent.append(value)
        else:
            idx = parse_list_index(key, index)
            parent.insert(idx, value)
        return document
    else:
        raise PatchError(index, "not found")
```

Wait, but `get_parent_and_key` for a list with key `-`... let me check. The parent navigation uses `tokens[:-1]`, and the key is `tokens[-1]`. For the key being `-`, in `add`, we handle it specially. But `get_parent_and_key` navigates parents, which don't include the key. So that's fine.

But wait, there's an issue. What if the parent navigation reaches a point where the parent is a list and we need to navigate into it with a dash? No, dash is only the last token (the key). Parent navigation uses `tokens[:-1]`, which shouldn't be dash (dash only for adding at the end). If a parent token is dash, `parse_list_index` raises `not found`. Good.

#### op_remove

```python
def op_remove(document, op, index):
    path = op["path"]
    tokens = parse_path(path, index)
    if path == "":
        # Removing the whole document? Target must exist. Hmm.
        # Actually, remove with path "" — the target is the whole document.
        # But you can't remove the whole document. Let me think.
        raise PatchError(index, "not found")  # ?
    parent, key = get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        del parent[key]
        return document
    elif isinstance(parent, list):
        idx = parse_list_index(key, index)  # dash not allowed
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        del parent[idx]
        return document
    else:
        raise PatchError(index, "not found")
```

Hmm, what about `remove` with path `""`? The target is the whole document. Can you remove the whole document? That doesn't make sense. Let me think. The spec says "remove: the target must exist". The whole document always exists. But removing it... what would the result be? Undefined. Let me raise `not found` for that case, or maybe it's just not a valid operation. Actually, I'll handle it as `not found` since you can't remove the root. Hmm, but actually maybe it should just be an error. Let me raise `not found`.

Actually wait, let me reconsider. Maybe I should just let it navigate. If path is "", tokens is empty, get_parent_and_key would fail because tokens[-1] doesn't exist. Let me handle path == "" explicitly for remove. I'll raise `not found`.

Actually, let me reconsider. Is removing the whole document ever valid? No. So `not found` is reasonable. Or maybe `invalid path`? No, "" is a valid path. Let me go with `not found`.

#### op_replace

```python
def op_replace(document, op, index):
    path = op["path"]
    value = op["value"]
    tokens = parse_path(path, index)
    if path == "":
        return value  # replace whole document
    parent, key = get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        parent[key] = value
        return document
    elif isinstance(parent, list):
        idx = parse_list_index(key, index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        parent[idx] = value
        return document
    else:
        raise PatchError(index, "not found")
```

For `replace` with path "", replace whole document. That's like `add` with path "".

#### op_test

```python
def op_test(document, op, index):
    path = op["path"]
    value = op["value"]
    tokens = parse_path(path, index)
    if path == "":
        if not strict_equal(document, value):
            raise PatchError(index, "test failed")
        return document
    # Navigate to the target
    target = navigate_to(document, tokens, index)
    if not strict_equal(target, value):
        raise PatchError(index, "test failed")
    return document
```

I need `navigate_to` that navigates to the target (not parent). And `strict_equal` for the equality check.

`strict_equal`: like `==` but `True != 1`, `False != 0`. In Python, `True == 1` is True and `False == 0` is True. So I need to handle this.

```python
def strict_equal(a, b):
    if type(a) != type(b):
        # Handle bool vs int
        if isinstance(a, bool) or isinstance(b, bool):
            if isinstance(a, bool) and isinstance(b, bool):
                return a == b
            return False
        return a == b
    return a == b
```

Wait, let me think. `strict_equal(True, 1)`: type(True) is bool, type(1) is int. Different types. One is bool. Return False. Good.

`strict_equal(1, True)`: same, return False. Good.

`strict_equal(True, True)`: same type bool, return True == True = True. Good.

`strict_equal(1, 1)`: same type, return True. Good.

`strict_equal(1.0, 1)`: type(1.0) is float, type(1) is int. Different. Neither is bool. Return 1.0 == 1 = True. Hmm, is that right? The spec says "with `==`, but `True` is not equal to `1`". So only the bool/int distinction is special. `1.0 == 1` is True in Python, and the spec says use `==` otherwise. So `strict_equal(1.0, 1)` should be True. My function returns `a == b` = True. Good.

Wait, but there's a subtlety. What about `strict_equal(1, 1.0)`? type differs, neither bool, return `1 == 1.0` = True. Good.

Hmm, but what about nested structures? `strict_equal` needs to recurse into lists and dicts. Let me handle that.

```python
def strict_equal(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        if not (isinstance(a, bool) and isinstance(b, bool)):
            return False
        return a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if a.keys() != b.keys():
            return False
        for k in a:
            if not strict_equal(a[k], b[k]):
                return False
        return True
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        for x, y in zip(a, b):
            if not strict_equal(x, y):
                return False
        return True
    return a == b
```

Wait, but the bool check at the top: if `a` is a dict and `b` is a dict, neither is bool, so we skip the bool check and go to dict check. Good. If `a` is a list, similar. Good.

But wait, there's an issue. What if `a` is a bool and `b` is a dict? Then `isinstance(a, bool)` is True, `isinstance(b, bool)` is False, so return False. Good.

Hmm, but the order: I check bool first. If both are dicts, neither is bool, so we proceed to dict comparison. Good.

Actually wait, let me reconsider. The spec says "the same holds inside lists and dicts". So for nested, `True` inside a list is not equal to `1` inside a list. My recursive `strict_equal` handles that. Good.

Let me double check the bool handling. `strict_equal(True, 1)`: a=True is bool, b=1 is not bool. Return False. Good.

`strict_equal(1, True)`: a=1 not bool, b=True bool. The condition `isinstance(a, bool) or isinstance(b, bool)` is True. Then `not (isinstance(a, bool) and isinstance(b, bool))` = `not (False and True)` = `not False` = True. Return False. Good.

OK, this works.

Now, `navigate_to`:

```python
def navigate_to(document, tokens, index):
    """Navigate to the target. Returns the target value. Raises if not found."""
    current = document
    for token in tokens:
        if isinstance(current, dict):
            if token not in current:
                raise PatchError(index, "not found")
            current = current[token]
        elif isinstance(current, list):
            idx = parse_list_index(token, index)
            if idx < 0 or idx >= len(current):
                raise PatchError(index, "not found")
            current = current[idx]
        else:
            raise PatchError(index, "not found")
    return current
```

#### op_move

```python
def op_move(document, op, index):
    from_path = op["from"]
    path = op["path"]
    # Check move into itself
    if path.startswith(from_path + "/"):
        raise PatchError(index, "move into itself")
    # If same path, do nothing
    if from_path == path:
        return document
    from_tokens = parse_path(from_path, index)
    path_tokens = parse_path(path, index)
    # Get value at from


Time is up. Stop thinking and write the final answer now.