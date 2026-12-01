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
        if from_node not in adj:
            raise ValueError("Tree could not be reoriented")
        return self._build(from_node, None, adj, set())

    def path_to(self, from_node, to_node):
        adj = self._neighbors()
        if from_node not in adj:
            raise ValueError("No path found")
        if to_node not in adj:
            raise ValueError("No path found")
        if from_node == to_node:
            return [from_node]
        queue = deque([(from_node, [from_node])])
        visited = {from_node}
        while queue:
            node, path = queue.popleft()
            for neighbor in adj[node]:
                if neighbor not in visited:
                    if neighbor == to_node:
                        return path + [neighbor]
                    visited.add(neighbor)
                    queue.append((neighbor, path + [neighbor]))
        raise ValueError("No path found")

    def _neighbors(self):
        adj = {}

        def add(node, parent):
            adj[node.label] = []
            if parent is not None:
                adj[node.label].append(parent.label)
                adj.setdefault(parent.label, [])
                adj[parent.label].append(node.label)
            for child in node.children:
                add(child, node)

        add(self, None)
        return adj

    def _build(self, node, parent, adj, visited):
        visited.add(node)
        children = []
        for neighbor in adj[node]:
            if neighbor not in visited:
                children.append(self._build(neighbor, node, adj, visited))
        return Tree(node, children)
```