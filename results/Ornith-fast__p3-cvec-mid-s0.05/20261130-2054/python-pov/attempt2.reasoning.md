The tests pass strings directly (e.g., `tree.from_pov("x")` and `tree.path_to("x", "y")`), not Tree objects. So I need to handle string inputs by creating Tree wrapper objects.

Let me fix the code to accept strings and convert them to Tree objects.