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
            graph.setdefault(node.label, [])
            for child in node.children:
                graph[node.label].append(child.label)
                graph.setdefault(child.label, [])
                graph[child.label].append(node.label)
                build(child)

        build(self)
        return graph

    def _bfs_path(self, start, end, graph):
        queue = deque([[start]])
        visited = {start}
        while queue:
            path = queue.popleft()
            node = path[-1]
            if node == end:
                return path
            for neighbor in graph[node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    queue.append(path + [neighbor])
        return None

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("Tree cannot be reoriented from a node that doesn't exist")
        return self._rebuild(from_node, None, graph)

    def _rebuild(self, label, parent_label, graph):
        children = []
        for neighbor in graph[label]:
            if neighbor != parent_label:
                children.append(self._rebuild(neighbor, label, graph))
        return Tree(label, children)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph or to_node not in graph:
            raise ValueError("Path cannot be found between two nodes that don't exist in the tree")
        path = self._bfs_path(from_node, to_node, graph)
        if path is None:
            raise ValueError("Path cannot be found between two nodes that don't exist in the tree")
        return path
