pov.py
```python
from collections import deque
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

    def from_pov(self, from_node):
        adj = self._neighbors()
        start = self._find(from_node, adj)
        if start is None:
            raise ValueError("Tree could not be reoriented")
        return self._build(start, None, adj, set())

    def path_to(self, from_node, to_node):
        adj = self._neighbors()
        start = self._find(from_node, adj)
        if start is None:
            raise ValueError("No path found")
        target = self._find(to_node, adj)
        if target is None:
            raise ValueError("No path found")
        if start is target:
            return [from_node]
        queue = deque([(start, [start.label])])
        visited = {start}
        while queue:
            node, path = queue.popleft()
            if node is target:
                return path
            for neighbor in adj[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append((neighbor, path + [neighbor.label]))
        raise ValueError("No path found")

    def _neighbors(self):
        adj = {}

        def add(node, parent):
            adj.setdefault(node, [])
            if parent is not None:
                adj[node].append(parent)
                adj.setdefault(parent, [])
                adj[parent].append(node)
            for child in node.children:
                add(child, node)

        add(self, None)
        return adj

    def _find(self, target, adj):
        for node in adj:
            if node.label == target:
                return node
        return None

    def _build(self, node, parent, adj, visited):
        visited.add(node)
        children = []
        for neighbor in adj[node]:
            if neighbor not in visited:
                children.append(self._build(neighbor, node, adj, visited))
        return Tree(node.label, children)
```