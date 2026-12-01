Looking at this task, I need to implement:
1. **Input cells** with settable values that trigger propagation
2. **Compute cells** whose values are derived from inputs
3. **Change propagation** through the network to reach a stable state
4. **Callbacks** that fire only when a cell's value actually changes between stable states

My design uses a base `Cell` class tracking `inputs` and `dependents`. When an input changes, I traverse the graph in topological order (via DFS), recompute each affected compute cell, track which ones actually changed, and fire callbacks in topological order.

react.py
```python
class Cell:
    """Base class shared by input and compute cells."""

    def __init__(self):
        # Cells that depend on this cell (recomputed when this one changes).
        self.dependents = []
        # Cells that this cell depends on (only meaningful for compute cells).
        self.inputs = []

    def add_dependent(self, dependent):
        self.dependents.append(dependent)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        # Collect every compute cell reachable from this input in
        # topological order (dependencies recomputed before dependents).
        affected = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                visit(inp)
            if isinstance(cell, ComputeCell):
                affected.append(cell)

        for dep in self.dependents:
            visit(dep)

        # Recompute in topological order, remembering which cells changed.
        changed = []
        for cell in affected:
            old_value = cell.value
            cell._update()
            if cell.value != old_value:
                changed.append(cell)

        # Notify listeners only for cells whose stable value changed.
        for cell in changed:
            cell._fire_callbacks()


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._callbacks = {}
        self._value = self.compute_function([i.value for i in self.inputs])
        for inp in self.inputs:
            inp.add_dependent(self)

    @property
    def value(self):
        return self._value

    def _update(self):
        self._value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self._callbacks.pop(id(callback), None)

    def _fire_callbacks(self):
        for callback in list(self._callbacks.values()):
            callback(self._value)
```