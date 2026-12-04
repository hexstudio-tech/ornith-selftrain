Let me analyze the test failures:

1. `test_errors_if_destination_does_not_exist`: `tree.path_to("x", "nonexistent")` expects error message `"No path found"`.

2. `test_errors_if_source_does_not_exist`: `tree.path_to("nonexistent", "x")` expects error message `"Tree could not be reoriented"`.

So the messages differ:
- When source doesn't exist: `"Tree could not be reoriented"`
- When destination doesn't exist: `"No path found"`

Let me look at the current code:

```python
def path_to(self, from_node, to_node):
    adjacency = self._build_adjacency()

    if from_node not in adjacency:
        raise ValueError(f"No path found between {from_node} and {to_node}")
    if to_node not in adjacency:
        raise ValueError(f"No path found between {from_node} and {to_node}")
    ...
```

I need to change:
- When `from_node` (source) not in adjacency: message should be `"Tree could not be reoriented"`
- When `to_node` (destination) not in adjacency: message should be `"No path found"`

Let me fix this.