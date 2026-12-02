The tests expect different error messages than I used. Let me fix them:
- `from_pov` with missing node → `"Tree could not be reoriented"`
- `path_to` with missing node → `"No path found"`

```
pov.py
```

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

    def _build_graph(self):
        """Build an undirected graph (adjacency list) keyed by node label."""
        graph = {}

        def build(node):
            graph.setdefault(node.label, [])
            for child in node.children:
                graph[node.label].append(child.label)
                graph.setdefault(child.label, [])
                graph[child.label].append(node.label)
                build(child)

        build(self)
        return graph

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("Tree could not be reoriented")

        def rebuild(label, parent):
            return Tree(
                label,
                [rebuild(n, label) for n in graph[label] if n != parent],
            )

        return rebuild(from_node, None)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph or to_node not in graph:
            raise ValueError("No path found")

        path = []

        def dfs(node, target, visited):
            path.append(node)
            if node == target:
                return True
            for neighbor in graph[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    if dfs(neighbor, target, visited):
                        return True
            path.pop()
            return False

        if not dfs(from_node, to_node, {from_node}):
            raise ValueError("No path found")

        return path
```