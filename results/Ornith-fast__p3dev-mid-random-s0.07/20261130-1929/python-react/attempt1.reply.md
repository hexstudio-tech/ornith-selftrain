Looking at this task, I need to implement a reactive system with:
1. Input cells (settable values)
2. Compute cells (values derived from other cells)
3. Value propagation when inputs change
4. Change callbacks on compute cells that fire when values change between stable states

The key challenge is tracking dependencies so that when an input changes, affected compute cells update in the correct (topological) order, and callbacks fire only when a cell's value actually changes.

react.py
```python
class Cell:
    """Base class for all cells in the reactive system."""

    def __init__(self):
        self._callbacks = []
        # Cells that depend on this cell (i.e. read this cell's value).
        self._dependents = []

    def add_callback(self, callback):
        self._callbacks.append(callback)

    def remove_callback(self, callback):
        self._callbacks.remove(callback)

    def _run_callbacks(self, previous_value):
        if self._value != previous_value:
            for callback in list(self._callbacks):
                callback(self._value)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        self._value = new_value
        self._propagate()

    def _propagate(self):
        affected = self._collect_affected()
        old_values = {id(cell): cell._value for cell in affected}
        order = self._topo_order(affected)
        for cell in order:
            previous = old_values[id(cell)]
            cell._recompute()
            cell._run_callbacks(previous)

    def _collect_affected(self):
        """Return every compute cell reachable from this input via dependents."""
        affected = []
        seen = set()
        stack = [self]
        while stack:
            cell = stack.pop()
            if id(cell) in seen:
                continue
            seen.add(id(cell))
            if isinstance(cell, ComputeCell):
                affected.append(cell)
            for dep in cell._dependents:
                stack.append(dep)
        return affected

    def _topo_order(self, affected):
        """Order affected compute cells so dependencies are recomputed first."""
        affected_ids = {id(cell) for cell in affected}
        order = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell._inputs:
                if id(inp) in affected_ids:
                    visit(inp)
            order.append(cell)

        for cell in affected:
            visit(cell)
        return order


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self._inputs = inputs
        self._compute_function = compute_function
        self._value = self._compute_function([inp.value for inp in inputs])
        # Register this cell as a dependent of each of its inputs.
        for inp in inputs:
            inp._dependents.append(self)

    @property
    def value(self):
        return self._value

    def _recompute(self):
        self._value = self._compute_function([inp.value for inp in self._inputs])
```