Looking at the failures, I can identify two issues:

1. **The graph was directed** — I only added edges from parent to child, not child to parent. This broke `from_pov` (former parent not reattached) and `path_to` (couldn't traverse upward).
2. **Error messages** — `from_pov` should raise exactly `"Tree could not be reoriented"`, and `path_to` needs the specific source/destination messages.

Let me fix both:

pov.py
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

    def _build_graph(self):
        graph = {}

        def build(node):
            graph.setdefault(node.label, set())
            for child in node.children:
                graph.setdefault(child.label, set())
                graph[node.label].add(child.label)
                graph[child.label].add(node.label)
                build(child)

        build(self)
        return graph

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("Tree could not be reoriented")

        def build_tree(label, parent):
            children = []
            for neighbor in graph[label]:
                if neighbor != parent:
                    children.append(build_tree(neighbor, label))
            children.sort()
            return Tree(label, children)

        return build_tree(from_node, None)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError(f"No path found from '{from_node}'.")
        if to_node not in graph:
            raise ValueError(f"No path found to '{to_node}'.")

        queue = deque([[from_node]])
        visited = {from_node}
        while queue:
            path = queue.popleft()
            node = path[-1]
            if node == to_node:
                return path
            for neighbor in graph[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append(path + [neighbor])

        raise ValueError(f"No path found from '{from_node}' to '{to_node}'.")
```

Changes made:
- **Fixed `_build_graph`** to add both `graph[node.label].add(child.label)` and `graph[child.label].add(node.label)`, making it a proper undirected graph. Also added `graph.setdefault(child.label, set())` to ensure the child key exists before adding edges.
- **Fixed `from_pov` error message** to exactly `"Tree could not be reoriented"`.
- **Fixed `path_to` error messages** to `"No path found from '...'"` and `"No path found to '...'"`.