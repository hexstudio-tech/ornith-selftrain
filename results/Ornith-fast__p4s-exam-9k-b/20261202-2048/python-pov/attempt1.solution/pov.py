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

        # For each consecutive pair (parent, child) on the path from the
        # original root to the target, swap their relationship so the
        # target becomes the new root.
        for i in range(len(path) - 1):
            parent, child = path[i], path[i + 1]
            parent.children.remove(child)
            child.children.append(parent)

        return self

    def path_to(self, from_node, to_node):
        tree = self.from_pov(from_node)
        path = tree._find_path(to_node, [])
        if path is None:
            raise ValueError("No path found")

        return [node.label for node in path]

    def _find_path(self, target, path):
        path = path + [self]
        if self.label == target:
            return path
        for child in self.children:
            result = child._find_path(target, path)
            if result is not None:
                return result
        return None
