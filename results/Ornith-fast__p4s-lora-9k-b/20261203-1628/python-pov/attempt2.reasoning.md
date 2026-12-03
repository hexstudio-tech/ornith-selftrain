The tests expect specific error messages:
1. `test_errors_if_destination_does_not_exist`: expects `"No path found"` when destination doesn't exist
2. `test_errors_if_source_does_not_exist`: expects `"Tree could not be reoriented"` when source doesn't exist

Let me look at the test cases more carefully.

For `test_errors_if_destination_does_not_exist`:
```python
tree.path_to("x", "nonexistent")
```
Expected: `"No path found"`

For `test_errors_if_source_does_not_exist`:
```python
tree.path_to("nonexistent", "x")
```
Expected: `"Tree could not be reoriented"`

So the logic is:
- If the source node doesn't exist → `"Tree could not be reoriented"`
- If the destination node doesn't exist → `"No path found"`

Let me update the `path_to` method accordingly.

The current code:
```python
def path_to(self, from_node, to_node):
    adjacency = self._build_adjacency()
    if from_node not in adjacency or to_node not in adjacency:
        raise ValueError("No path found between nodes")
    ...
```

I need to change this to:
```python
def path_to(self, from_node, to_node):
    adjacency = self._build_adjacency()
    if from_node not in adjacency:
        raise ValueError("Tree could not be reoriented")
    if to_node not in adjacency:
        raise ValueError("No path found")
    ...
```

Wait, let me reconsider. The test for source expects `"Tree could not be reoriented"`. Let me check the messages again.

`test_errors_if_destination_does_not_exist`: `path_to("x", "nonexistent")` → expects `"No path found"`
`test_errors_if_source_does_not_exist`: `path_to("nonexistent", "x")` → expects `"Tree could not be reoriented"`

So:
- source not found → `"Tree could not be reoriented"`
- destination not found → `"No path found"`

Let me update the code.