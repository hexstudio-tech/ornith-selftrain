The tests failed:
```
 _apply_op
    return _remove(doc, index, op)
           ^^^^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

doc = {'a': {'b': [1, 2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}
index = 0, op = {'op': 'remove', 'path': '/nope'}

    def _remove(doc, index, op):
        path = op["path"]
        tokens = _parse_path(path)
        if len(tokens) == 0:
            return None
        parent, last = _parent_and_last(doc, tokens)
        if isinstance(parent, dict):
            if last not in parent:
>               raise PatchError("not found")
                      ^^^^^^^^^^^^^^^^^^^^^^^
E               TypeError: PatchError.__init__() missing 1 required positional argument: 'reason'

json_patch.py:112: TypeError
________________________ test_bad_operations_and_paths _________________________

    def test_bad_operations_and_paths():
        fails([{"op": "nope", "path": "/a"}], 0, "invalid operation")
        fails([{"path": "/a"}], 0, "invalid operation")
        fails([{"op": "add", "path": "/a"}], 0, "invalid operation")
        fails([{"op": "remove"}], 0, "invalid operation")
        fails([{"op": "move", "path": "/a"}], 0, "invalid operation")
>       fails([{"op": "add", "path": "a", "value": 1}], 0, "invalid path")

json_patch_test.py:100: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
json_patch_test.py:22: in fails
    apply(doc, patch)
json_patch.py:212: in apply
    result = _apply_op(result, i, op)
             ^^^^^^^^^^^^^^^^^^^^^^^^
json_patch.py:195: in _apply_op
    return _add(doc, index, op)
           ^^^^^^^^^^^^^^^^^^^^
json_patch.py:85: in _add
    tokens = _parse_path(path)
             ^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

path = 'a'

    def _parse_path(path):
        if path == "":
            return []
        if not isinstance(path, str) or not path.startswith("/"):
>           raise PatchError("invalid path")
                  ^^^^^^^^^^^^^^^^^^^^^^^^^^
E           TypeError: PatchError.__init__() missing 1 required positional argument: 'reason'

json_patch.py:40: TypeError
_____________ test_errors_report_the_operation_and_keep_the_input ______________

    def test_errors_report_the_operation_and_keep_the_input():
        patch = [{"op": "add", "path": "/new", "value": 1}, {"op": "remove", "path": "/a/b/0"}, {"op": "remove", "path": "/gone"}]
>       fails(patch, 2, "not found")

json_patch_test.py:108: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
json_patch_test.py:22: in fails
    apply(doc, patch)
json_patch.py:212: in apply
    result = _apply_op(result, i, op)
             ^^^^^^^^^^^^^^^^^^^^^^^^
json_patch.py:197: in _apply_op
    return _remove(doc, index, op)
           ^^^^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

doc = {'a': {'b': [2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}, index = 2
op = {'op': 'remove', 'path': '/gone'}

    def _remove(doc, index, op):
        path = op["path"]
        tokens = _parse_path(path)
        if len(tokens) == 0:
            return None
        parent, last = _parent_and_last(doc, tokens)
        if isinstance(parent, dict):
            if last not in parent:
>               raise PatchError("not found")
                      ^^^^^^^^^^^^^^^^^^^^^^^
E               TypeError: PatchError.__init__() missing 1 required positional argument: 'reason'

json_patch.py:112: TypeError
=========================== short test summary info ============================
FAILED json_patch_test.py::test_values_are_not_shared_with_the_patch - Assert...
FAILED json_patch_test.py::test_not_found - TypeError: PatchError.__init__() ...
FAILED json_patch_test.py::test_bad_operations_and_paths - TypeError: PatchEr...
FAILED json_patch_test.py::test_errors_report_the_operation_and_keep_the_input
4 failed, 5 passed in 0.04s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.