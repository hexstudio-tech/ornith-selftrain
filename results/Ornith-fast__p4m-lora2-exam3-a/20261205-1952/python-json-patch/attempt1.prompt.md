# Task

# JSON Patch

Implement `apply(document, patch)` in `json_patch.py`: it applies a list of operations to a JSON-like value (dicts,
lists, strings, numbers, booleans, `None`) and returns the new value. **The input document must not be changed**, not even
when an error happens halfway.

## Paths

A path is a JSON Pointer: `""` is the whole document; otherwise it is `/` followed by tokens separated by `/`, where `~1`
means `/` and `~0` means `~` (in this order: `~01` is `~1`). In a dict a token is a key; in a list it is an index written
in decimal without leading zeros (`0` itself is fine), or `-` meaning "after the last element" (only allowed where the
operation adds something). A path that does not start with `/` (and is not empty) is invalid.

## Operations

Each operation is a dict with `op` and `path` (and `value` or `from`):

- `add`: in a dict, sets the key (replacing an existing value); in a list, inserts before the index (`len(list)` and `-`
  append); with path `""`, replaces the whole document;
- `remove`: the target must exist;
- `replace`: the target must exist; its value becomes `value`;
- `move`: removes the value at `from` and adds it at `path`; `path` may not be inside `from` (a path is inside another if
  it starts with it followed by `/`); moving to the same path does nothing;
- `copy`: adds a copy of the value at `from` at `path`; later changes to one must not affect the other;
- `test`: the value at `path` must be equal to `value` (with `==`, but `True` is not equal to `1`, `False` is not equal to
  `0`, and the same holds inside lists and dicts).

Operations are applied in order. Any problem raises `PatchError` with attributes `index` (the position of the operation in
the patch) and `reason`, one of: `invalid operation` (unknown `op`, or a missing `path`, `value` or `from`), `invalid
path`, `not found` (the target or its parent does not exist, an index is out of range or not written as described above, or
the parent is not a list or a dict), `test failed`, `move into itself`. `str(error)` is `operation INDEX: REASON`.


# Editable files

json_patch.py
```
class PatchError(Exception):
    pass


def apply(document, patch):
    pass
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.