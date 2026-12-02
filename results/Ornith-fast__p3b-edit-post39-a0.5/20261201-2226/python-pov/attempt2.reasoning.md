The tests require specific error messages:
- When destination doesn't exist in `path_to`: "No path found"
- When source doesn't exist in `path_to`: "Tree could not be reoriented"
- When target doesn't exist in `from_pov`: "Tree could not be reoriented"

So I need to differentiate between the cases:
1. `path_to` where `to_node` (destination) doesn't exist → "No path found"
2. `path_to` where `from_node` (source) doesn't exist → "Tree could not be reoriented"
3. `from_pov` where `from_node` doesn't exist → "Tree could not be reoriented"

Let me update the code accordingly.