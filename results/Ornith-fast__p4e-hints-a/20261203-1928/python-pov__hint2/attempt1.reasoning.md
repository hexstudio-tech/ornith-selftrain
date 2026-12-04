Let me analyze the test failures:

1. `test_errors_if_destination_does_not_exist`: `tree.path_to("x", "nonexistent")` expects message `"No path found"`.

2. `test_errors_if_source_does_not_exist`: `tree.path_to("nonexistent", "x")` expects message `"Tree could not be reoriented"`.

So the messages differ:
- When source doesn't exist: `"Tree could not be reoriented"`
- When destination doesn't exist: `"No path found"`

Let me look at the test more carefully.

For `test_errors_if_source_does_not_exist`:
```python
tree.path_to("nonexistent", "x")
```
expects `"Tree could not be reoriented"`.

For `test_errors_if_destination_does_not_exist`:
```python
tree.path_to("x", "nonexistent")
```
expects `"No path found"`.

So the source node check should raise `"Tree could not be reoriented"` and the destination node check should raise `"No path found"`.

Let me update the code accordingly.