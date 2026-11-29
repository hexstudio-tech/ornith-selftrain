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
        # Locate the actual node whose label matches from_node (a string).
        target = None

        def find(node, label):
            nonlocal target
            if target is not None:
                return
            if node.label == label:
                target = node
                return
            for child in node.children:
                find(child, label)

        find(self, from_node)

        if target is None:
            raise ValueError("Tree could not be reoriented")

        # Tag every node with its original parent so edges can be flipped.
        def attach_parents(node, parent):
            node._parent = parent
            for child in node.children:
                attach_parents(child, node)

        attach_parents(self, None)

        # Rebuild a fresh tree rooted at `target`, treating edges as undirected.
        # `came_from` (identity) prevents walking back along the edge we arrived on.
        def build(node, came_from):
            new_children = []
            for child in node.children:
                if child is not came_from:
                    new_children.append(build(child, node))
            parent = getattr(node, "_parent", None)
            if parent is not None and parent is not came_from:
                new_children.append(build(parent, node))
            return Tree(node.label, new_children)

        return build(target, None)

    def path_to(self, from_node, to_node):
        reoriented = self.from_pov(from_node)

        def find_path(node, target, path):
            path.append(node.label)
            if node.label == target:
                return True
            for child in node.children:
                if find_path(child, target, path):
                    return True
            path.pop()
            return False

        path = []
        if not find_path(reoriented, to_node, path):
            raise ValueError("No path between the two nodes")

        return path
