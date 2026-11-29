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

        def visit(node, parent):
            graph.setdefault(node.label, [])
            for child in node.children:
                graph.setdefault(child.label, [])
                graph[node.label].append(child.label)
                graph[child.label].append(node.label)
                visit(child, node.label)

        visit(self, None)
        return graph

    def from_pov(self, from_node):
        graph = self._build_graph()
        if from_node not in graph:
            raise ValueError("Tree could not be reoriented")

        def reparent(label, parent):
            children = [reparent(n, label) for n in graph[label] if n != parent]
            return Tree(label, children)

        return reparent(from_node, None)

    def path_to(self, from_node, to_node):
        graph = self._build_graph()
        if from_node not in graph or to_node not in graph:
            raise ValueError("No path between the given nodes")

        queue = deque([from_node])
        visited = {from_node}
        parents = {from_node: None}

        while queue:
            current = queue.popleft()
            if current == to_node:
                break
            for neighbor in graph[current]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    parents[neighbor] = current
                    queue.append(neighbor)

        if to_node not in parents:
            raise ValueError("No path between the given nodes")

        path = []
        node = to_node
        while node is not None:
            path.append(node)
            node = parents[node]
        path.reverse()
        return path
