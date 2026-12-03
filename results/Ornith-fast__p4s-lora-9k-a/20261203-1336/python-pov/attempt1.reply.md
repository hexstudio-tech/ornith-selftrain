Looking at this problem, I need to implement:
1. `from_pov(from_node)` - reparent the tree so the given node becomes root
2. `path_to(from_node, to_node)` - find the path between two nodes

My approach: build an undirected adjacency map, then use it for both reorientation (recursive DFS) and path-finding (BFS). I'll raise `ValueError` with the expected messages when nodes aren't found.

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

        def add_node(node):
            if node.label not in adjacency:
                adjacency[node.label] = []
            for child in node.children:
                adjacency[node.label].append(child.label)
                adjacency[child.label].append(node.label)
                add_node(child)

        add_node(self)
        return adjacency

    def from_pov(self, from_node):
        adjacency = self._build_adjacency()

        if from_node not in adjacency:
            raise ValueError(
                f"Tree cannot be reoriented: {from_node} not found in tree"
            )

        def reorient(node_label, parent_label):
            children = []
            for neighbor in adjacency[node_label]:
                if neighbor != parent_label:
                    children.append(reorient(neighbor, node_label))
            return Tree(node_label, children)

        return reorient(from_node, None)

    def path_to(self, from_node, to_node):
        adjacency = self._build_adjacency()

        if from_node not in adjacency:
            raise ValueError(f"No path found between {from_node} and {to_node}")
        if to_node not in adjacency:
            raise ValueError(f"No path found between {from_node} and {to_node}")

        queue = deque([[from_node]])
        visited = {from_node}

        while queue:
            path = queue.popleft()
            node = path[-1]
            if node == to_node:
                return path
            for neighbor in adjacency[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append(path + [neighbor])

        raise ValueError(f"No path found between {from_node} and {to_node}")
```