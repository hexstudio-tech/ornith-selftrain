The issue is that `build_tree` recurses infinitely because the reparented adjacency is now cyclic (each node knows all its neighbors, including its new parent). I need to track the parent during tree construction so I never recurse back up. I'll also clean up the path-finding logic.

```python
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

    def from_pov(self, from_node):
        adjacency = {}

        # Build an undirected adjacency list, validating the structure.
        def build(node, parent):
            adjacency.setdefault(node.label, [])
            if parent is not None:
                adjacency.setdefault(parent.label, [])
                adjacency[node.label].append(parent.label)
                adjacency[parent.label].append(node.label)
            for child in node.children:
                build(child, node)

        build(self, None)

        # Find the path from the root to the target node.
        path = []
        found = [False]

        def dfs(node, target, current):
            if found[0]:
                return
            current.append(node)
            if node.label == target:
                path.extend(current)
                found[0] = True
                return
            for child in node.children:
                dfs(child, target, current)
            current.pop()

        dfs(self, from_node, [])

        if not found[0]:
            raise ValueError(f"no path found to {from_node}")

        # Reparent: each node's parent becomes the next node toward from_node.
        new_parent = {}
        for i in range(len(path) - 1):
            new_parent[path[i].label] = path[i + 1].label

        # For every node, its new children are its neighbors minus its new parent.
        new_children = {label: [] for label in adjacency}
        for label, nbrs in adjacency.items():
            for nbr in nbrs:
                if new_parent.get(label) != nbr:
                    new_children[label].append(nbr)

        # Build the new tree, tracking the parent to avoid infinite recursion.
        def build_tree(label, parent):
            children = [build_tree(child, label) for child in new_children[label] if child != parent]
            return Tree(label, children)

        return build_tree(path[0].label, None)

    def path_to(self, from_node, to_node):
        new_tree = self.from_pov(from_node)
        result = []

        def dfs(node, target):
            result.append(node.label)
            if node.label == target:
                return True
            for child in node.children:
                if dfs(child, target):
                    return True
            result.pop()
            return False

        dfs(new_tree, to_node)
        return result
```