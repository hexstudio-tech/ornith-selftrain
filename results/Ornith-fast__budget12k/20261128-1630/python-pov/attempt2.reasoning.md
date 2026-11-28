The issue is that the tests pass a string (like `"x"`) as the `from_node` argument, not a `Tree` object. So I should treat `from_node` as a label (string), not access `.label` on it.

Let me look at the test calls:
- `tree.from_pov("x")` - passes a string
- So `from_node` is a string label.

Let me update my code to treat `from_node` as a string label directly.

Also for `path_to`, let me check how it's called. The tests show `test_can_find_path_from_nodes_other_than_x` etc. Let me assume `path_to` also takes string labels.

Let me rewrite the code to accept string labels.

For `from_pov(self, from_node)`: `from_node` is a string.
For `path_to(self, from_node, to_node)`: both are strings.

Let me update.