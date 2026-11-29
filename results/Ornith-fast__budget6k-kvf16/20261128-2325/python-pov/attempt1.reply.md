Looking at this problem, I need to:

1. `from_pov`: Reparent the tree so the given node becomes the root
2. `path_to`: Find the path between two nodes, raising `ValueError` if not found

My approach: build an undirected adjacency list (treating the tree as undirected), then either re-root via DFS or find the path via BFS.

path/to/file.py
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
        """Build an undirected adjacency map keyed by node label."""
        adj = {}

        def visit(node):
            adj[node.label] = set()
            for child in node.children:
                adj[node.label].add(child.label)
                adj[child.label].add(node.label)
                visit(child)

        visit(self)
        return adj

    def from_pov(self, from_node):
        """Reorient the tree so that from_node becomes the root."""
        adj = self._build_adjacency()
        if from_node not in adj:
            raise ValueError("Tree cannot be reoriented")

        def build(node, parent):
            new_children = []
            for neighbor in adj[node]:
                if neighbor != parent:
                    new_children.append(build(neighbor, node))
            return Tree(node, sorted(new_children))

        return build(from_node, None)

    def path_to(self, from_node, to_node):
        """Return the path (list of labels) from from_node to to_node."""
        adj = self._build_adjacency()
        if from_node not in adj or to_node not in adj:
            raise ValueError("Path not found")

        queue = deque([(from_node, [from_node])])
        visited = {from_node}
        while queue:
            node, path = queue.popleft()
            if node == to_node:
                return path
            for neighbor in adj[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append((neighbor, path + [neighbor]))

        raise ValueError("Path not found")
```