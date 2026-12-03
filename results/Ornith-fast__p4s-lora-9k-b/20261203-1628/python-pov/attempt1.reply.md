Looking at this problem, I need to:
1. Implement `from_pov` to reparent the tree so the selected node becomes root
2. Implement `path_to` to find the path between two nodes
3. Raise `ValueError` with meaningful messages when nodes can't be found

My approach: build an adjacency list (treating the tree as undirected), then use BFS to reorient or find paths.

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

    def _build_adjacency(self):
        adjacency = {}

        def walk(node):
            adjacency.setdefault(node.label, [])
            for child in node.children:
                adjacency[node.label].append(child.label)
                adjacency.setdefault(child.label, [])
                adjacency[child.label].append(node.label)
                walk(child)

        walk(self)
        return adjacency

    def from_pov(self, from_node):
        adjacency = self._build_adjacency()
        if from_node not in adjacency:
            raise ValueError("Tree could not be reoriented")

        parent = {from_node: None}
        visited = {from_node}
        queue = deque([from_node])

        while queue:
            current = queue.popleft()
            for neighbor in adjacency[current]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    parent[neighbor] = current
                    queue.append(neighbor)

        children_map = {label: [] for label in adjacency}
        for label, p in parent.items():
            if p is not None:
                children_map[p].append(label)

        def build(label):
            return Tree(label, [build(c) for c in sorted(children_map[label])])

        return build(from_node)

    def path_to(self, from_node, to_node):
        adjacency = self._build_adjacency()
        if from_node not in adjacency or to_node not in adjacency:
            raise ValueError("No path found between nodes")

        visited = {from_node}
        queue = deque([(from_node, [from_node])])

        while queue:
            current, path = queue.popleft()
            if current == to_node:
                return path
            for neighbor in adjacency[current]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append((neighbor, path + [neighbor]))

        raise ValueError("No path found between nodes")
```