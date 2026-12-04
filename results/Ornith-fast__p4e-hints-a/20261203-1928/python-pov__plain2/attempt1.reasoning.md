The tests expect:
- `test_errors_if_destination_does_not_exist`: message should be exactly `"No path found"` (not "No path found between x and nonexistent")
- `test_errors_if_source_does_not_exist`: message should be exactly `"Tree could not be reoriented"`

So when source doesn't exist, the error message should be "Tree could not be reoriented", and when destination doesn't exist, the message should be "No path found".

Let me look at the tests:

`test_errors_if_destination_does_not_exist`: `tree.path_to("x", "nonexistent")` - source exists, destination doesn't. Expected message: "No path found".

`test_errors_if_source_does_not_exist`: `tree.path_to("nonexistent", "x")` - source doesn't exist. Expected message: "Tree could not be reoriented".

So the logic should be:
- If source not in adjacency: raise ValueError("Tree could not be reoriented")
- If destination not in adjacency: raise ValueError("No path found")

Let me update the path_to method accordingly.