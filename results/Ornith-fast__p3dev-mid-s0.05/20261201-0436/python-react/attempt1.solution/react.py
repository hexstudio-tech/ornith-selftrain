from collections import deque


class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = set()
        self.compute_cells = []

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        self._propagate()

    def _propagate(self):
        # Step 1: find all compute cells reachable from this input.
        reachable = set()
        stack = [self]
        while stack:
            cell = stack.pop()
            for c in cell.compute_cells:
                if c not in reachable:
                    reachable.add(c)
                    stack.append(c)

        # Step 2: compute in-degrees for the reachable compute cells.
        in_degree = {}
        for c in reachable:
            in_degree[c] = sum(1 for i in c.inputs if i in reachable or i is self)

        # Step 3: process in topological order (Kahn's algorithm).
        queue = deque()
        queue.append(self)
        for c in reachable:
            if in_degree[c] == 0:
                queue.append(c)

        old_values = {}
        processed = set()
        while queue:
            cell = queue.popleft()
            if cell in processed:
                continue
            processed.add(cell)

            if isinstance(cell, InputCell):
                old_values[cell] = cell.value
                new_value = cell.value
            else:
                old_values[cell] = cell.value
                new_value = cell.compute_function([i.value for i in cell.inputs])

            if new_value != cell.value:
                cell.value = new_value
                for dep in cell.compute_cells:
                    in_degree[dep] -= 1
                    if in_degree[dep] == 0:
                        queue.append(dep)

        # Step 4: notify callbacks for cells whose values changed.
        for cell, old in old_values.items():
            if isinstance(cell, ComputeCell):
                for cb in list(cell.callbacks):
                    cb(cell, old, cell.value)


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = inputs
        self.compute_function = compute_function
        self.callbacks = set()
        self.compute_cells = []
        self.value = None

        # Register this cell as a dependent of each of its inputs.
        for i in inputs:
            i.compute_cells.append(self)

        # Compute the initial value from current inputs.
        self.value = self.compute_function([i.value for i in inputs])

    def add_callback(self, callback):
        self.callbacks.add(callback)

    def remove_callback(self, callback):
        self.callbacks.discard(callback)
