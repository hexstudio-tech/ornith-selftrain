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
        # Validate that from_node exists
        def exists(node, target):
            if node.label == target:
                return True
            return any(exists(child, target) for child in node.children)

        if not exists(self, from_node):
            raise ValueError("Tree could not be reoriented")

        # Assign original-parent references so we can re-orient edges
        def attach_parents(node, parent):
            node._parent = parent
            for child in node.children:
                attach_parents(child, node)

        attach_parents(self, None)

        # Rebuild a fresh tree treating edges as undirected, starting from target.
        # `came_from` prevents walking back along the edge we arrived from.
        def build(node, came_from):
            new_children = []
            for child in node.children:
                if child is not came_from:
                    new_children.append(build(child, node))
            parent = getattr(node, "_parent", None)
            if parent is not None and parent is not came_from:
                new_children.append(build(parent, node))
            return Tree(node.label, new_children)

        return build(from_node, None)

    def path_to(self, from_node, to_node):
        def find_path(node, target, path):
            path.append(node.label)
            if node.label == target:
                return True
            for child in node.children:
                if find_path(child, target, path):
                    return True
            path.pop()
            return False

        reoriented = self.from_pov(from_node)

        path = []
        if not find_path(reoriented, to_node, path):
            raise ValueError("No path between the two nodes")

        return path
