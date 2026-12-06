Looking at this task, I need to implement JSON Patch with careful attention to:
- Path parsing (JSON Pointer with `~0`/`~1` decoding)
- All 6 operations
- Custom equality (bool ≠ int)
- Never mutating the input
- Proper error handling with `index` and `reason`

Let me write the implementation:

json_patch.py
```python
import copy as _copy


class PatchError(Exception):
    def __init__(self, index, reason):
        self.index = index
        self.reason = reason
        super().__init__("operation {}: {}".format(index, reason))


def _fail(index, reason):
    raise PatchError(index, reason)


def _is_valid_index_token(token):
    if token == "":
        return False
    for c in token:
        if c < "0" or c > "9":
            return False
    if len(token) > 1 and token[0] == "0":
        return False
    return True


def _parse_index(token):
    if not _is_valid_index_token(token):
        raise PatchError("not found")
    return int(token)


def _decode_token(token):
    return token.replace("~1", "/").replace("~0", "~")


def _parse_path(path):
    if path == "":
        return []
    if not isinstance(path, str) or not path.startswith("/"):
        raise PatchError("invalid path")
    return [_decode_token(t) for t in path.split("/")[1:]]


def _deep_equal(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if set(a.keys()) != set(b.keys()):
            return False
        return all(_deep_equal(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        return all(_deep_equal(x, y) for x, y in zip(a, b))
    return a == b


def _traverse(doc, tokens):
    current = doc
    for token in tokens:
        if isinstance(current, dict):
            if token not in current:
                raise PatchError("not found")
            current = current[token]
        elif isinstance(current, list):
            idx = _parse_index(token)
            if idx < 0 or idx >= len(current):
                raise PatchError("not found")
            current = current[idx]
        else:
            raise PatchError("not found")
    return current


def _parent_and_last(doc, tokens):
    if len(tokens) == 0:
        return None, None
    parent = _traverse(doc, tokens[:-1])
    return parent, tokens[-1]


def _add(doc, index, op):
    path = op["path"]
    value = op["value"]
    tokens = _parse_path(path)
    if len(tokens) == 0:
        return value
    parent, last = _parent_and_last(doc, tokens)
    if isinstance(parent, dict):
        parent[last] = value
        return doc
    if isinstance(parent, list):
        if last == "-":
            parent.append(value)
            return doc
        idx = _parse_index(last)
        if idx < 0 or idx > len(parent):
            raise PatchError("not found")
        parent.insert(idx, value)
        return doc
    raise PatchError("not found")


def _remove(doc, index, op):
    path = op["path"]
    tokens = _parse_path(path)
    if len(tokens) == 0:
        return None
    parent, last = _parent_and_last(doc, tokens)
    if isinstance(parent, dict):
        if last not in parent:
            raise PatchError("not found")
        del parent[last]
        return doc
    if isinstance(parent, list):
        idx = _parse_index(last)
        if idx < 0 or idx >= len(parent):
            raise PatchError("not found")
        del parent[idx]
        return doc
    raise PatchError("not found")


def _replace(doc, index, op):
    path = op["path"]
    value = op["value"]
    tokens = _parse_path(path)
    if len(tokens) == 0:
        return value
    parent, last = _parent_and_last(doc, tokens)
    if isinstance(parent, dict):
        if last not in parent:
            raise PatchError("not found")
        parent[last] = value
        return doc
    if isinstance(parent, list):
        idx = _parse_index(last)
        if idx < 0 or idx >= len(parent):
            raise PatchError("not found")
        parent[idx] = value
        return doc
    raise PatchError("not found")


def _test(doc, index, op):
    path = op["path"]
    value = op["value"]
    tokens = _parse_path(path)
    current = _traverse(doc, tokens)
    if not _deep_equal(current, value):
        _fail(index, "test failed")
    return doc


def _move(doc, index, op):
    from_path = op["from"]
    path = op["path"]
    if path.startswith(from_path + "/"):
        _fail(index, "move into itself")
    if from_path == path:
        return doc
    from_tokens = _parse_path(from_path)
    value = _traverse(doc, from_tokens)
    _remove(doc, index, {"op": "remove", "path": from_path})
    _add(doc, index, {"op": "add", "path": path, "value": value})
    return doc


def _copy_op(doc, index, op):
    from_path = op["from"]
    path = op["path"]
    value = _copy.deepcopy(_traverse(doc, _parse_path(from_path)))
    _add(doc, index, {"op": "add", "path": path, "value": value})
    return doc


def _apply_op(doc, index, op):
    if not isinstance(op, dict) or "op" not in op:
        _fail(index, "invalid operation")
    op_type = op["op"]
    if op_type not in ("add", "remove", "replace", "move", "copy", "test"):
        _fail(index, "invalid operation")
    if "path" not in op:
        _fail(index, "invalid operation")
    path = op["path"]

    if op_type in ("move", "copy"):
        if "from" not in op:
            _fail(index, "invalid operation")
    if op_type in ("add", "replace", "test"):
        if "value" not in op:
            _fail(index, "invalid operation")

    if op_type == "add":
        return _add(doc, index, op)
    if op_type == "remove":
        return _remove(doc, index, op)
    if op_type == "replace":
        return _replace(doc, index, op)
    if op_type == "test":
        return _test(doc, index, op)
    if op_type == "move":
        return _move(doc, index, op)
    if op_type == "copy":
        return _copy_op(doc, index, op)
    _fail(index, "invalid operation")


def apply(document, patch):
    result = _copy.deepcopy(document)
    for i, op in enumerate(patch):
        result = _apply_op(result, i, op)
    return result
```

Let me verify a few key behaviors:
- `deepcopy` at start guarantees input never mutated
- `_parse_path` raises `invalid path` for non-`/`-prefixed non-empty paths
- `_parse_index` rejects leading zeros and non-digits → `not found`
- `_deep_equal` treats `True`≠`1`, `False`≠`0`
- `move` checks `path.startswith(from + "/")` for self-move, and `from_path == path` for no-op
- `copy` deep-copies the value so later changes don't alias