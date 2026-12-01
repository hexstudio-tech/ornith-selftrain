Looking at the failures, I see two issues:

1. **Error message**: `from_pov` should raise `"Tree could not be reoriented"` (not the node-specific message).
2. **Rerooting logic bug**: In the reparenting loop, I was appending `child` back to `parent` (a no-op). I need to append `parent` to `child` and iterate forward.

Let me trace the example `Tree("parent", [Tree("x", [Tree("kid-0"), Tree("kid-1")])])` reparented to `"x"`:
- Path: `[parent, x]`
- i=0: remove `x` from `parent.children`, add `parent` to `x.children` → `x` = `[kid-0, kid-1, parent]` ✓

pov.py
```python
from json import dumps


class Tree:
    def __init__(self, label, children=None):
        self.label = label
        self.children = children if children is not None else []

    def __dict__(self):
        return {self.label: [c.__dict__() for c in sorted(self.children)]}

    def __str__(self, indent=None):
        return dumps(self.__dict__(), indent=indent)

    def __lt__(self, other):
        return self.label < other.label

    def __eq__(self, other):
        return self.__dict__() == other.__dict__()

    def _find_path(self, node, target, path):
        path.append(node)
        if node.label == target:
            return True
        for child in node.children:
            if self._find_path(child, target, path):
                return True
        path.pop()
        return False

    def from_pov(self, from_node):
        path = []
        if not self._find_path(self, from_node, path):
            raise ValueError("Tree could not be reoriented")
        # Reparent nodes along the path from the root toward from_node.
        # path is [root, ..., from_node]; flipping each parent->child edge
        # re-roots the tree at from_node.
        for i in range(len(path) - 1):
            parent = path[i]
            child = path[i + 1]
            parent.children = [c for c in parent.children if c is not child]
            child.children.append(parent)
        return self

    def path_to(self, from_node, to_node):
        new_tree = self.from_pov(from_node)
        path = []
        if not new_tree._find_path(new_tree, to_node, path):
            raise ValueError(f"No path found from {from_node} to {to_node}.")
        return [node.label for node in path]
```