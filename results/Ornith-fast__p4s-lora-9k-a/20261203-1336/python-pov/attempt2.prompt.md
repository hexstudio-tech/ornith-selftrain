The tests failed:
```
 self.assertRaises(ValueError) as err:
>           tree.from_pov("nonexistent")

pov_test.py:96: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
pov.py:37: in from_pov
    adjacency = self._build_adjacency()
                ^^^^^^^^^^^^^^^^^^^^^^^
pov.py:33: in _build_adjacency
    add_node(self)
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

    def add_node(node):
        if node.label not in adjacency:
            adjacency[node.label] = []
        for child in node.children:
            adjacency[node.label].append(child.label)
>           adjacency[child.label].append(node.label)
            ^^^^^^^^^^^^^^^^^^^^^^
E           KeyError: 'x'

pov.py:30: KeyError
_______ PovTest.test_errors_if_target_does_not_exist_in_a_singleton_tree _______

self = <pov_test.PovTest testMethod=test_errors_if_target_does_not_exist_in_a_singleton_tree>

    def test_errors_if_target_does_not_exist_in_a_singleton_tree(self):
        tree = Tree("x")
        with self.assertRaises(ValueError) as err:
            tree.from_pov("nonexistent")
        self.assertEqual(type(err.exception), ValueError)
>       self.assertEqual(err.exception.args[0], "Tree could not be reoriented")
E       AssertionError: 'Tree cannot be reoriented: nonexistent not found in tree' != 'Tree could not be reoriented'
E       - Tree cannot be reoriented: nonexistent not found in tree
E       + Tree could not be reoriented

pov_test.py:84: AssertionError
__ PovTest.test_moves_children_of_the_new_root_to_same_level_as_former_parent __

self = <pov_test.PovTest testMethod=test_moves_children_of_the_new_root_to_same_level_as_former_parent>

    def test_moves_children_of_the_new_root_to_same_level_as_former_parent(self):
        tree = Tree("parent", [Tree("x", [Tree("kid-0"), Tree("kid-1")])])
        expected = Tree("x", [Tree("kid-0"), Tree("kid-1"), Tree("parent")])
>       self.assertTreeEquals(tree.from_pov("x"), expected)
                              ^^^^^^^^^^^^^^^^^^

pov_test.py:42: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
pov.py:37: in from_pov
    adjacency = self._build_adjacency()
                ^^^^^^^^^^^^^^^^^^^^^^^
pov.py:33: in _build_adjacency
    add_node(self)
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

node = <pov.Tree object at 0x7ffbe543cf50>

    def add_node(node):
        if node.label not in adjacency:
            adjacency[node.label] = []
        for child in node.children:
            adjacency[node.label].append(child.label)
>           adjacency[child.label].append(node.label)
            ^^^^^^^^^^^^^^^^^^^^^^
E           KeyError: 'x'

pov.py:30: KeyError
=========================== short test summary info ============================
FAILED pov_test.py::PovTest::test_can_find_path_from_nodes_other_than_x - Key...
FAILED pov_test.py::PovTest::test_can_find_path_not_involving_root - KeyError...
FAILED pov_test.py::PovTest::test_can_find_path_to_cousin - KeyError: 'parent'
FAILED pov_test.py::PovTest::test_can_find_path_to_parent - KeyError: 'x'
FAILED pov_test.py::PovTest::test_can_find_path_to_sibling - KeyError: 'a'
FAILED pov_test.py::PovTest::test_can_reroot_a_complex_tree_with_cousins - Ke...
FAILED pov_test.py::PovTest::test_can_reroot_a_tree_with_a_parent_and_many_siblings
FAILED pov_test.py::PovTest::test_can_reroot_a_tree_with_a_parent_and_one_sibling
FAILED pov_test.py::PovTest::test_can_reroot_a_tree_with_new_root_deeply_nested_in_tree
FAILED pov_test.py::PovTest::test_errors_if_destination_does_not_exist - KeyE...
FAILED pov_test.py::PovTest::test_errors_if_source_does_not_exist - KeyError:...
FAILED pov_test.py::PovTest::test_errors_if_target_does_not_exist_in_a_large_tree
FAILED pov_test.py::PovTest::test_errors_if_target_does_not_exist_in_a_singleton_tree
FAILED pov_test.py::PovTest::test_moves_children_of_the_new_root_to_same_level_as_former_parent
14 failed, 1 passed in 0.06s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.