class InputCell:
    def __init__(self, name, initial_value):
        self.name = name
        self.value = initial_value

    def set_value(self, value):
        self.value = value


class ComputeCell:
    def __init__(self, name, inputs, compute_function):
        self.name = name
        self.inputs = inputs
        self.compute_function = compute_function
        self.value = self._compute()
        self.callbacks = []

    def _compute(self):
        return self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self.callbacks.append(callback)

    def remove_callback(self, callback):
        if callback in self.callbacks:
            self.callbacks.remove(callback)


class ReactiveSystem:
    def __init__(self):
        self.cells = []
        self.inputs = []
        self.computes = []
        self.graph = {}      # cell -> list of dependent cells
        self.upstream = {}   # cell -> list of input cells

    def add_input(self, name, initial_value):
        cell = InputCell(name, initial_value)
        self.cells.append(cell)
        self.inputs.append(cell)
        self.graph[cell] = []
        self.upstream[cell] = []
        return cell

    def add_compute(self, name, inputs, compute_function):
        cell = ComputeCell(name, inputs, compute_function)
        self.cells.append(cell)
        self.computes.append(cell)
        self.graph[cell] = []
        self.upstream[cell] = inputs
        for inp in inputs:
            self.graph[inp].append(cell)
        return cell

    def _topological_order(self):
        visited = set()
        order = []

        def visit(cell):
            if cell in visited:
                return
            visited.add(cell)
            for dep in self.graph[cell]:
                visit(dep)
            order.append(cell)

        for cell in self.cells:
            visit(cell)
        return order

    def _run(self):
        order = self._topological_order()
        previous = {id(c): c.value for c in self.cells}

        # propagate values top-down
        for cell in order:
            if isinstance(cell, InputCell):
                continue
            cell.value = cell._compute()

        # fire callbacks for compute cells whose value changed
        for cell in self.computes:
            if cell.value != previous[id(cell)]:
                for cb in list(cell.callbacks):
                    cb(cell)

    def set_input_value(self, cell, value):
        cell.value = value
        self._run()
