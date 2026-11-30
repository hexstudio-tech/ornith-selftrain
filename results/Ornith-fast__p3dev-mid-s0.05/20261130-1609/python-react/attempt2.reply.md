Looking at the failures, the key issue is that the tests **don't use a `ReactiveSystem`** — they create cells directly and assign `input.value = 3` directly. So I need to make the cells self-contained with a reverse-dependency graph and a module-level registry, using a `value` property to trigger propagation.

react.py
```python
_all_cells = []


class InputCell:
    def __init__(self, initial_value):
        self._value = initial_value
        self.callbacks = {}
        self.dependents = []
        _all_cells.append(self)

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, v):
        if self._value == v:
            return
        self._value = v
        _propagate()

    def add_dependent(self, compute_cell):
        self.dependents.append(compute_cell)


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = list(inputs)
        self.compute_function = compute_function
        self.callbacks = {}
        self.dependents = []
        for inp in self.inputs:
            inp.add_dependent(self)
        _all_cells.append(self)
        self._compute()

    def _compute(self):
        self.value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self.callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self.callbacks.pop(id(callback), None)


def _topological_order():
    visited = set()
    visiting = set()
    order = []

    def visit(cell):
        key = id(cell)
        if key in visited:
            return
        if key in visiting:
            raise ValueError("circular dependency detected")
        visiting.add(key)
        for dep in cell.dependents:
            visit(dep)
        visiting.discard(key)
        visited.add(key)
        order.append(cell)

    for cell in _all_cells:
        visit(cell)
    return order


def _propagate():
    order = _topological_order()
    old_values = {id(c): c.value for c in order if isinstance(c, ComputeCell)}
    for cell in order:
        if isinstance(cell, ComputeCell):
            cell._compute()
    for cell in order:
        if isinstance(cell, ComputeCell) and old_values[id(cell)] != cell.value:
            for callback in list(cell.callbacks.values()):
                callback(cell.value)
```