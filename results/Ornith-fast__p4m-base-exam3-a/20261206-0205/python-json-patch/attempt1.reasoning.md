Let me analyze this task carefully. I need to implement a JSON Patch function in `json_patch.py`.

Let me understand the requirements:

1. `apply(document, patch)` applies a list of operations to a JSON-like value and returns the new value.
2. The input document must not be changed (immutability).
3. Errors raise `PatchError` with attributes `index` and `reason`.

## Paths (JSON Pointer)

- `""` is the whole document
- Otherwise `/` followed by tokens separated by `/`
- `~1` means `/` and `~0` means `~` (in this order: `~01` is `~1`)
- In a dict, a token is a key
- In a list, it is an index written in decimal without leading zeros (`0` itself is fine), or `-` meaning "after the last element"
- A path that does not start with `/` (and is not empty) is invalid

## Operations

Each operation is a dict with `op` and `path` (and `value` or `from`):

- `add`: 
  - in a dict, sets the key (replacing an existing value)
  - in a list, inserts before the index (`len(list)` and `-` append)
  - with path `""`, replaces the whole document
- `remove`: the target must exist
- `replace`: the target must exist; its value becomes `value`
- `move`: removes the value at `from` and adds it at `path`; `path` may not be inside `from` (a path is inside another if it starts with it followed by `/`); moving to the same path does nothing
- `copy`: adds a copy of the value at `from` at `path`; later changes to one must not affect the other
- `test`: the value at `path` must be equal to `value` (with `==`, but `True` is not equal to `1`, `False` is not equal to `0`, and the same holds inside lists and dicts)

Operations applied in order. Any problem raises `PatchError` with `index` and `reason`:
- `invalid operation` (unknown `op`, or a missing `path`, `value` or `from`)
- `invalid path`
- `not found` (the target or its parent does not exist, an index is out of range or not written as described above, or the parent is not a list or a dict)
- `test failed`
- `move into itself`

`str(error)` is `operation INDEX: REASON`.

Let me think about the details.

### Path parsing

A JSON Pointer:
- `""` → whole document
- Otherwise must start with `/`
- Split by `/`, first element is empty (before first `/`), rest are tokens
- Decode each token: replace `~1` with `/`, then `~0` with `~` (order matters)

Wait, let me be careful about decode order. The spec says `~1` means `/` and `~0` means `~`, and in this order: `~01` is `~1`. So first replace `~1` → `/`? No wait.

Actually the standard says: first transform `~1` to `/`, then `~0` to `~`. Let me verify with `~01`:
- If we do `~1` → `/` first: `~01` has no `~1`... wait `~01` contains `~0` then `1`. Hmm, `~01` - is that `~0` followed by `1`? Let's see: `~01`. If we replace `~1` first, we look for the substring `~1`. In `~01`, is there a `~1`? The characters are `~`, `0`, `1`. There's no `~1` substring (the `~` is followed by `0`). So no replacement. Then replace `~0` → `~`: `~01` → `~1`. So `~01` becomes `~1`. 

Wait, but that gives us the literal string `~1` which is what we want. Good.

Let me double check the standard: RFC 6901 says "first transforming any occurrence of the sequence ~1 to /, and then transforming any occurrence of the sequence ~0 to ~". Yes.

So decode: `token.replace('~1', '/').replace('~0', '~')`.

### Path validation

- `""` is valid (whole document)
- If not `""`, must start with `/`. Otherwise `invalid path`.
- Split by `/`: `path.split('/')`. For `/a/b`, this gives `['', 'a', 'b']`. The first element is always `''`.

Actually, let me think about how to represent a parsed path. I'll create a list of tokens. For `""`, the token list is `[]`. For `/a/b`, it's `['a', 'b']`.

Let me write a function to parse and validate the path:

```python
def parse_path(path):
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError with "invalid path"
    tokens = path.split("/")
    # tokens[0] is ''
    result = []
    for token in tokens[1:]:
        result.append(token.replace('~1', '/').replace('~0', '~'))
    return result
```

### Resolving a path to a parent and last key/index

For operations that need a parent (add, remove, replace, test), I need to:
1. Parse the path
2. Navigate to the parent (all tokens except last)
3. Get the last token

Let me think about how to navigate.

For the whole document path `""`, the parent is the document itself.

Let me write a function that navigates to a given prefix path and returns the container.

Actually, let me think about the different operations and what they need.

#### add

- path `""`: replace whole document → return value
- dict: set key (replace existing). Parent must be a dict. Last token is the key.
- list: insert before index. Parent must be a list. Last token is an index (or `-`).
  - `-` means after last element, i.e., insert at `len(list)`.
  - Otherwise must be a valid non-negative integer without leading zeros.

#### remove

- target must exist
- dict: remove key
- list: remove index

#### replace

- target must exist
- value becomes `value`

#### test

- value at path must equal `value`

#### move

- remove value at `from`, add at `path`
- `path` may not be inside `from`
- moving to same path does nothing

#### copy

- adds a copy of value at `from` at `path`

Let me think about the general approach:

I'll navigate to the parent container and the last token. For operations on the whole document (`""`), special handling.

Let me think about the "not found" cases:
- the target or its parent does not exist
- an index is out of range or not written as described above
- the parent is not a list or a dict

So for `add` to a list at index that's out of range → `not found`. Only `len(list)` and `-` are allowed for appending (well, `-` and `len(list)` for add). Actually for `add` in a list, we can insert before any index from `0` to `len(list)`. Index `len(list)` appends. `-` means `len(list)`.

Wait, let me re-read: "in a list, inserts before the index (`len(list)` and `-` append)". So for `add`, valid indices are `0` to `len(list)` inclusive. `-` maps to `len(list)`.

For `remove` and `replace` in a list, the index must be in range `0` to `len(list) - 1`.

Let me think about index validation:
- Must be a string of decimal digits, no leading zeros (except `0` itself)
- `-` is special (only for add)

Let me write a helper to parse a list index token:

```python
def parse_index(token):
    # Returns int or raises
    if not re.fullmatch(r'0|[1-9][0-9]*', token):
        raise invalid... # what error?
```

Hmm, what error for an invalidly written index? The spec says "an index is out of range or not written as described above" → `not found`. So an invalidly written index → `not found`.

Wait, but for `add`, `-` is a valid token. Let me handle that.

Let me reconsider. The index token rules:
- `0` is fine
- `[1-9][0-9]*` (no leading zeros) is fine
- `-` means after last (only for add)
- Anything else (leading zeros like `01`, negative like `-1`, non-numeric) → for add, `-1` ... hmm. Actually `-` is the only special. `-1` would be invalid.

Let me think: "an index is out of range or not written as described above". So if the index is not written as described (e.g., `01`, `-1`, `abc`), it's `not found`.

OK here's my plan for parsing an index for list operations:

```python
def parse_list_index(token, allow_dash):
    if token == '-':
        if not allow_dash:
            raise PatchError("not found")
        return None  # sentinel meaning "append"
    if not re.fullmatch(r'0|[1-9][0-9]*', token):
        raise PatchError("not found")
    return int(token)
```

Hmm wait, but actually I need to be careful. Let me reconsider whether `-` for non-add operations is `not found` or `invalid path`.

The spec lists reasons:
- `invalid path`: A path that does not start with `/` (and is not empty) is invalid. Also probably malformed paths.
- `not found`: the target or its parent does not exist, an index is out of range or not written as described above, or the parent is not a list or a dict

So an invalidly written index → `not found`. Good.

But wait, what about `-` used in `remove`? The spec says `-` is "only allowed where the operation adds something". So for `remove`, `-` is... not allowed. What error? I think `not found` makes sense since it's "not written as described above" for that context. Actually, hmm. Let me think. `-` is a valid token syntactically but only semantically valid for add. For remove/replace/test, using `-`... 

Actually, let me reconsider. In standard JSON Patch, `-` is only meaningful for `add`. For other operations on lists, `-` would be treated as... Let me think about what makes sense. The spec explicitly says `-` is "only allowed where the operation adds something". So for other operations, it's an error. I'll treat it as `not found`.

Hmm, actually, let me reconsider. Maybe for remove/replace with `-`, since the target must exist and `-` doesn't point to an existing element, it's `not found`. That's consistent.

Let me now think about the overall structure.

I'll create a class or just use functions. Since `PatchError` needs `index` and `reason` attributes, and I need to track the operation index, let me structure the code.

Let me think about immutability. The input document must not be changed. So I need to deep-copy when navigating and modifying. The tricky part is that during a sequence of operations, I'm building up a new document.

Approach: I'll work on a deep copy of the document as the "current" state, and return it at the end. But I must ensure that if an error occurs, the original is unchanged. Since I work on a copy, the original is never touched. Good.

But wait, there's a subtlety. For `move` and `copy`, I need to read from the current state (which includes previous operations' changes). So I maintain a mutable "current" structure.

Let me think: `current = copy.deepcopy(document)`. Then apply each operation to `current`. Since `current` is a separate object, `document` is never modified. At the end, return `current`.

This is clean. The only concern is performance, but for correctness this is fine.

Actually, wait. Let me reconsider. The requirement "The input document must not be changed, not even when an error happens halfway." With deepcopy approach, the original is never touched, so this is satisfied.

But there's another subtlety: for `copy`, "later changes to one must not affect the other". Since I deepcopy the value when copying, this is satisfied.

For `move`, I extract the value and re-insert it. Since it's a move (not copy), the extracted value is removed from source. When I insert it at the destination, I need to make sure it's properly placed. Since I'm moving an actual object reference within the same structure... hmm, but if I move and the destination is a copy... no, `current` is one structure. Let me think.

Actually with the deepcopy approach, `current` is a single tree. When I `move` a value from A to B, I remove it from A (mutating A's parent) and insert it into B (mutating B's parent). The value object is the same object (moved). This is fine as long as A and B don't share the value (which they can't, it's a tree). 

But wait, there's a subtlety with `move` where the destination is inside the source's... no, we check that path is not inside `from`.

Let me reconsider the move semantics more carefully.

Standard RFC 6902 move: "This operation is functionally identical to a 'remove' operation on the 'from' location, followed immediately by an 'add' operation at the target location with the value that was just removed." So move = remove from + add to path. And "The 'from' location may not be a proper prefix of the 'path' location; i.e., a location may not be moved into itself."

So:
1. Check path is not inside from (path starts with from + "/"). If so, `move into itself`.
2. Same path does nothing (for move). Actually, let me re-read: "moving to the same path does nothing". So if `from == path`, do nothing.

Wait, but RFC says move is remove then add. If from == path, remove would delete the target, then add would... Let me just follow the spec: "moving to the same path does nothing". So if from == path, skip.

Hmm, but actually, let me reconsider. Let me re-read the move spec:

"move: removes the value at from and adds it at path; path may not be inside from (a path is inside another if it starts with it followed by /); moving to the same path does nothing"

OK so:
- If path is inside from → `move into itself`
- If from == path → nothing
- Otherwise → remove from `from`, add at `path`

Let me think about the order of checks. First check `from` path validity? Or check move-into-itself first?

Let me think about what order makes sense. The `from` must be a valid existing path. Let me think about the sequence:

1. Parse `from` and `path`. If either is an invalid path format → `invalid path`.
2. Check if path is inside from → `move into itself`.
3. Check if from == path → nothing.
4. Actually, hmm, when do we check the path-inside-from? Let me think about whether from needs to exist first.

Let me reconsider. The spec says for move, "removes the value at from and adds it at path". The `from` must exist (remove requires target to exist). 

Let me think about the order of validation. I think:
1. Validate path formats (both from and path) → `invalid path` if malformed.
2. Check move-into-itself: is path inside from? → `move into itself`.
3. Do the move: remove from `from` (must exist, else `not found`), add at `path` (parent must exist, else `not found`).

Hmm, but should I check the path-inside-before or after checking existence? Let me think about a case: from = `/a`, path = `/a/b`. Path is inside from → `move into itself`, regardless of whether `/a` exists. I think the move-into-itself check should come first because it's a structural issue with the request itself.

Actually, let me reconsider. Let me look at the RFC and typical implementations. The "move into itself" check is about the paths themselves, so it should be checked early, before checking if the paths exist.

Let me also reconsider: what if `from` doesn't exist but path is inside from? E.g., from = `/a`, path = `/a/b`, and `/a` doesn't exist. I think `move into itself` is the right error since it's a structural problem. Let me go with checking move-into-itself first (after path format validation).

Now, "moving to the same path does nothing". So if from == path, return current unchanged (well, continue to next operation). But we should still validate that the paths are well-formed? I think if from == path and it's a valid path, do nothing. If from == path but path is malformed... hmm, edge case. Let me just check format first, then same-path, then inside.

Actually, let me reconsider the order once more:
1. Parse from → if invalid format, `invalid path`.
2. Parse path → if invalid format, `invalid path`.
3. If path is inside from (path starts with from + "/") → `move into itself`.
4. If from == path → do nothing (return current).
5. Remove value at from (handle not found).
6. Add value at path (handle not found).

Wait, but for step 5 and 6, when we remove from `from`, the `from` path refers to the current state. After removal, we add at `path`. But `path` is in terms of the state after removal. In RFC, move is remove-then-add, so the add uses the post-removal state. Let me follow that.

Hmm, but actually there's subtlety. Let me think of a concrete example. Move from `/a/0` to `/b`. 
- Remove `/a/0`: current becomes `{"a": [...without first...], "b": [...]}`.
- Add `/b`: add to `b`.

Yes, remove then add, using post-removal state for the add. This is the RFC behavior.

But wait, there's a subtle issue. What if the path for add is relative to the state after removal in a way that the removal changed the structure? E.g., move from `/a/1` to `/a/0`. 
- Remove `/a/1`: `a` loses its second element.
- Add `/a/0`: insert at front.

This is the RFC behavior. Let me follow it.

Actually, hold on. Let me reconsider. There might be a subtlety with how `path` is interpreted. In RFC 6902, for move, "the 'path' location" - the add operation at path. The add operation navigates the current (post-removal) document. So yes, remove then add.

Let me now think about `copy`:
"copy: adds a copy of the value at from at path; later changes to one must not affect the other"

So copy = read value at `from`, deepcopy it, add at `path`. The `from` must exist (else `not found`). The `path` parent must exist (else `not found`).

Now let me think about the common navigation logic.

For operations with a `path` (add, remove, replace, test, move's target, copy's target), I need to:
1. Parse the path.
2. If path is `""`, the operation targets the whole document (special).
3. Otherwise, navigate to the parent, get the last token.

Let me write a helper that navigates to a container given a path (the prefix), returning the container. And handle the last token separately.

Let me define:

```python
def navigate(container, tokens):
    # Navigate through tokens, returning the container at the end.
    # Raises PatchError("not found") if any level doesn't exist / wrong type.
    for token in tokens:
        if isinstance(container, dict):
            if token not in container:
                raise PatchError("not found")
            container = container[token]
        elif isinstance(container, list):
            idx = parse_list_index(token, allow_dash=False)  # for navigation, - not allowed
            if idx < 0 or idx >= len(container):
                raise PatchError("not found")
            container = container[idx]
        else:
            raise PatchError("not found")
    return container
```

Wait, but navigation for `test`, `replace`, `remove` need to handle the last token specially (target existence). Let me think.

Actually, let me separate concerns. For a path with tokens `[t0, t1, ..., tn]`:
- The parent is reached by navigating `[t0, ..., t(n-1)]`.
- The last token `tn` is the key/index in the parent.

For `test`: I need to get the value at the full path and compare. If the path doesn't exist → `test failed`? Or `not found`?

Hmm, let me re-read. "test: the value at path must be equal to value". And "not found (the target or its parent does not exist...)". 

For test, if the target doesn't exist, what happens? In RFC 6902, "The 'test' operation tests whether a value at the target location equals the value of the 'value' parameter. ... If the target location does not exist, the test fails." So it should be `test failed`, not `not found`.

Hmm, but the spec here says "not found (the target or its parent does not exist...)". Let me reconsider.

Actually, let me re-read the spec's not found definition: "not found (the target or its parent does not exist, an index is out of range or not written as described above, or the parent is not a list or a dict)".

This is a general description. For `test`, if target doesn't exist... Let me think about RFC behavior: test fails (returns false) if target doesn't exist. So `test failed`.

But the spec's description of `not found` says "the target or its parent does not exist". This is a general statement about when `not found` occurs. But for `test`, the semantics are different.

Let me think about this more carefully. I believe for `test`, the correct behavior is: if the target doesn't exist, the test fails → `test failed`. This matches RFC 6902.

Let me go with: `test` → if target doesn't exist, `test failed`. If it exists, compare with `==` (with the True/1 distinction).

Actually, let me reconsider. This is a design decision. Let me think about what's most consistent with the spec and RFC.

RFC 6902: "The 'test' operation tests whether a value at the target location equals the value of the 'value' parameter. If so, the test is successful. If not, the test fails. The target location MUST EXIST for the test to be successful."

Wait, actually RFC 6902 section 6: "The 'test' operation tests whether a value at the target location equals the value of the 'value' parameter. If so, the test is successful. If not, the test fails." And note: "The 'test' operation... If the target location does not exist, the test fails."

So for test, missing target → test fails → `test failed`. I'll go with that.

Hmm, but let me reconsider given the exact spec wording. The spec is a custom implementation, and I should follow its intent. Let me re-read:

"test: the value at path must be equal to value (with ==, but True is not equal to 1, False is not equal to 0, and the same holds inside lists and dicts)."

"not found (the target or its parent does not exist, an index is out of range or not written as described above, or the parent is not a list or a dict)"

I think the `not found` description is a general list of scenarios, but for `test` specifically, the behavior is that a missing target causes `test failed`. Let me go with RFC behavior: missing target for test → `test failed`.

Actually, wait. Let me reconsider. There's ambiguity. Let me think about which is more likely intended.

The phrase "the target or its parent does not exist" appears under `not found`. For `remove` and `replace`, a missing target → `not found` (spec explicitly says "the target must exist"). For `test`, the spec says "the value at path must be equal to value". 

I'll go with RFC: test with missing target → `test failed`. This is the standard behavior and most likely what's intended. Let me keep this in mind but I could reconsider.

Hmm, let me reconsider once more. Actually, I realize I should think about what a test suite would check. The most standard behavior is RFC 6902. Let me implement RFC 6902 semantics:
- `test` with missing target → `test failed`.

Let me now think about the comparison for `test`. The spec says use `==` but `True != 1`, `False != 0`, and this holds inside lists and dicts. 

In Python, `True == 1` is `True` and `False == 0` is `True`. So I need a custom equality that distinguishes bool from int.

Let me write a `values_equal(a, b)` function:

```python
def values_equal(a, b):
    # Distinguish bool from int
    if isinstance(a, bool) != isinstance(b, bool):
        return False
    if isinstance(a, bool) and isinstance(b, bool):
        return a == b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        # careful: True/False handled above
        return a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if set(a.keys()) != set(b.keys()):
            return False
        return all(values_equal(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        return all(values_equal(x, y) for x, y in zip(a, b))
    return a == b
```

Wait, I need to be careful. Let me reconsider. The bool check: if one is bool and the other isn't, they're not equal. If both are bool, compare normally. 

But there's a subtlety: `float` and `int`. E.g., `1 == 1.0` is `True` in Python. Is that OK? The spec says use `==`. So `1 == 1.0` should be `True`. But wait, what about `True == 1.0`? In Python, `True == 1.0` is `True`. But per spec, `True != 1`. So I need to catch the bool case first. My check `isinstance(a, bool) != isinstance(b, bool)` handles that: if `a` is bool and `b` is float, they're not equal. Good.

Let me also handle the case where both are the same non-numeric type. The final `return a == b` handles strings, None, etc.

Let me refine:

```python
def values_equal(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if a.keys() != b.keys():
            return False
        return all(values_equal(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        return all(values_equal(x, y) for x, y in zip(a, b))
    return a == b
```

Wait, `a.keys() != b.keys()` - dict_keys comparison. In Python 3, `dict.keys()` supports `==` and `!=` as set-like comparison. So `{'a':1}.keys() == {'a':2}.keys()` is `True`. Good.

But there's a subtle issue: what if a key maps to a bool in one and int in another? E.g., `{'a': True}` vs `{'a': 1}`. The keys match (`{'a'}`), then `values_equal(True, 1)` → bool check → `isinstance(True, bool) and isinstance(1, bool)` → `True and False` → `False`. Good.

Let me double-check the bool handling: `values_equal(True, 1)`: `isinstance(True, bool)` is True, so enter the branch. `isinstance(True, bool) and isinstance(1, bool) and True == 1` → `True and False and ...` → `False`. Good.

`values_equal(1, True)`: `isinstance(1, bool)` is False, `isinstance(True, bool)` is True → the condition `isinstance(a, bool) or isinstance(b, bool)` is True. Then `isinstance(1, bool) and isinstance(True, bool) and ...` → `False and ...` → `False`. Good.

`values_equal(True, True)`: condition True, then `True and True and True == True` → `True`. Good.

`values_equal("x", "x")`: condition False, not dict, not list, `"x" == "x"` → `True`. Good.

`values_equal(None, None)`: `None == None` → `True`. Good.

`values_equal([True], [1])`: list, len match, `values_equal(True, 1)` → `False`. Good.

Looks correct.

Now let me handle the operations.

Let me define a helper to get the parent container and last token:

Actually, let me think about the structure differently. Let me handle each operation.

Let me define a function `get_parent_and_key(document, tokens)`:
- Navigate to parent (all but last token).
- Return (parent, last_token).
- Raise `not found` if navigation fails.

And handle `""` path specially (whole document).

Let me now write the operations.

```python
def apply(document, patch):
    current = copy.deepcopy(document)
    for i, op_dict in enumerate(patch):
        current = apply_one(current, op_dict, i)
    return current
```

Wait, but for immutability, I deepcopy once at the start. Then all operations mutate `current`. The original `document` is never touched. Good.

But there's a subtlety: `apply_one` returns the new current. Actually, since I'm mutating in place, I can just mutate and return current. But for `add` with path `""`, current is replaced. Let me handle that.

Let me write `apply_one`:

```python
def apply_one(current, op_dict, index):
    if 'op' not in op_dict:
        raise PatchError(index, "invalid operation")
    op = op_dict['op']
    if op not in ('add', 'remove', 'replace', 'move', 'copy', 'test'):
        raise PatchError(index, "invalid operation")
    if 'path' not in op_dict:
        raise PatchError(index, "invalid operation")
    path = op_dict['path']
    
    if op in ('add', 'replace', 'test'):
        if 'value' not in op_dict:
            raise PatchError(index, "invalid operation")
        value = op_dict['value']
    if op in ('move', 'copy'):
        if 'from' not in op_dict:
            raise PatchError(index, "invalid operation")
        from_path = op_dict['from']
    
    if op == 'add':
        return do_add(current, path, value, index)
    elif op == 'remove':
        return do_remove(current, path, index)
    elif op == 'replace':
        return do_replace(current, path, value, index)
    elif op == 'test':
        return do_test(current, path, value, index)
    elif op == 'move':
        return do_move(current, from_path, path, index)
    elif op == 'copy':
        return do_copy(current, from_path, path, index)
```

Hmm wait, I need to check `path` presence for all ops, and `value`/`from` presence appropriately. Let me re-read: "invalid operation (unknown op, or a missing path, value or from)".

So for each op, certain fields are required:
- `add`: needs `path`, `value`
- `remove`: needs `path`
- `replace`: needs `path`, `value`
- `move`: needs `path`, `from`
- `copy`: needs `path`, `from`
- `test`: needs `path`, `value`

Let me structure the validation to check the right fields per op.

Let me reconsider the order of checks:
1. `op` present and valid.
2. `path` present (for all).
3. `value` or `from` present as needed.

Let me write it cleanly:

```python
def apply_one(current, op_dict, index):
    op = op_dict.get('op')
    if op not in ('add', 'remove', 'replace', 'move', 'copy', 'test'):
        raise PatchError(index, "invalid operation")
    if 'path' not in op_dict:
        raise PatchError(index, "invalid operation")
    path = op_dict['path']
    
    if op in ('add', 'replace', 'test'):
        if 'value' not in op_dict:
            raise PatchError(index, "invalid operation")
        value = op_dict['value']
    elif op in ('move', 'copy'):
        if 'from' not in op_dict:
            raise PatchError(index, "invalid operation")
        from_path = op_dict['from']
    
    ...
```

Now the individual operations.

Let me think about path parsing. I'll parse the path into tokens, validating format.

```python
def parse_path(path):
    if not isinstance(path, str):
        raise PatchError(..., "invalid path")  # hmm
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError(..., "invalid path")
    tokens = path.split("/")
    result = []
    for tok in tokens[1:]:
        result.append(tok.replace('~1', '/').replace('~0', '~'))
    return result
```

Wait, the PatchError needs index and reason. But parse_path doesn't know the index. Let me pass index or handle it differently. Let me have parse_path raise a "raw" error and then... hmm. 

Actually, let me make PatchError's constructor take (index, reason) and have __str__ format it. Then in parse_path, I can raise with a placeholder index and fix it? No, that's hacky.

Let me instead have the path parsing raise PatchError with the index passed in. Or, I can have a helper that raises a special exception and catch it. Let me just pass index to parse helpers.

Actually, cleaner: let me have parse functions raise PatchError but I'll pass index. But parse is called within operations that have index. Let me just thread index through.

Hmm, but that's a lot of plumbing. Let me use a different approach: parse_path raises a ValueError with the reason, and I catch it and re-raise as PatchError with the correct index.

Actually, simplest: make a helper that raises PatchError directly, and pass index. Let me just do that.

Wait, actually, let me reconsider. Let me define PatchError to store index and reason, and I'll create a small helper `_raise(index, reason)`.

Let me reconsider: I'll have parse functions that raise `PatchError` but I need the index. Let me pass index to them. It's a bit verbose but clear.

Alternatively, I can make the path parsing raise a custom internal exception `PathError(reason)`, and wrap it. Let me do that to reduce plumbing:

```python
class _PathError(Exception):
    def __init__(self, reason):
        self.reason = reason

def parse_path(path):
    ...
    raise _PathError("invalid path")
```

Then in apply_one, wrap calls:

```python
try:
    tokens = parse_path(path)
except _PathError as e:
    raise PatchError(index, e.reason)
```

Hmm, that's also verbose. Let me just thread index. Actually, let me reconsider—maybe I'll have the operations take index and call parse with index.

Let me just write it with index threading. It's clearer.

Actually, you know what, let me reconsider. Let me make a helper:

```python
def _parse_path(path, index):
    if not isinstance(path, str):
        raise PatchError(index, "invalid path")
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError(index, "invalid path")
    tokens = []
    parts = path.split("/")
    for tok in parts[1:]:
        tokens.append(tok.replace('~1', '/').replace('~0', '~'))
    return tokens
```

OK let me just go with threading index. It's fine.

Now, the navigation to parent. Let me write:

```python
def _navigate_parent(container, tokens, index):
    # Navigate to the parent container (all tokens except last).
    # Returns (parent, last_token).
    if not tokens:
        return None, None  # whole document case
    parent = container
    for tok in tokens[:-1]:
        parent = _get_item(parent, tok, index)
    return parent, tokens[-1]
```

Wait, but for the whole document case (tokens == []), the parent is the document itself and there's no last token. This is handled specially.

`_get_item` navigates one level:

```python
def _get_item(container, token, index):
    if isinstance(container, dict):
        if token not in container:
            raise PatchError(index, "not found")
        return container[token]
    elif isinstance(container, list):
        idx = _parse_list_index(token, allow_dash=False, index=index)
        if idx < 0 or idx >= len(container):
            raise PatchError(index, "not found")
        return container[idx]
    else:
        raise PatchError(index, "not found")
```

Hmm wait, but there's a subtlety with `None` values. If a dict value is `None`, that's fine. But `container` could be `None` (the whole document is None). Let me handle that in `_get_item`: if container is None and we try to navigate, it's `not found`. My code: `isinstance(None, dict)` is False, `isinstance(None, list)` is False → else → `not found`. Good.

Now `_parse_list_index`:

```python
import re
_INDEX_RE = re.compile(r'0|[1-9][0-9]*')

def _parse_list_index(token, allow_dash, index):
    if token == '-':
        if not allow_dash:
            raise PatchError(index, "not found")
        return None  # sentinel for append
    if not _INDEX_RE.fullmatch(token):
        raise PatchError(index, "not found")
    return int(token)
```

Wait, `_INDEX_RE.fullmatch(token)` - the regex `0|[1-9][0-

Time is up. Stop thinking and write the final answer now.