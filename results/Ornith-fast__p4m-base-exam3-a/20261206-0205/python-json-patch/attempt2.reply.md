Looking at the failures, I can identify three bugs:

1. **`TypeError: 'str' object cannot be interpreted as an integer`**: `_parent_of` returns the raw string token as `key`, but `_do_add` doesn't parse it as an index for lists (and doesn't validate range).
2. **`test_move_and_copy` / `test_bad_operations_and_paths`**: `_do_remove` returns `current` instead of the removed value, so `move` re-inserts the wrong object.
3. **`test_values_are_not_shared_with_the_patch`**: values from the patch must be deep-copied so external mutations don't affect the patch.

Let me fix all of these:

json_patch.py
```python
import copy
import re


class PatchError(Exception):
    def __init__(self, index, reason):
        self.index = index
        self.reason = reason
        super().__init__(self._format())

    def _format(self):
        return "operation %d: %s" % (self.index, self.reason)

    def __str__(self):
        return "operation %d: %s" % (self.index, self.reason)


_OPS = ("add", "remove", "replace", "move", "copy", "test")

_INDEX_RE = re.compile(r'0|[1-9][0-9]*')


def _values_equal(a, b):
    # Distinguish bool from int/float, and recurse into containers.
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if a.keys() != b.keys():
            return False
        return all(_values_equal(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        return all(_values_equal(x, y) for x, y in zip(a, b))
    return a == b


def _parse_path(path, index):
    if not isinstance(path, str):
        raise PatchError(index, "invalid path")
    if path == "":
        return []
    if not path.startswith("/"):
        raise PatchError(index, "invalid path")
    tokens = []
    for tok in path.split("/")[1:]:
        tokens.append(tok.replace("~1", "/").replace("~0", "~"))
    return tokens


def _parse_index(token, allow_dash, index):
    if token == "-":
        if not allow_dash:
            raise PatchError(index, "not found")
        return None  # sentinel: append position
    if not _INDEX_RE.fullmatch(token):
        raise PatchError(index, "not found")
    return int(token)


def _get_item(container, token, index):
    if isinstance(container, dict):
        if token not in container:
            raise PatchError(index, "not found")
        return container[token]
    if isinstance(container, list):
        idx = _parse_index(token, allow_dash=False, index=index)
        if idx < 0 or idx >= len(container):
            raise PatchError(index, "not found")
        return container[idx]
    raise PatchError(index, "not found")


def _parent_of(tokens, container, index):
    if not tokens:
        return None, None  # whole-document target
    parent = container
    for tok in tokens[:-1]:
        parent = _get_item(parent, tok, index)
    return parent, tokens[-1]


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


def _do_replace(current, tokens, value, index):
    value = copy.deepcopy(value)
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


def _do_test(current, tokens, value, index):
    if not tokens:
        if not _values_equal(current, value):
            raise PatchError(index, "test failed")
        return current
    parent = current
    for tok in tokens[:-1]:
        parent = _get_item(parent, tok, index)
    last = tokens[-1]
    if isinstance(parent, dict):
        if last not in parent:
            raise PatchError(index, "test failed")
        target = parent[last]
    elif isinstance(parent, list):
        idx = _parse_index(last, allow_dash=False, index=index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "test failed")
        target = parent[idx]
    else:
        raise PatchError(index, "test failed")
    if not _values_equal(target, value):
        raise PatchError(index, "test failed")
    return current


def _is_inside(path_tokens, candidate_tokens):
    # candidate is inside path if path is a (non-equal) prefix of candidate.
    if len(path_tokens) >= len(candidate_tokens):
        return False
    return path_tokens == candidate_tokens[:len(path_tokens)]


def _do_move(current, from_tokens, to_tokens, index):
    if _is_inside(from_tokens, to_tokens):
        raise PatchError(index, "move into itself")
    if from_tokens == to_tokens:
        return current
    value = _do_remove(current, from_tokens, index)
    return _do_add(current, to_tokens, value, index)


def _do_copy(current, from_tokens, to_tokens, index):
    if not from_tokens:
        value = current
    else:
        parent = current
        for tok in from_tokens[:-1]:
            parent = _get_item(parent, tok, index)
        last = from_tokens[-1]
        if isinstance(parent, dict):
            if last not in parent:
                raise PatchError(index, "not found")
            value = parent[last]
        elif isinstance(parent, list):
            idx = _parse_index(last, allow_dash=False, index=index)
            if idx < 0 or idx >= len(parent):
                raise PatchError(index, "not found")
            value = parent[idx]
        else:
            raise PatchError(index, "not found")
    return _do_add(current, to_tokens, copy.deepcopy(value), index)


def apply(document, patch):
    current = copy.deepcopy(document)
    for index, op in enumerate(patch):
        op_type = op.get("op")
        if op_type not in _OPS:
            raise PatchError(index, "invalid operation")
        if "path" not in op:
            raise PatchError(index, "invalid operation")
        path = op["path"]
        tokens = _parse_path(path, index)

        if op_type in ("add", "replace", "test"):
            if "value" not in op:
                raise PatchError(index, "invalid operation")
            value = op["value"]
        elif op_type in ("move", "copy"):
            if "from" not in op:
                raise PatchError(index, "invalid operation")
            from_tokens = _parse_path(op["from"], index)

        if op_type == "add":
            current = _do_add(current, tokens, value, index)
        elif op_type == "remove":
            current = _do_remove(current, tokens, index)
        elif op_type == "replace":
            current = _do_replace(current, tokens, value, index)
        elif op_type == "test":
            current = _do_test(current, tokens, value, index)
        elif op_type == "move":
            current = _do_move(current, from_tokens, tokens, index)
        elif op_type == "copy":
            current = _do_copy(current, from_tokens, tokens, index)
    return current
```