The test expects specific error messages. Let me look at the failures:

1. `test_errors_if_destination_does_not_exist`: expects `"No path found"` when target doesn't exist.
2. `test_errors_if_source_does_not_exist`: expects `"Tree could not be reoriented"` when source doesn't exist.
3. `test_errors_if_target_does_not_exist_in_a_large_tree`: expects `"Tree could not be reoriented"` (no trailing period).
4. `test_errors_if_target_does_not_exist_in_a_singleton_tree`: expects `"Tree could not be reoriented"` (no trailing period).

So the messages need to be:
- For `from_pov` when target not found: `"Tree could not be reoriented"` (no period)
- For `path_to` when source not found: `"Tree could not be reoriented"` (no period)
- For `path_to` when destination not found: `"No path found"`

Let me update the code accordingly.