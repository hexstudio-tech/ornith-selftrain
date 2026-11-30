Looking at this task, I need to implement a reactive system with:
- `InputCell` (settable values)
- `ComputeCell` (computed from other cells, with callbacks)
- A system that propagates changes in dependency order and invokes callbacks only for cells whose values actually changed

Key design decisions:
- Use a `ReactiveSystem` that tracks all cells and computes them in **topological order** (single deterministic pass).
- On `set_value`, snapshot old values, recompute, then call callbacks only for cells whose value changed from the previous stable state.

react.py
```python
class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = {}
        self._system = None

    def set_value(self, value):
        if self._system is not None:
            self._system.set_input(self, value)
        else:
            self.value = value


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = list(inputs)
        self.compute_function = compute_function
        self.callbacks = {}
        self._system = None
        self.value = None

    def add_callback(self, callback):
        self.callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self.callbacks.pop(id(callback), None)


class ReactiveSystem:
    def __init__(self):
        self.cells = []

    def register(self, cell):
        cell._system = self
        self.cells.append(cell)
        self._compute()

    @staticmethod
    def _dependencies(cell):
        if isinstance(cell, ComputeCell):
            return cell.inputs
        return []

    def _topological_order(self):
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
            for dep in self._dependencies(cell):
                visit(dep)
            visiting.discard(key)
            visited.add(key)
            order.append(cell)

        for cell in self.cells:
            visit(cell)
        return order

    def _compute(self):
        for cell in self._topological_order():
            if isinstance(cell, ComputeCell):
                cell.value = cell.compute_function([i.value for i in cell.inputs])

    def set_input(self, input_cell, value):
        old_values = {id(c): c.value for c in self.cells}
        input_cell.value = value
        self._compute()

        changed = [
            c for c in self.cells
            if isinstance(c, ComputeCell) and old_values[id(c)] != c.value
        ]

        for cell in changed:
            for callback in list(cell.callbacks.values()):
                callback(cell.value)
```