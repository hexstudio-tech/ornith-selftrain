import copy

import pytest

from json_patch import PatchError, apply

DOC = {"a": {"b": [1, 2, 3], "c": None}, "x/y": 1, "m~n": 2, "": 3, "flag": True}


def run(patch, doc=None):
    doc = copy.deepcopy(DOC) if doc is None else doc
    before = copy.deepcopy(doc)
    out = apply(doc, patch)
    assert doc == before, "the input changed"
    return out


def fails(patch, index, reason, doc=None):
    doc = copy.deepcopy(DOC) if doc is None else doc
    before = copy.deepcopy(doc)
    with pytest.raises(PatchError) as e:
        apply(doc, patch)
    assert (e.value.index, e.value.reason) == (index, reason)
    assert str(e.value) == f"operation {index}: {reason}"
    assert doc == before, "the input changed"


def test_add():
    assert run([{"op": "add", "path": "/a/d", "value": 4}])["a"]["d"] == 4
    assert run([{"op": "add", "path": "/a/b/1", "value": 9}])["a"]["b"] == [1, 9, 2, 3]
    assert run([{"op": "add", "path": "/a/b/3", "value": 9}])["a"]["b"] == [1, 2, 3, 9]
    assert run([{"op": "add", "path": "/a/b/-", "value": 9}])["a"]["b"] == [1, 2, 3, 9]
    assert run([{"op": "add", "path": "/a/c", "value": [1]}])["a"]["c"] == [1]
    assert run([{"op": "add", "path": "", "value": [5]}]) == [5]
    assert run([{"op": "add", "path": "/", "value": 0}])[""] == 0


def test_escaped_tokens():
    assert run([{"op": "replace", "path": "/x~1y", "value": 5}])["x/y"] == 5
    assert run([{"op": "replace", "path": "/m~0n", "value": 5}])["m~n"] == 5
    assert run([{"op": "add", "path": "/~01", "value": 1}])["~1"] == 1


def test_remove_and_replace():
    out = run([{"op": "remove", "path": "/a/b/0"}, {"op": "remove", "path": "/flag"}])
    assert out["a"]["b"] == [2, 3] and "flag" not in out
    out = run([{"op": "replace", "path": "/a/b/2", "value": "z"}, {"op": "replace", "path": "/a/c", "value": {}}])
    assert out["a"] == {"b": [1, 2, "z"], "c": {}}
    assert run([{"op": "replace", "path": "", "value": 1}]) == 1


def test_move_and_copy():
    out = run([{"op": "move", "from": "/a/b", "path": "/b"}])
    assert out["b"] == [1, 2, 3] and "b" not in out["a"]
    assert run([{"op": "move", "from": "/a/b/0", "path": "/a/b/-"}])["a"]["b"] == [2, 3, 1]
    assert run([{"op": "move", "from": "/a/b/2", "path": "/a/b/0"}])["a"]["b"] == [3, 1, 2]
    assert run([{"op": "move", "from": "/a", "path": "/a"}]) == DOC
    out = run([{"op": "copy", "from": "/a/b", "path": "/k"}, {"op": "add", "path": "/k/-", "value": 4}])
    assert out["a"]["b"] == [1, 2, 3] and out["k"] == [1, 2, 3, 4]


def test_values_are_not_shared_with_the_patch():
    value = {"deep": [1]}
    out = run([{"op": "add", "path": "/v", "value": value}])
    out["v"]["deep"].append(2)
    assert value == {"deep": [1]}


def test_test_operation():
    assert run([{"op": "test", "path": "/a/b", "value": [1, 2, 3]}]) == DOC
    assert run([{"op": "test", "path": "/a/c", "value": None}]) == DOC
    assert run([{"op": "test", "path": "", "value": copy.deepcopy(DOC)}]) == DOC
    fails([{"op": "test", "path": "/flag", "value": 1}], 0, "test failed")
    fails([{"op": "test", "path": "/a/b", "value": [True, 2, 3]}], 0, "test failed")
    fails([{"op": "test", "path": "/a/c", "value": False}], 0, "test failed")
    fails([{"op": "test", "path": "/x~1y", "value": "1"}], 0, "test failed")
    assert run([{"op": "test", "path": "/x~1y", "value": 1.0}]) == DOC


def test_not_found():
    fails([{"op": "remove", "path": "/nope"}], 0, "not found")
    fails([{"op": "replace", "path": "/a/b/3", "value": 1}], 0, "not found")
    fails([{"op": "add", "path": "/a/b/4", "value": 1}], 0, "not found")
    fails([{"op": "add", "path": "/a/b/01", "value": 1}], 0, "not found")
    fails([{"op": "add", "path": "/a/b/-1", "value": 1}], 0, "not found")
    fails([{"op": "remove", "path": "/a/b/-"}], 0, "not found")
    fails([{"op": "add", "path": "/q/r", "value": 1}], 0, "not found")
    fails([{"op": "add", "path": "/flag/x", "value": 1}], 0, "not found")
    fails([{"op": "test", "path": "/a/c/x", "value": 1}], 0, "not found")
    fails([{"op": "copy", "from": "/zz", "path": "/k"}], 0, "not found")
    fails([{"op": "remove", "path": ""}], 0, "not found")


def test_bad_operations_and_paths():
    fails([{"op": "nope", "path": "/a"}], 0, "invalid operation")
    fails([{"path": "/a"}], 0, "invalid operation")
    fails([{"op": "add", "path": "/a"}], 0, "invalid operation")
    fails([{"op": "remove"}], 0, "invalid operation")
    fails([{"op": "move", "path": "/a"}], 0, "invalid operation")
    fails([{"op": "add", "path": "a", "value": 1}], 0, "invalid path")
    fails([{"op": "copy", "from": "a/b", "path": "/k"}], 0, "invalid path")
    fails([{"op": "move", "from": "/a", "path": "/a/b/0"}], 0, "move into itself")
    assert run([{"op": "move", "from": "/a/b", "path": "/a/bb"}])["a"]["bb"] == [1, 2, 3]


def test_errors_report_the_operation_and_keep_the_input():
    patch = [{"op": "add", "path": "/new", "value": 1}, {"op": "remove", "path": "/a/b/0"}, {"op": "remove", "path": "/gone"}]
    fails(patch, 2, "not found")
    fails([{"op": "replace", "path": "/a/b/0", "value": 7}, {"op": "test", "path": "/a/b/0", "value": 1}], 1, "test failed")
