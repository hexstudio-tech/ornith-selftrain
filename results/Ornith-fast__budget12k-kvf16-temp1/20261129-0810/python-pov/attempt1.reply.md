Looking at this problem, I need to:

1. **`from_pov`**: Reorient the tree so a given node becomes the root. This requires treating the tree as an undirected graph, then rebuilding it rooted at the target node.
2. **`path_to`**: Find the path between two nodes, which requires traversing the tree as an undirected graph (since the original parent→child structure doesn't allow going "up").

My approach: build an adjacency list (undirected graph) from the tree, then use BFS for paths and recursive re-parenting for `from_pov`.

Let me verify my logic against the example — reparenting from node 6 gives path 6→2→0→3→9, which my BFS path reconstruction produces correctly.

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

    def _build_graph(self):
        graph = {}

        def visit(node, parent):
            graph.setdefault(node.label, [])
            if parent is not None:
                graph[node.label].append(parent)
            for child in node.children:
                graph[child.label].append(node.label)
                visit(child, node.label)

        visit(self, None)
        return graph

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("Tree must be orientable from the given node")

        def reparent(label, parent):
            children = [reparent(n, label) for n in graph[label] if n != parent]
            return Tree(label, children)

        return reparent(from_node, None)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph or to_node not in graph:
            raise ValueError("No path between the given nodes")

        queue = deque([from_node])
        visited = {from_node}
        parents = {from_node: None}

        while queue:
            current = queue.popleft()
            if current == to_node:
                break
            for neighbor in graph[current]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    parents[neighbor] = current
                    queue.append(neighbor)

        if to_node not in parents:
            raise ValueError("No path between the given nodes")

        path = []
        node = to_node
        while node is not None:
            path.append(node)
            node = parents[node]
        path.reverse()
        return path
```

**How it works:**

- `_build_graph()` creates an adjacency list treating every edge as bidirectional, so the tree can be navigated in any direction.
- `from_pov` checks that `from_node` exists, then recursively rebuilds each node's children as all its graph-neighbors except its parent — effectively pulling the target node up to the root.
- `path_to` runs BFS from `from_node`, recording each node's predecessor, then reconstructs the path from `to_node` back to `from_node` and reverses it. Both missing-node cases raise `ValueError` with the required messages.