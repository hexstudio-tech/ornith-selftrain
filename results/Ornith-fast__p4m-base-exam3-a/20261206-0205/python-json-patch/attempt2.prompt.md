The tests failed:
```
current, index)
        if isinstance(parent, dict):
            parent[key] = value
        elif isinstance(parent, list):
            if key is None:
                key = len(parent)
>           parent.insert(key, value)
E           TypeError: 'str' object cannot be interpreted as an integer

json_patch.py:95: TypeError
______________________________ test_move_and_copy ______________________________

    def test_move_and_copy():
        out = run([{"op": "move", "from": "/a/b", "path": "/b"}])
>       assert out["b"] == [1, 2, 3] and "b" not in out["a"]
E       AssertionError: assert ({'a': {'c': N...2, '': 3, ...} == [1, 2, 3]
E         
E         Use -v to get more diff)

json_patch_test.py:54: AssertionError
__________________ test_values_are_not_shared_with_the_patch ___________________

    def test_values_are_not_shared_with_the_patch():
        value = {"deep": [1]}
        out = run([{"op": "add", "path": "/v", "value": value}])
        out["v"]["deep"].append(2)
>       assert value == {"deep": [1]}
E       AssertionError: assert {'deep': [1, 2]} == {'deep': [1]}
E         
E         Differing items:
E         {'deep': [1, 2]} != {'deep': [1]}
E         Use -v to get more diff

json_patch_test.py:66: AssertionError
________________________________ test_not_found ________________________________

    def test_not_found():
        fails([{"op": "remove", "path": "/nope"}], 0, "not found")
        fails([{"op": "replace", "path": "/a/b/3", "value": 1}], 0, "not found")
>       fails([{"op": "add", "path": "/a/b/4", "value": 1}], 0, "not found")

json_patch_test.py:83: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
json_patch_test.py:22: in fails
    apply(doc, patch)
json_patch.py:224: in apply
    current = _do_add(current, tokens, value, index)
              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

current = {'a': {'b': [1, 2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}
tokens = ['a', 'b', '4'], value = 1, index = 0

    def _do_add(current, tokens, value, index):
        if not tokens:
            return value
        parent, key = _parent_of(tokens, current, index)
        if isinstance(parent, dict):
            parent[key] = value
        elif isinstance(parent, list):
            if key is None:
                key = len(parent)
>           parent.insert(key, value)
E           TypeError: 'str' object cannot be interpreted as an integer

json_patch.py:95: TypeError
________________________ test_bad_operations_and_paths _________________________

    def test_bad_operations_and_paths():
        fails([{"op": "nope", "path": "/a"}], 0, "invalid operation")
        fails([{"path": "/a"}], 0, "invalid operation")
        fails([{"op": "add", "path": "/a"}], 0, "invalid operation")
        fails([{"op": "remove"}], 0, "invalid operation")
        fails([{"op": "move", "path": "/a"}], 0, "invalid operation")
        fails([{"op": "add", "path": "a", "value": 1}], 0, "invalid path")
        fails([{"op": "copy", "from": "a/b", "path": "/k"}], 0, "invalid path")
        fails([{"op": "move", "from": "/a", "path": "/a/b/0"}], 0, "move into itself")
>       assert run([{"op": "move", "from": "/a/b", "path": "/a/bb"}])["a"]["bb"] == [1, 2, 3]
E       AssertionError: assert {'a': {'c': N...2, '': 3, ...} == [1, 2, 3]
E         
E         Use -v to get more diff

json_patch_test.py:103: AssertionError
=========================== short test summary info ============================
FAILED json_patch_test.py::test_add - TypeError: 'str' object cannot be inter...
FAILED json_patch_test.py::test_move_and_copy - AssertionError: assert ({'a':...
FAILED json_patch_test.py::test_values_are_not_shared_with_the_patch - Assert...
FAILED json_patch_test.py::test_not_found - TypeError: 'str' object cannot be...
FAILED json_patch_test.py::test_bad_operations_and_paths - AssertionError: as...
5 failed, 4 passed in 0.04s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.