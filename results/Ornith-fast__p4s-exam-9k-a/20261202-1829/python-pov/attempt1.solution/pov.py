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
        return self._reorient(from_node)

    def _reorient(self, from_node):
        if self.label == from_node:
            return Tree(self.label, list(self.children))
        for child in self.children:
            if from_node in child._labels():
                new_child = child._reorient(from_node)
                remaining = [c for c in self.children if c is not child]
                self_as_child = Tree(self.label, remaining + [new_child])
                return Tree(new_child.label, list(new_child.children) + [self_as_child])
        raise ValueError("Tree could not be reoriented")

    def _labels(self):
        result = [self.label]
        for child in self.children:
            result.extend(child._labels())
        return result

    def path_to(self, from_node, to_node):
        tree = self.from_pov(from_node)
        path = tree._find_path(to_node, [])
        if path is None:
            raise ValueError("No path found in tree")
        return path

    def _find_path(self, target, path):
        path = path + [self.label]
        if self.label == target:
            return path
        for child in self.children:
            result = child._find_path(target, path)
            if result is not None:
                return result
        return None
