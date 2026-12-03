The tests failed:
```
ite_test.py:18: AssertionError
___________________ SatelliteTest.test_tree_with_many_items ____________________

self = <satellite_test.SatelliteTest testMethod=test_tree_with_many_items>

    def test_tree_with_many_items(self):
        preorder = ["a", "i", "x", "f", "r"]
        inorder = ["i", "a", "f", "x", "r"]
    
        expected = {
            "v": "a",
            "l": {"v": "i", "l": {}, "r": {}},
            "r": {
                "v": "x",
                "l": {"v": "f", "l": {}, "r": {}},
                "r": {"v": "r", "l": {}, "r": {}},
            },
        }
>       self.assertEqual(tree_from_traversals(preorder, inorder), expected)
E       AssertionError: {'v':[22 chars]'l': None, 'r': None}, 'r': {'v': 'x', 'l': {'[66 chars]ne}}} != {'v':[22 chars]'l': {}, 'r': {}}, 'r': {'v': 'x', 'l': {'v': [54 chars]{}}}}
E       - {'l': {'l': None, 'r': None, 'v': 'i'},
E       ?             ^^^^       ^^^^
E       
E       + {'l': {'l': {}, 'r': {}, 'v': 'i'},
E       ?             ^^       ^^
E       
E       -  'r': {'l': {'l': None, 'r': None, 'v': 'f'},
E       ?                   ^^^^       ^^^^
E       
E       +  'r': {'l': {'l': {}, 'r': {}, 'v': 'f'},
E       ?                   ^^       ^^
E       
E       -        'r': {'l': None, 'r': None, 'v': 'r'},
E       ?                   ^^^^       ^^^^
E       
E       +        'r': {'l': {}, 'r': {}, 'v': 'r'},
E       ?                   ^^       ^^
E       
E                'v': 'x'},
E          'v': 'a'}

satellite_test.py:40: AssertionError
_________________ SatelliteTest.test_tree_with_many_more_items _________________

self = <satellite_test.SatelliteTest testMethod=test_tree_with_many_more_items>

    def test_tree_with_many_more_items(self):
        preorder = ["a", "b", "d", "g", "h", "c", "e", "f", "i"]
        inorder = ["g", "d", "h", "b", "a", "e", "c", "i", "f"]
    
        expected = {
            "v": "a",
            "l": {
                "v": "b",
                "l": {
                    "v": "d",
                    "l": {"v": "g", "l": {}, "r": {}},
                    "r": {"v": "h", "l": {}, "r": {}},
                },
                "r": {},
            },
            "r": {
                "v": "c",
                "l": {"v": "e", "l": {}, "r": {}},
                "r": {"v": "f", "l": {"v": "i", "l": {}, "r": {}}, "r": {}},
            },
        }
>       self.assertEqual(tree_from_traversals(preorder, inorder), expected)
E       AssertionError: {'v':[54 chars]'l': None, 'r': None}, 'r': {'v': 'h', 'l': No[146 chars]ne}}} != {'v':[54 chars]'l': {}, 'r': {}}, 'r': {'v': 'h', 'l': {}, 'r[126 chars]{}}}}
E       Diff is 959 characters long. Set self.maxDiff to None to see it.

satellite_test.py:122: AssertionError
____________________ SatelliteTest.test_tree_with_one_item _____________________

self = <satellite_test.SatelliteTest testMethod=test_tree_with_one_item>

    def test_tree_with_one_item(self):
        preorder = ["a"]
        inorder = ["a"]
    
        expected = {"v": "a", "l": {}, "r": {}}
>       self.assertEqual(tree_from_traversals(preorder, inorder), expected)
E       AssertionError: {'v': 'a', 'l': None, 'r': None} != {'v': 'a', 'l': {}, 'r': {}}
E       - {'l': None, 'r': None, 'v': 'a'}
E       ?       ^^^^       ^^^^
E       
E       + {'l': {}, 'r': {}, 'v': 'a'}
E       ?       ^^       ^^

satellite_test.py:25: AssertionError
=========================== short test summary info ============================
FAILED satellite_test.py::SatelliteTest::test_a_degenerate_binary_tree - Asse...
FAILED satellite_test.py::SatelliteTest::test_another_degenerate_binary_tree
FAILED satellite_test.py::SatelliteTest::test_empty_tree - AssertionError: No...
FAILED satellite_test.py::SatelliteTest::test_tree_with_many_items - Assertio...
FAILED satellite_test.py::SatelliteTest::test_tree_with_many_more_items - Ass...
FAILED satellite_test.py::SatelliteTest::test_tree_with_one_item - AssertionE...
6 failed, 3 passed in 0.02s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.