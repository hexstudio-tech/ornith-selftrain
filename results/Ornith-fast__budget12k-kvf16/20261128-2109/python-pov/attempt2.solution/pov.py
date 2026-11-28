from json import dumps
from collections import deque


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

        def build(node):
            graph.setdefault(node.label, set())
            for child in node.children:
                graph.setdefault(child.label, set())
                graph[node.label].add(child.label)
                graph[child.label].add(node.label)
                build(child)

        build(self)
        return graph

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("Tree could not be reoriented")

        def build_tree(label, parent):
            children = []
            for neighbor in graph[label]:
                if neighbor != parent:
                    children.append(build_tree(neighbor, label))
            children.sort()
            return Tree(label, children)

        return build_tree(from_node, None)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError(f"No path found from '{from_node}'.")
        if to_node not in graph:
            raise ValueError(f"No path found to '{to_node}'.")

        queue = deque([[from_node]])
        visited = {from_node}
        while queue:
            path = queue.popleft()
            node = path[-1]
            if node == to_node:
                return path
            for neighbor in graph[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append(path + [neighbor])

        raise ValueError(f"No path found from '{from_node}' to '{to_node}'.")
