The tests expect:
- `test_errors_if_destination_does_not_exist`: message should be exactly `"No path found"` (when destination doesn't exist)
- `test_errors_if_source_does_not_exist`: message should be exactly `"Tree could not be reoriented"` (when source doesn't exist)

So for `path_to`, if source doesn't exist, raise `"Tree could not be reoriented"`, and if destination doesn't exist, raise `"No path found"`.

Let me look at the test names:
- `test_errors_if_destination_does_not_exist`: `tree.path_to("x", "nonexistent")` → expects `"No path found"`
- `test_errors_if_source_does_not_exist`: `tree.path_to("nonexistent", "x")` → expects `"Tree could not be reoriented"`

So the source-not-found case should raise `"Tree could not be reoriented"` and destination-not-found should raise `"No path found"`.

Let me update the code accordingly.