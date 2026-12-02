from collections import deque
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

    def _build_graph(self):
        graph = {}

        def add_edges(node):
            if node.label not in graph:
                graph[node.label] = []
            for child in node.children:
                if child.label not in graph:
                    graph[child.label] = []
                graph[node.label].append(child.label)
                graph[child.label].append(node.label)
                add_edges(child)

        add_edges(self)
        return graph

    def _reorient(self, label, parent, graph):
        children = []
        for neighbor in sorted(graph[label]):
            if neighbor != parent:
                children.append(self._reorient(neighbor, label, graph))
        return Tree(label, children)

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("tree must be able to be oriented")
        return self._reorient(from_node, None, graph)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph or to_node not in graph:
            raise ValueError("path must be found between start node and end node")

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
        raise ValueError("path must be found between start node and end node")
