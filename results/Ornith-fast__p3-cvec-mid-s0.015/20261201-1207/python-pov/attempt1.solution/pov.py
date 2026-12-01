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

    def _find_path(self, node, target, path):
        path.append(node)
        if node.label == target:
            return True
        for child in node.children:
            if self._find_path(child, target, path):
                return True
        path.pop()
        return False

    def from_pov(self, from_node):
        path = []
        if not self._find_path(self, from_node, path):
            raise ValueError(f"Node {from_node} could not be removed from the tree.")
        # Reparent nodes along the path from the root toward from_node.
        # path is [root, ..., from_node]; flipping each parent->child edge
        # re-roots the tree at from_node.
        for i in range(len(path) - 2, -1, -1):
            parent = path[i]
            child = path[i + 1]
            parent.children = [c for c in parent.children if c is not child]
            parent.children.append(child)
        return self

    def path_to(self, from_node, to_node):
        new_tree = self.from_pov(from_node)
        path = []
        if not new_tree._find_path(new_tree, to_node, path):
            raise ValueError(f"No path found from {from_node} to {to_node}.")
        return [node.label for node in path]
