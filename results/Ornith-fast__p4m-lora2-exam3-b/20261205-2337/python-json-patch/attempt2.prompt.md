The tests failed:
```
....F.F..                                                                [100%]
=================================== FAILURES ===================================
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

patch = [{'op': 'add', 'path': '/a/b/4', 'value': 1}], index = 0
reason = 'not found'
doc = {'a': {'b': [1, 2, 3], 'c': None}, 'x/y': 1, 'm~n': 2, '': 3, ...}

    def fails(patch, index, reason, doc=None):
        doc = copy.deepcopy(DOC) if doc is None else doc
        before = copy.deepcopy(doc)
>       with pytest.raises(PatchError) as e:
             ^^^^^^^^^^^^^^^^^^^^^^^^^
E       Failed: DID NOT RAISE PatchError

json_patch_test.py:21: Failed
=========================== short test summary info ============================
FAILED json_patch_test.py::test_values_are_not_shared_with_the_patch - Assert...
FAILED json_patch_test.py::test_not_found - Failed: DID NOT RAISE PatchError
2 failed, 7 passed in 0.02s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.