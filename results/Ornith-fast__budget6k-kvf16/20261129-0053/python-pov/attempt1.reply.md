Looking at this problem, I need to:
1. Implement `from_pov` to reorient the tree so a selected node becomes the root
2. Implement `path_to` to find the path between two nodes
3. Raise `ValueError` with appropriate messages when nodes can't be found

My approach: build an undirected adjacency list, then rebuild a new tree via DFS from the target node (avoiding revisiting the parent).

path/to/file.py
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
        # Build an undirected adjacency list so we can traverse in any direction.
        graph = {}

        def build(node, parent):
            graph.setdefault(node.label, [])
            if parent is not None:
                graph.setdefault(parent, [])
                graph[parent].append(node.label)
                graph[node.label].append(parent)
            for child in node.children:
                build(child, node.label)

        build(self, None)

        if from_node not in graph:
            raise ValueError("Tree from POV cannot be found")

        # Rebuild a new tree rooted at `from_node`, never revisiting the parent.
        def make_tree(node_label, parent):
            children = [
                make_tree(neighbor, node_label)
                for neighbor in graph[node_label]
                if neighbor != parent
            ]
            return Tree(node_label, children)

        return make_tree(from_node, None)

    def path_to(self, from_node, to_node):
        if not self._contains(from_node):
            raise ValueError("Tree from POV cannot be found")
        if not self._contains(to_node):
            raise ValueError("No path found between nodes")

        new_tree = self.from_pov(from_node)
        path = []
        self._find_path(new_tree, to_node, path)
        return path

    def _contains(self, label):
        return self._find_label(self, label) is not None

    def _find_label(self, root, label):
        if root.label == label:
            return root
        for child in root.children:
            result = self._find_label(child, label)
            if result is not None:
                return result
        return None

    def _find_path(self, node, target, path):
        path.append(node.label)
        if node.label == target:
            return True
        for child in node.children:
            if self._find_path(child, target, path):
                return True
        path.pop()
        return False
```