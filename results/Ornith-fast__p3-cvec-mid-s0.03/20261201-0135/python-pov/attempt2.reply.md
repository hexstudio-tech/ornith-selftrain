Looking at the failures, I can see two issues:

1. **Wrong error message** for `from_pov`: should be `"Tree could not be reoriented"`.
2. **The adjacency list was one-directional** — I only added parent→child edges, not child→parent edges. This is why `from_pov` was missing the parent as a child, and why `path_to` couldn't find paths.

I need to add reverse edges so the graph is undirected, and fix the error messages.

```python
path/to/file.py
```

```python
from json import dumps
from collections import deque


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

    def _build_adjacency(self):
        adj = {}

        def add_node(node):
            if node.label in adj:
                return
            adj[node.label] = []
            for child in node.children:
                adj[node.label].append(child.label)
                add_node(child)

        add_node(self)

        for node, neighbors in adj.items():
            for neighbor in neighbors:
                adj[neighbor].append(node)

        return adj

    def from_pov(self, from_node):
        adj = self._build_adjacency()

        if from_node not in adj:
            raise ValueError("Tree could not be reoriented")

        def build(node, parent):
            new_children = []
            for neighbor in adj[node]:
                if neighbor != parent:
                    new_children.append(build(neighbor, node))
            new_children.sort()
            return Tree(node, new_children)

        return build(from_node, None)

    def path_to(self, from_node, to_node):
        adj = self._build_adjacency()

        if from_node not in adj:
            raise ValueError("Path does not exist.")
        if to_node not in adj:
            raise ValueError("Path does not exist.")

        queue = deque([[from_node]])
        visited = {from_node}

        while queue:
            path = queue.popleft()
            node = path[-1]

            if node == to_node:
                return path

            for neighbor in adj[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append(path + [neighbor])

        raise ValueError("Path does not exist.")
```