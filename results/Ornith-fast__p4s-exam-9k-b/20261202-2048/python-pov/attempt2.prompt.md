The tests failed:
```
 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
pov_test.py:173: in assertTreeEquals
    self.assertEqual(result, expected, "{} != {}".format(result, expected))
E   AssertionError: <pov.Tree object at 0x7ff09137ec30> != <pov.Tree object at 0x7ff09137edb0> : {"parent": [{"a": []}, {"b": []}, {"c": []}]} != {"x": [{"parent": [{"a": []}, {"b": []}, {"c": []}]}]}
_________ PovTest.test_can_reroot_a_tree_with_a_parent_and_one_sibling _________

self = <pov_test.PovTest testMethod=test_can_reroot_a_tree_with_a_parent_and_one_sibling>

    def test_can_reroot_a_tree_with_a_parent_and_one_sibling(self):
        tree = Tree("parent", [Tree("x"), Tree("sibling")])
        expected = Tree("x", [Tree("parent", [Tree("sibling")])])
>       self.assertTreeEquals(tree.from_pov("x"), expected)

pov_test.py:21: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
pov_test.py:173: in assertTreeEquals
    self.assertEqual(result, expected, "{} != {}".format(result, expected))
E   AssertionError: <pov.Tree object at 0x7ff09137f830> != <pov.Tree object at 0x7ff09137f8f0> : {"parent": [{"sibling": []}]} != {"x": [{"parent": [{"sibling": []}]}]}
______ PovTest.test_can_reroot_a_tree_with_new_root_deeply_nested_in_tree ______

self = <pov_test.PovTest testMethod=test_can_reroot_a_tree_with_new_root_deeply_nested_in_tree>

    def test_can_reroot_a_tree_with_new_root_deeply_nested_in_tree(self):
        tree = Tree(
            "level-0",
            [Tree("level-1", [Tree("level-2", [Tree("level-3", [Tree("x")])])])],
        )
        expected = Tree(
            "x",
            [Tree("level-3", [Tree("level-2", [Tree("level-1", [Tree("level-0")])])])],
        )
>       self.assertTreeEquals(tree.from_pov("x"), expected)

pov_test.py:37: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
pov_test.py:173: in assertTreeEquals
    self.assertEqual(result, expected, "{} != {}".format(result, expected))
E   AssertionError: <pov.Tree object at 0x7ff09137f290> != <pov.Tree object at 0x7ff09137f4d0> : {"level-0": []} != {"x": [{"level-3": [{"level-2": [{"level-1": [{"level-0": []}]}]}]}]}
__ PovTest.test_moves_children_of_the_new_root_to_same_level_as_former_parent __

self = <pov_test.PovTest testMethod=test_moves_children_of_the_new_root_to_same_level_as_former_parent>

    def test_moves_children_of_the_new_root_to_same_level_as_former_parent(self):
        tree = Tree("parent", [Tree("x", [Tree("kid-0"), Tree("kid-1")])])
        expected = Tree("x", [Tree("kid-0"), Tree("kid-1"), Tree("parent")])
>       self.assertTreeEquals(tree.from_pov("x"), expected)

pov_test.py:42: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
pov_test.py:173: in assertTreeEquals
    self.assertEqual(result, expected, "{} != {}".format(result, expected))
E   AssertionError: <pov.Tree object at 0x7ff09137f710> != <pov.Tree object at 0x7ff09137f7d0> : {"parent": []} != {"x": [{"kid-0": []}, {"kid-1": []}, {"parent": []}]}
=========================== short test summary info ============================
FAILED pov_test.py::PovTest::test_can_find_path_from_nodes_other_than_x - Ass...
FAILED pov_test.py::PovTest::test_can_find_path_not_involving_root - ValueErr...
FAILED pov_test.py::PovTest::test_can_find_path_to_cousin - AssertionError: L...
FAILED pov_test.py::PovTest::test_can_find_path_to_parent - AssertionError: L...
FAILED pov_test.py::PovTest::test_can_find_path_to_sibling - AssertionError: ...
FAILED pov_test.py::PovTest::test_can_reroot_a_complex_tree_with_cousins - As...
FAILED pov_test.py::PovTest::test_can_reroot_a_tree_with_a_parent_and_many_siblings
FAILED pov_test.py::PovTest::test_can_reroot_a_tree_with_a_parent_and_one_sibling
FAILED pov_test.py::PovTest::test_can_reroot_a_tree_with_new_root_deeply_nested_in_tree
FAILED pov_test.py::PovTest::test_moves_children_of_the_new_root_to_same_level_as_former_parent
10 failed, 5 passed in 0.03s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.