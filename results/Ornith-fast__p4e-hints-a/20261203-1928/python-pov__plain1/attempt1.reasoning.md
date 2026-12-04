The tests expect:
- `test_errors_if_destination_does_not_exist`: `path_to("x", "nonexistent")` → error message `"No path found"`
- `test_errors_if_source_does_not_exist`: `path_to("nonexistent", "x")` → error message `"Tree could not be reoriented"`

So when the source doesn't exist, the error should be "Tree could not be reoriented". When the destination doesn't exist, the error should be "No path found".

Let me update the `path_to` method accordingly.