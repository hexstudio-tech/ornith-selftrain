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
        if not self._exists(self, from_node):
            raise ValueError("Tree could not be reoriented")

        # Map each node to its original parent (using id since Tree is unhashable)
        parent_map = {}

        def build_parents(node, parent):
            parent_map[id(node)] = parent
            for child in node.children:
                build_parents(child, node)

        build_parents(self, None)

        # Rebuild treating the tree as undirected: a node's neighbors are its
        # original children plus its parent. Skip the node we came from so we
        # don't walk back down the tree.
        return self._rebuild(from_node, None, parent_map)

    def _rebuild(self, node, came_from, parent_map):
        neighbors = list(node.children)
        original_parent = parent_map[id(node)]
        if original_parent is not None:
            neighbors.append(original_parent)

        new_children = []
        for neighbor in neighbors:
            if neighbor is not came_from:
                new_children.append(self._rebuild(neighbor, node, parent_map))

        return Tree(node.label, new_children)

    def _exists(self, node, target):
        if node.label == target:
            return True
        return any(self._exists(child, target) for child in node.children)

    def path_to(self, from_node, to_node):
        if not self._exists(self, from_node):
            raise ValueError("Path could not be found")

        new_tree = self.from_pov(from_node)
        path = self._find_path(new_tree, to_node, [])
        if path is None:
            raise ValueError("Path could not be found")

        return [node.label for node in path]

    def _find_path(self, node, target, path):
        path = path + [node]
        if node.label == target:
            return path
        for child in node.children:
            result = self._find_path(child, target, path)
            if result is not None:
                return result
        return None
