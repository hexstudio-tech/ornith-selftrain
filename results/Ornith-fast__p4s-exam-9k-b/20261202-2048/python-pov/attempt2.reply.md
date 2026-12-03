Looking at the failures, the problem is that my `from_pov` mutates the original tree instead of returning a new one. The tests expect `from_pov` to return a completely new tree without modifying the original.

Let me rewrite `from_pov` to build a new tree, using the path from root to target to re-orient parent/child relationships.

pov.py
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
        path = self._find_path(from_node, [])
        if path is None:
            raise ValueError("Tree could not be reoriented")

        def build(i):
            node = path[i]
            parent_in_original = path[i - 1] if i > 0 else None
            exclude_child = path[i + 1] if i < len(path) - 1 else None
            children = []
            for child in node.children:
                if child is exclude_child:
                    continue
                children.append(self._copy(child))
            if parent_in_original is not None:
                children.append(build(i - 1))
            return Tree(node.label, children)

        return build(len(path) - 1)

    def path_to(self, from_node, to_node):
        tree = self.from_pov(from_node)
        path = tree._find_path(to_node, [])
        if path is None:
            raise ValueError("No path found")

        return [node.label for node in path]

    def _copy(self, node):
        return Tree(node.label, [self._copy(c) for c in node.children])

    def _find_path(self, target, path):
        path = path + [self]
        if self.label == target:
            return path
        for child in self.children:
            result = child._find_path(target, path)
            if result is not None:
                return result
        return None
```