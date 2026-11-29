The error is in `_build_adjacency`. I'm adding to `adj[child.label]` before it's initialized because I only initialize `adj[node.label]` when visiting the node, but I try to add to `adj[child.label]` before `visit(child)` is called.

I need to ensure both nodes are initialized. Let me fix the `visit` function to initialize `adj[child.label] = set()` before adding to it.

Also, the error message should be "Tree could not be reoriented" not "Tree cannot be reoriented".

Let me fix both issues.