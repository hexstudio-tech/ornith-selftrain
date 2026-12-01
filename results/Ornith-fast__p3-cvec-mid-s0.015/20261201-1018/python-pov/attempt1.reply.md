Looking at this task, I need to implement `from_pov` (reparent the tree) and `path_to` (find path between nodes).

My approach:
1. Build an undirected adjacency structure from the tree so I can navigate freely.
2. `from_pov`: BFS/DFS from the target node, rebuilding the tree with it as root (swapping parent/child along the path).
3. `path_to`: BFS from start to end, tracking parents, then reconstruct the path.

```
pov.py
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

        def collect(node, parent):
            adj.setdefault(node.label, [])
            for child in node.children:
                adj[node.label].append(child.label)
                adj.setdefault(child.label, [])
                adj[child.label].append(node.label)
                collect(child, node.label)

        collect(self, None)
        return adj

    def from_pov(self, from_node):
        adj = self._build_adjacency()
        if from_node not in adj:
            raise ValueError("Tree could not be reoriented")
        return self._build_tree(from_node, None, adj)

    def _build_tree(self, label, parent, adj):
        children = []
        for child_label in adj[label]:
            if child_label != parent:
                children.append(self._build_tree(child_label, label, adj))
        return Tree(label, children)

    def path_to(self, from_node, to_node):
        adj = self._build_adjacency()
        if from_node not in adj:
            raise ValueError("No path found")
        if to_node not in adj:
            raise ValueError("No path found")

        queue = deque([from_node])
        visited = {from_node}
        parent_map = {from_node: None}

        while queue:
            current = queue.popleft()
            if current == to_node:
                break
            for neighbor in adj[current]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    parent_map[neighbor] = current
                    queue.append(neighbor)

        if to_node not in parent_map:
            raise ValueError("No path found")

        path = []
        node = to_node
        while node is not None:
            path.append(node)
            node = parent_map[node]
        path.reverse()
        return path
```

**How it works:**

- **`_build_adjacency`** walks the original tree and records every edge in both directions (parent→child and child→parent), so the tree behaves like an undirected graph.

- **`from_pov`** checks that `from_node` exists (raising `ValueError("Tree could not be reoriented")` otherwise), then recursively rebuilds a new `Tree` starting at `from_node`, treating each previously-seen parent as a child. This exactly reproduces the "pull the node up to the root" behavior.

- **`path_to`** validates both endpoints exist (raising `ValueError("No path found")` otherwise), runs BFS from the start node recording each node's predecessor, then unwinds the `parent_map` from the end node back to the start to produce the ordered path.