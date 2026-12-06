Looking at this task, I need to implement JSON Patch with strict immutability, careful path parsing, and specific equality semantics.

Let me analyze the key requirements:
- Immutability (deep copy input, build new structure)
- JSON Pointer parsing with `~0`/`~1` decoding
- Strict equality (`True != 1`)
- Specific error reasons and `str` format

```python
import copy


class PatchError(Exception):
    def __init__(self, index, reason):
        self.index = index
        self.reason = reason
        super().__init__(f"operation {index}: {reason}")


def _is_valid_index_token(token):
    if token == "":
        return False
    if not all(c in "0123456789" for c in token):
        return False
    if len(token) > 1 and token[0] == "0":
        return False
    return True


def _parse_list_index(token, index):
    if token == "-":
        raise PatchError(index, "not found")
    if not _is_valid_index_token(token):
        raise PatchError(index, "not found")
    return int(token)


def _parse_path(path, index):
    if path == "":
        return []
    if not isinstance(path, str) or not path.startswith("/"):
        raise PatchError(index, "invalid path")
    tokens = []
    for raw in path.split("/")[1:]:
        tokens.append(raw.replace("~1", "/").replace("~0", "~"))
    return tokens


def _strict_equal(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        if not (isinstance(a, bool) and isinstance(b, bool)):
            return False
        return a == b
    if isinstance(a, dict) and isinstance(b, dict):
        if a.keys() != b.keys():
            return False
        for k in a:
            if not _strict_equal(a[k], b[k]):
                return False
        return True
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return False
        for x, y in zip(a, b):
            if not _strict_equal(x, y):
                return False
        return True
    return a == b


def _navigate(document, tokens, index):
    current = document
    for token in tokens:
        if isinstance(current, dict):
            if token not in current:
                raise PatchError(index, "not found")
            current = current[token]
        elif isinstance(current, list):
            idx = _parse_list_index(token, index)
            if idx < 0 or idx >= len(current):
                raise PatchError(index, "not found")
            current = current[idx]
        else:
            raise PatchError(index, "not found")
    return current


def _get_parent_and_key(document, tokens, index):
    parent = document
    for token in tokens[:-1]:
        if isinstance(parent, dict):
            if token not in parent:
                raise PatchError(index, "not found")
            parent = parent[token]
        elif isinstance(parent, list):
            idx = _parse_list_index(token, index)
            if idx < 0 or idx >= len(parent):
                raise PatchError(index, "not found")
            parent = parent[idx]
        else:
            raise PatchError(index, "not found")
    return parent, tokens[-1]


def _op_add(document, op, index):
    path = op["path"]
    value = op["value"]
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
            parent.insert(idx, value)
        return document
    raise PatchError(index, "not found")


def _op_remove(document, op, index):
    path = op["path"]
    tokens = _parse_path(path, index)
    if path == "":
        raise PatchError(index, "not found")
    parent, key = _get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        del parent[key]
        return document
    if isinstance(parent, list):
        idx = _parse_list_index(key, index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        del parent[idx]
        return document
    raise PatchError(index, "not found")


def _op_replace(document, op, index):
    path = op["path"]
    value = op["value"]
    tokens = _parse_path(path, index)
    if path == "":
        return value
    parent, key = _get_parent_and_key(document, tokens, index)
    if isinstance(parent, dict):
        if key not in parent:
            raise PatchError(index, "not found")
        parent[key] = value
        return document
    if isinstance(parent, list):
        idx = _parse_list_index(key, index)
        if idx < 0 or idx >= len(parent):
            raise PatchError(index, "not found")
        parent[idx] = value
        return document
    raise PatchError(index, "not found")


def _op_move(document, op, index):
    from_path = op["from"]
    path = op["path"]
    if path.startswith(from_path + "/"):
        raise PatchError(index, "move into itself")
    if from_path == path:
        return document
    from_tokens = _parse_path(from_path, index)
    value = _navigate(document, from_tokens, index)
    value = copy.deepcopy(value)
    document = _op_remove(document, {"op": "remove", "path": from_path}, index)
    return _op_add(document, {"op": "add", "path": path, "value": value}, index)


def _op_copy(document, op, index):
    from_path = op["from"]
    path = op["path"]
    from_tokens = _parse_path(from_path, index)
    value = _navigate(document, from_tokens, index)
    value = copy.deepcopy(value)
    return _op_add(document, {"op": "add", "path": path, "value": value}, index)


def _op_test(document, op, index):
    path = op["path"]
    value = op["value"]
    tokens = _parse_path(path, index)
    if path == "":
        target = document
    else:
        target = _navigate(document, tokens, index)
    if not _strict_equal(target, value):
        raise PatchError(index, "test failed")
    return document


def apply(document, patch):
    doc = copy.deepcopy(document)
    for index, op in enumerate(patch):
        if not isinstance(op, dict) or "op" not in op:
            raise PatchError(index, "invalid operation")
        op_type = op["op"]
        if op_type == "add":
            if "path" not in op or "value" not in op:
                raise PatchError(index, "invalid operation")
            doc = _op_add(doc, op, index)
        elif op_type == "remove":
            if "path" not in op:
                raise PatchError(index, "invalid operation")
            doc = _op_remove(doc, op, index)
        elif op_type == "replace":
            if "path" not in op or "value" not in op:
                raise PatchError(index, "invalid operation")
            doc = _op_replace(doc, op, index)
        elif op_type == "move":
            if "path" not in op or "from" not in op:
                raise PatchError(index, "invalid operation")
            doc = _op_move(doc, op, index)
        elif op_type == "copy":
            if "path" not in op or "from" not in op:
                raise PatchError(index, "invalid operation")
            doc = _op_copy(doc, op, index)
        elif op_type == "test":
            if "path" not in op or "value" not in op:
                raise PatchError(index, "invalid operation")
            doc = _op_test(doc, op, index)
        else:
            raise PatchError(index, "invalid operation")
    return doc
```